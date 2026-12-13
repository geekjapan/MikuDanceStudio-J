import copy
import hashlib
import io
import json
import os
from pathlib import Path
import tempfile
import unittest

from check_common_plan import canonical, read_plan, unclassified_names, validate_plan, validate_units


class CommonPlanDataTests(unittest.TestCase):
    def setUp(self):
        parent = os.environ.get('COMMON_PLAN_TEST_ROOT')
        self.root = Path(tempfile.mkdtemp(dir=parent)).resolve()
        self.addCleanup(self.cleanup_fixture)
        source = self.root / 'source.c'
        source.write_text('int source;\n')
        self.row = dict(directory=str(self.root), file=str(source), arguments=['clang', '-c', str(source)])
        command = hashlib.sha256(canonical(dict(command=dict(self.row, output=None), extra=[]))).hexdigest()
        sources = {str(source): hashlib.sha256(source.read_bytes()).hexdigest()}
        identity = dict(command=command, domain='fixture', source=str(source), ast_instance='a' * 64,
                        target='fixture-target', widths=[8, 16, 32, 64, 64, 64, 32, 64])
        identity['key'] = hashlib.sha256(canonical(dict(command=command, domain='fixture', target=identity['target'],
                                                       widths=identity['widths'], sources=sources))).hexdigest()
        declaration = dict(id=7, key=dict(unit=identity['key'], declaration=7), name='fixture', definition=True, signature=dict(shape={'Unknown': 'Attributed'}),
                           blockers=['UnknownSignature'])
        call = dict(id=9, key=dict(unit=identity['key'], expression=9), owner=dict(unit=identity['key'], declaration=7), direct=7, disposition={'Deferred': ['UnknownSignature']})
        self.plan = dict(status='ClosedDiagnosticPlan', lowering='not_authorized', units=[dict(identity=identity,
            native_ast_exports=1, typed_imports=1, source_sha256=sources, declarations=[declaration], calls=[call])])
        self.assertEqual(validate_plan(self.plan, [self.row])['units'], 1)

    def cleanup_fixture(self):
        for path in self.root.iterdir():
            path.unlink()
        self.root.rmdir()

    def reject(self, mutation, reason):
        changed = copy.deepcopy(self.plan)
        mutation(changed['units'][0])
        with self.assertRaisesRegex(ValueError, reason):
            validate_plan(changed, [self.row])

    def framed(self):
        unit = self.plan['units'][0].copy()
        declarations = unit.pop('declarations')
        calls = unit.pop('calls')
        return b'\n'.join([
            b'{"schema":1,"status":"ClosedDiagnosticPlan","lowering":"not_authorized","units":[',
            canonical(unit)[:-1] + b',',
            b'"declarations":[',
            *[canonical(d) if i == 0 else b',' + canonical(d) for i, d in enumerate(declarations)],
            b'],"calls":[',
            *[canonical(c) if i == 0 else b',' + canonical(c) for i, c in enumerate(calls)],
            b']}', b']}', b'',
        ])

    def test_stream_counts_match_complete_json_and_reject_truncation(self):
        raw = self.framed()
        expected = validate_plan(json.loads(raw), [self.row])
        self.assertEqual(validate_units(read_plan(io.BytesIO(raw)), [self.row]), expected)
        for bad in (raw[:-1], raw[:-3], raw + b'x', raw.replace(b'not_authorized', b'authorized'),
                    raw.replace(b'],"calls":[', b'],"calls":[]'), raw.replace(b'"direct":7', b'"direct":8')):
            with self.assertRaises(ValueError):
                validate_units(read_plan(io.BytesIO(bad)), [self.row])

    def test_stream_consumes_all_units_including_empty_arrays(self):
        first = self.framed()
        second = dict(self.row, output='other.o')
        unit = self.plan['units'][0]
        unit['declarations'].clear()
        unit['calls'].clear()
        identity = unit['identity']
        identity['command'] = hashlib.sha256(canonical(dict(command=second, extra=[]))).hexdigest()
        identity['key'] = hashlib.sha256(canonical(dict(command=identity['command'], domain=identity['domain'],
            target=identity['target'], widths=identity['widths'], sources=unit['source_sha256']))).hexdigest()
        raw = first[:-3] + b',\n' + self.framed().split(b'\n', 1)[1]
        entries = [second, self.row]
        expected = validate_plan(json.loads(raw), entries)
        self.assertEqual(validate_units(read_plan(io.BytesIO(raw)), entries), expected)
        with self.assertRaisesRegex(ValueError, 'unit separator'):
            validate_units(read_plan(io.BytesIO(raw.replace(b'\n,\n', b'\n'))), entries)

    def test_stream_requires_exact_set_and_unique_records(self):
        raw = self.framed()
        with self.assertRaisesRegex(ValueError, 'command universe'):
            validate_units(read_plan(io.BytesIO(raw)), [self.row, dict(self.row, output='other.o')])
        unit = self.plan['units'][0]
        for key, reason in [('declarations', 'declaration ID'), ('calls', 'Call ID')]:
            unit[key].append(unit[key][0])
            with self.assertRaisesRegex(ValueError, reason):
                validate_units(read_plan(io.BytesIO(self.framed())), [self.row])
            unit[key].pop()

    def test_effective_command_and_source_binding(self):
        self.reject(lambda u: u['identity'].update(command='b' * 64), 'effective-command binding')
        self.reject(lambda u: u['identity'].update(source='/different.c'), 'effective-command binding')

    def test_target_and_ast_instance_binding(self):
        self.reject(lambda u: u['identity'].update(target='other-target'), 'UnitKey differs')
        self.reject(lambda u: u['identity'].update(ast_instance='unknown'), 'AST instance digest')
        self.reject(lambda u: u['identity'].update(widths=[0] * 8), 'target facts')

    def test_original_buffer_is_checked_without_identity_mocks(self):
        Path(self.row['file']).write_text('changed\n')
        with self.assertRaisesRegex(ValueError, 'source changed'):
            validate_plan(self.plan, [self.row])

    def test_complete_universe_and_exact_node_membership(self):
        with self.assertRaisesRegex(ValueError, 'command universe'):
            validate_plan(dict(self.plan, units=[]), [self.row])
        self.reject(lambda u: u['declarations'].append(u['declarations'][0]), 'declaration ID')
        self.reject(lambda u: u['calls'][0].update(direct=99), 'unknown declaration')
        self.reject(lambda u: u['declarations'][0]['key'].update(unit='other-unit'), 'semantic scope')
        self.reject(lambda u: u['calls'][0]['key'].update(expression=10), 'semantic scope')

    def test_unclassified_names_follow_report_symbols(self):
        facts = {'unit': 'blob.c', 'unclassified_definitions': [
            {'symbol': {'unit': 'blob.c', 'static': 'vkd3d_blob_AddRef'}},
            {'symbol': {'linker': 'external_fn'}},
        ]}
        self.assertEqual(list(unclassified_names(facts)), [
            ('blob.c', 'vkd3d_blob_AddRef'), ('blob.c', 'external_fn')])
        facts['unclassified_definitions'][0]['symbol']['unit'] = 'other.c'
        with self.assertRaisesRegex(ValueError, 'another unit'):
            list(unclassified_names(facts))

    def test_unknown_signatures_remain_blocked(self):
        self.reject(lambda u: u['declarations'][0].update(blockers=[]), 'lost its blocker')
        self.reject(lambda u: u['calls'][0].update(disposition='Lower'), 'call disposition')

    def test_native_counts_are_not_substituted_by_reimports(self):
        self.reject(lambda u: u.update(typed_imports=2), 'export/import count')
        self.reject(lambda u: u.update(native_ast_exports=0), 'export/import count')


if __name__ == '__main__':
    unittest.main()
