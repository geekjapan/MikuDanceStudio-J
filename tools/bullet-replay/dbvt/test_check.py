#!/usr/bin/env python3
"""旧 DBVT 検査の入力、割り当て順、検索、数値設定とログの検査を再実行する。"""
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check


def profile(selected, win32='0', sse='0', template='0'):
    return (f'DBVT_SELECT_IMPL={selected}\nDBVT_MERGE_IMPL={selected}\n'
            f'DBVT_INT0_IMPL={selected}\nWIN32={win32}\nBT_USE_SSE={sse}\n'
            f'DBVT_USE_TEMPLATE={template}\nBT_HAS_ALIGNED_ALLOCATOR=0\n'
            'BT_USE_DOUBLE_PRECISION=0\n').encode()


class HelperTests(unittest.TestCase):
    def test_profile_mismatch_fails(self):
        check.validate_profile(profile('0'), 'generic')
        check.validate_profile(profile('1', '1', '1', '1'), 'sse')
        check.validate_profile(profile('0', sse='1'), 'generic', ffi_default=True)
        for data, expected, diagnostic in [
            (profile('0'), 'sse', False),
            (profile('1', '1', '1', '1'), 'generic', False),
            (profile('0'), 'generic', True),
            (profile('0').replace(b'BT_HAS_ALIGNED_ALLOCATOR=0', b'BT_HAS_ALIGNED_ALLOCATOR=1'), 'generic', False),
        ]:
            with self.assertRaises(AssertionError):
                check.validate_profile(data, expected, ffi_default=diagnostic)

    def test_select_profiles_are_observably_different(self):
        generic = b'x\nx\nstate|B,0(B,0(1,0;3,0);2,0)|rank|\nx\n'
        sse = b'x\nx\nstate|B,0(1,0;B,0(2,0;3,0))|rank|\nx\n'
        check.validate_select(generic, 'generic')
        check.validate_select(sse, 'sse')
        with self.assertRaises(AssertionError):
            check.validate_select(generic, 'sse')

    def test_each_profile_guard_rejects_mismatch(self):
        for expected, diagnostic, valid in [
            ('generic', False, profile('0')),
            ('sse', False, profile('1', '1', '1', '1')),
            ('generic', True, profile('0', sse='1')),
        ]:
            keys = ['DBVT_SELECT_IMPL', 'DBVT_MERGE_IMPL', 'DBVT_INT0_IMPL',
                    'BT_HAS_ALIGNED_ALLOCATOR', 'BT_USE_DOUBLE_PRECISION']
            if expected == 'sse' or diagnostic:
                keys += ['WIN32', 'BT_USE_SSE']
            if expected == 'sse':
                keys += ['DBVT_USE_TEMPLATE']
            for key in keys:
                fields = dict(line.split('=', 1) for line in valid.decode().splitlines())
                fields[key] = '0' if fields[key] == '1' else '1'
                invalid = ''.join(f'{k}={v}\n' for k, v in fields.items()).encode()
                with self.subTest(expected=expected, diagnostic=diagnostic, key=key):
                    with self.assertRaises(AssertionError):
                        check.validate_profile(invalid, expected, ffi_default=diagnostic)

    def test_malformed_profiles_reject(self):
        for invalid, error in [(b'broken', ValueError), (b'\xff', UnicodeDecodeError),
                               (b'', KeyError), (b'DBVT_SELECT_IMPL=0\n', KeyError)]:
            with self.subTest(invalid=invalid), self.assertRaises(error):
                check.validate_profile(invalid, 'generic')

    def test_incomplete_select_rejects(self):
        for rows in (0, 3, 5):
            with self.subTest(rows=rows), self.assertRaisesRegex(
                    AssertionError, 'incomplete directed Select capture'):
                check.validate_select(b'x\n' * rows, 'generic')
        with self.assertRaises(IndexError):
            check.validate_select(b'x\n' * 4, 'generic')

    def replay_fixture(self, root, *, input='v 0 0 0 1 1 1',
                       native='0,0,0,0|_||', rust='0,0,0,0|_||'):
        (root / 'inputs.tsv').write_text((input + '\n') * 2355)
        for order in range(4):
            (root / f'native-{order}.tsv').write_text((native + '\n') * 2355)
            (root / f'rust-{order}.tsv').write_text(''.join(
                f'{i}\t{input}\t{rust}\n' for i in range(2355)))

    def test_complete_stream_replay_and_transport(self):
        for newline in (b'\n', b'\r\n'):
            with self.subTest(newline=newline), tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                self.replay_fixture(root)
                for path in root.glob('*.tsv'):
                    path.write_bytes(path.read_text().encode().replace(b'\n', newline))
                    self.assertEqual(path.read_bytes().count(newline), 2355)
                    path.write_bytes(path.read_text().encode().replace(b'\n', b'\r\n'))
                    raw = path.read_bytes()
                    self.assertEqual(raw.count(b'\r\n'), 2355)
                    self.assertNotIn(b'\r\r\n', raw)
                retained = {path: path.read_bytes() for path in root.glob('*.tsv')}
                check.compare_streams(root)
                self.assertEqual({path: path.read_bytes() for path in retained}, retained)

    def test_doubled_carriage_return_transport_rejects_full_corpus(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            self.replay_fixture(root)
            for path in root.glob('*.tsv'):
                crlf = path.read_text().encode().replace(b'\n', b'\r\n')
                path.write_bytes(crlf.replace(b'\n', b'\r\n'))
                self.assertEqual(path.read_bytes().count(b'\r\r\n'), 2355)
            with self.assertRaisesRegex(AssertionError, '^operation corpus changed$'):
                check.compare_streams(root)

    def test_stream_length_and_identity_reject_missing_extra_duplicate_and_reorder(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            self.replay_fixture(root)
            for order in range(4):
                for kind in ('native', 'rust'):
                    path = root / f'{kind}-{order}.tsv'
                    valid = path.read_text()
                    lines = valid.splitlines(keepends=True)
                    invalids = ['', ''.join(lines[:-1]), valid + lines[-1]]
                    if kind == 'rust':
                        invalids += [lines[0] + ''.join(lines[:-1]),
                                     lines[1] + lines[0] + ''.join(lines[2:]),
                                     valid.replace('0\tv ', '0\tq ', 1)]
                    for invalid in invalids:
                        with self.subTest(order=order, kind=kind, length=len(invalid)):
                            path.write_text(invalid)
                            with self.assertRaises(AssertionError):
                                check.compare_streams(root)
                    path.write_text(valid)
            path = root / 'rust-0.tsv'
            path.unlink()
            with self.assertRaises(FileNotFoundError):
                check.compare_streams(root)

    def test_corrupted_complete_stream_rejects_without_changing_raw(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            self.replay_fixture(root, input='l 0')
            for order in range(4):
                path = root / f'rust-{order}.tsv'
                valid = path.read_text()
                for replacement in ('0,0,0,0|_||1,', '0,0,0,0|broken||',
                                    '0,0,0,0|_||bad', '0,0,0,0|_|1,|'):
                    raw = valid.replace('0,0,0,0|_||', replacement, 1)
                    path.write_text(raw)
                    with self.subTest(order=order, replacement=replacement):
                        with self.assertRaises(AssertionError):
                            check.compare_streams(root)
                        self.assertEqual(path.read_text(), raw)
                path.write_text(valid)

    def test_ordinary_semantics_keep_raw_order_but_controlled_is_exact(self):
        a = '1,0,0,0,0,0,0'
        b = '2,0,0,0,0,0,0'
        branch = 'B,0,0,0,0,0,0'
        native = f'2,0,0,0|{branch}({a};{b})|0,1,2,|2:1,1:2,'
        rust = f'2,0,0,0|{branch}({b};{a})||1:2,2:1,'
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            self.replay_fixture(root, input='f 1', native=native,
                                rust=native.replace('|0,1,2,|', '||'))
            path = root / 'rust-3.tsv'
            path.write_text(path.read_text().replace(native.replace('|0,1,2,|', '||'), rust))
            check.compare_streams(root)
            for order in range(3):
                path = root / f'rust-{order}.tsv'
                valid = path.read_text()
                path.write_text(valid.replace(native.replace('|0,1,2,|', '||'), rust))
                with self.assertRaisesRegex(AssertionError, 'replay differs'):
                    check.compare_streams(root)
                path.write_text(valid)
            path = root / 'rust-3.tsv'
            path.write_text(path.read_text().replace('1:2,2:1,', '1:2,'))
            with self.assertRaises(AssertionError):
                check.compare_streams(root)

    def test_snapshot_parser_rejects_malformed_complete_rows(self):
        for row in ('', '0,0,0,0|_||extra|', '0,0,0,2|_||',
                    '0,0,0,0|_x||', '0,0,0,0|_(;)||',
                    '0,0,0,0|B,0,0,0,0,0,0(_;)||', '0,0,0,0|B,0,0,0,0,0,0(_;_)||', '0,0,0,0|_||1:2',
                    '0,0,0,0|_|oops|'):
            with self.subTest(row=row), self.assertRaises(AssertionError):
                check.parse_snapshot(row, 's')

    def test_empty_bounds_counterexample_is_bound_to_input_operation(self):
        row = '1,-1,0,0|_||0'
        for rust in (False, True):
            self.assertEqual(check.parse_snapshot(row, 'h', rust=rust),
                             (['1,-1,0,0', '_', '', '0'], []))
            for op in 'pvqsxfgiurelntbc?':
                with self.subTest(op=op, rust=rust), self.assertRaises(AssertionError):
                    check.parse_snapshot(row, op, rust=rust)
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            self.replay_fixture(root, input='h', native=row, rust=row)
            check.compare_streams(root)
            (root / 'inputs.tsv').write_text('p 1 0 0 0 1 1 1 0 0 0 1\n' * 2355)
            for order in range(4):
                path = root / f'rust-{order}.tsv'
                path.write_text(path.read_text().replace('\th\t', '\tp 1 0 0 0 1 1 1 0 0 0 1\t'))
            with self.assertRaisesRegex(AssertionError, 'malformed DBVT events'):
                check.compare_streams(root)

    def test_event_variants_require_exact_operation_grammar(self):
        valid = [('h', '0'), ('h', '1,0,1,2,3,4,4294967295'),
                 ('p', '0,0,1,2,3,4,5'), ('p', '1,0,1,2,3,4,5')]
        valid += [(op, event) for op in 'vq' for event in ('', '0,12,12,')]
        valid += [(op, event) for op in 'sxfg' for event in ('', '0:12,12:0,')]
        valid += [(op, '') for op in 'iurelntbc']
        invalid = [('h', event) for event in ('', '1', '0,', '0,0,1,2,3,4,5',
                    '1,0,1,2,3,4', '1,0,1,2,3,4,5,6', '1,0,1,2,3,4,5,',
                    '2,0,1,2,3,4,5', '1,-1,1,2,3,4,5', '1,+1,1,2,3,4,5',
                    '1,1.0,1,2,3,4,5', '1,1e2,1,2,3,4,5', '1,0x1,1,2,3,4,5')]
        invalid += [('p', event) for event in ('', '0', '1', '0,0,1,2,3,4,5,', '1,0,1,2,3,4')]
        invalid += [(op, event) for op in 'vq' for event in ('1', '1:2,', '1,,', '-1,', '1.0,')]
        invalid += [(op, event) for op in 'sxfg' for event in ('1:2', '1,', '1:2:3,', '-1:2,', '1:2,,')]
        invalid += [(op, '1,') for op in 'iurelntbc']
        invalid += [(op, '') for op in ('?', '', 'hh', 'vp')]
        for op, event in valid:
            with self.subTest(op=op, event=event):
                self.assertEqual(check.parse_snapshot('0,0,0,0|_||' + event, op)[0][3], event)
        for op, event in invalid:
            with self.subTest(op=op, event=event), self.assertRaises(AssertionError):
                check.parse_snapshot('0,0,0,0|_||' + event, op)

    def test_test_summary_rejects_filtered_ignored_empty_and_duplicate(self):
        valid = b'test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s\n'
        check.validate_test_result(valid)
        for invalid in (b'', valid + valid, valid.replace(b'19 passed', b'18 passed'),
                        valid.replace(b'0 ignored', b'1 ignored'),
                        valid.replace(b'0 filtered', b'1 filtered'),
                        valid.replace(b'ok.', b'FAILED.')):
            with self.subTest(invalid=invalid), self.assertRaises(AssertionError):
                check.validate_test_result(invalid)

    def test_all_profile_fields_and_short_select_are_rejected(self):
        valid = profile('1', '1', '1', '1')
        for line in valid.splitlines():
            key, value = line.split(b'=')
            broken = valid.replace(line, key + b'=' + (b'0' if value == b'1' else b'1'))
            with self.subTest(key=key), self.assertRaises(AssertionError):
                check.validate_profile(broken, 'sse')
        for rows in [b'', b'x\nx\nx\n']:
            with self.subTest(rows=rows), self.assertRaisesRegex(AssertionError, 'incomplete directed Select capture'):
                check.validate_select(rows, 'generic')

    def test_corpus_preserves_prefix_and_requires_extension(self):
        generated = check.subprocess.check_output([sys.executable, check.HERE / 'cases.py'])
        lf = generated.replace(b'\r\n', b'\n')
        for generator_output in (lf, lf.replace(b'\n', b'\r\n')):
            with self.subTest(generator_crlf=b'\r\n' in generator_output):
                data = generator_output.replace(b'\r\n', b'\n')
                self.assertEqual(check.validate_corpus(data), 2355)
                self.assertEqual(check.validate_corpus(data.replace(b'\n', b'\r\n')), 2355)
                for broken in [b'bad\n' + data, b''.join(data.splitlines(keepends=True)[:2326]),
                               data.replace(b'\n', b'\r\r\n')]:
                    with self.assertRaisesRegex(ValueError, 'frozen operation prefix'):
                        check.validate_corpus(broken)


    def test_all_saved_hosts_and_records(self):
        data = check.reference()
        self.assertEqual(len(data['captures']), 5)
        self.assertEqual(len(data['files']), 12)
        for key, info in data['files'].items():
            with self.subTest(key=key):
                self.assertEqual(len(check.read_data(key, info)), info['bytes'])

    def test_consumer_archives_and_numeric_data(self):
        data = check.check_consumers(None, {})
        self.assertEqual({k for k, v in data['captures'].items() if v['compatibility'] == 'FAIL'},
                         {'x86_64-pc-windows-msvc'})
        with tempfile.TemporaryDirectory() as work:
            folder = Path(work)
            entry = next(iter(data['captures'].values()))
            (folder / f"{entry['artifact']}.zip").write_bytes(b'broken')
            with self.assertRaisesRegex(ValueError, 'ZIP'):
                check.check_consumers(folder, {})
        data['aabb_sha256'] = '0' * 64
        with patch.object(json, 'loads', return_value=data), self.assertRaisesRegex(ValueError, '数値記録'):
            check.check_consumers(None, {})

    def test_windows_report_rejects_incomplete_or_changed_evidence(self):
        data = json.loads((check.NUMERIC / 'provenance.json').read_bytes())
        units = ('btDbvt', 'btDbvtBroadphase', 'btCompoundShape', 'btCompoundCollisionAlgorithm',
                 'scene_create', 'probe')
        report = dict(identity=dict(GITHUB_SHA=data['checkout'], GITHUB_RUN_ID=str(data['run_id'])),
                      observation='complete', compatibility='PASS',
                      comparisons=dict(select=True, inline_aabb=True, archive_merge=True, archive_intersect=True),
                      archives_before=dict.fromkeys('abcd'), archives_after=dict.fromkeys('abcd'),
                      profiles={u: dict(Select='sse', Intersect='sse', Merge='sse') for u in units})
        check.check_windows_report(report, data)
        for edit in (lambda r: r['identity'].update(GITHUB_SHA='bad'),
                     lambda r: r.update(observation='incomplete'),
                     lambda r: r['comparisons'].pop('select'),
                     lambda r: r['comparisons'].update(archive_merge=False),
                     lambda r: r['archives_after'].update(b='changed'),
                     lambda r: r['profiles'].pop('probe'),
                     lambda r: r['profiles']['btDbvt'].update(Select='generic')):
            changed = json.loads(json.dumps(report))
            edit(changed)
            with self.assertRaises(ValueError):
                check.check_windows_report(changed, data)

    def test_windows_numeric_source(self):
        self.assertEqual(check.check_numeric(None), 12716603181)
        data = json.loads((check.NUMERIC / 'provenance.json').read_bytes())
        data['members']['archive-merge.tsv']['sha256'] = '0' * 64
        with patch.object(json, 'loads', return_value=data):
            with self.assertRaisesRegex(ValueError, 'archive-merge'):
                check.check_numeric(None)

    def test_saved_history_is_checked_before_use(self):
        record = check.reference()['files']['inputs']
        for field in ('bytes', 'sha256', 'rows'):
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, 'inputs'):
                check.read_data('inputs', dict(record, **{field: 0}))

    def test_invalid_capture_cannot_keep_last_summary(self):
        with tempfile.TemporaryDirectory() as work:
            report = Path(work) / 'dbvt.json'
            report.write_text('{}', encoding='utf-8')
            with patch.object(sys, 'argv', ['check.py', '--out-dir', work]), \
                    patch.object(check, 'reference', side_effect=ValueError):
                with self.assertRaises(ValueError):
                    check.main()
            self.assertFalse(report.exists())

    def test_alternate_policy_cannot_impersonate_windows(self):
        info = check.reference()
        info['captures']['windows-x64']['policy'] = 'generic-reference'
        with patch.object(json, 'loads', return_value=info):
            with self.assertRaisesRegex(ValueError, 'windows-x64'):
                check.reference()


if __name__ == '__main__':
    unittest.main()
