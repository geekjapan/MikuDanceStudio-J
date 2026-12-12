#!/usr/bin/env python3
"""基準の取り違え、観測の欠落、拒否条件の退行をコンパイルせずに検査する。"""
import lzma
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import check


class ReplayTests(unittest.TestCase):
    def test_fixture_hash_and_stream_boundaries(self):
        with TemporaryDirectory() as directory, patch.object(check, 'DATA', Path(directory)):
            path = check.DATA / 'example' / 'value.xz'
            path.parent.mkdir()
            original = b'one\ntwo\n'
            suite = {'files': {path.name: {'sha256': check.digest(original), 'size': len(original)}}}
            correct = lzma.compress(original)
            path.write_bytes(correct)
            self.assertEqual(check.read_fixture('example', suite, path.name), original)
            for bad in (correct[:-1], correct + b'!', correct + correct, lzma.compress(b'two\none\n'),
                        lzma.compress(original[:-1]), lzma.compress(original + b'!')):
                with self.subTest(length=len(bad)), self.assertRaises((ValueError, lzma.LZMAError)):
                    path.write_bytes(bad)
                    check.read_fixture('example', suite, path.name)

    def test_manifest_cannot_self_authorize(self):
        with TemporaryDirectory() as directory, patch.object(check, 'DATA', Path(directory)):
            (check.DATA / 'manifest.json').write_bytes(b'{"suites": {}}')
            with self.assertRaisesRegex(ValueError, 'SHA-256'):
                check.manifest()

    def test_commands_and_bindings(self):
        commands = b'H 0\nr\n'
        for bad in (b'H 0\nB 0 - 0 -\n', b'H 1\nB 0 - 0 -\nr\n', b'r\nH 0\n'):
            with patch.object(check, 'read_fixture', return_value=bad), self.assertRaises(ValueError):
                list(check.streams('dbvt-broadphase', {}, commands))

    def test_exact_trace(self):
        raw = b'B 1 80000000\nB 2 00000000\nZ 2\n'
        check.compare(raw, raw)
        for bad in (raw[:-1], raw + b'\n', raw.replace(b'8', b'0'), raw.replace(b' ', b'  '),
                    raw.replace(b'Z 2\n', b''), b'\n'.join(reversed(raw.splitlines())) + b'\n'):
            with self.assertRaisesRegex(ValueError, '差異'):
                check.compare(raw, bad)

    def test_unexpected_exit_or_stderr(self):
        for code, stderr in ((1, b''), (0, b'unexpected')):
            result = subprocess.CompletedProcess([], code, stdout=b'identical', stderr=stderr)
            with patch.object(check, 'run', return_value=result), self.assertRaises(ValueError):
                check.execute(None, 'test', 'generic-reference', b'')

    def test_non_specific_rejection_is_an_error(self):
        for code, stderr in ((0, b'unknown command ?'), (1, b'unknown input'), (-1, b'unknown command ?')):
            result = subprocess.CompletedProcess([], code, stderr=stderr)
            with patch.object(check, 'run', return_value=result), self.assertRaises(ValueError):
                check.rejection_checks(None, 'mmd-collision', b'H test public\n')

    def test_hooks_fail_on_missing_or_duplicate_anchor(self):
        for text in ('new', 'old old'):
            with self.assertRaises(ValueError):
                check._build.replace_once(text, 'old', 'new')

    def test_control_needs_the_specific_difference(self):
        normal = check.digest(b'ordinary')
        expected = check.digest(b'known malfunction')
        self.assertEqual(check.validate_mutation(b'known malfunction', normal, expected), expected)
        for raw in (b'ordinary', b'other difference', b'known malfunctio'):
            with self.assertRaises(ValueError):
                check.validate_mutation(raw, normal, expected)

    def test_control_inventory(self):
        expected = {'dbvt-broadphase': 15, 'discrete-world': 17, 'dynamics-world': 10, 'mmd-collision': 18}
        self.assertEqual({k: len(v) for k, v in check.mutation_index().items()}, expected)

    def test_output_directory_must_be_new(self):
        with TemporaryDirectory() as directory:
            target = Path(directory) / 'report.json'
            target.write_bytes(b'unchanged')
            result = subprocess.run([sys.executable, '-I', check.__file__, '--out-dir', directory],
                                    capture_output=True, timeout=15)
            self.assertEqual(result.returncode, 2)
            self.assertEqual(target.read_bytes(), b'unchanged')


if __name__ == '__main__':
    unittest.main()
