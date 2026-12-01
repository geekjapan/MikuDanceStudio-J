import io
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile
import unittest
from unittest import mock
import zipfile

from cmp_custody import WrapperRun
from cmp_input import (NORMALIZED_SITE, SITE, TARGET, admit_original, file_identity, normalize, read_json, sha,
                       verify_cmp_binding)
from run_stable_cmp import validate_matrix

ARCHIVE = os.environ.get('MDS_CMP_RETAINED_ZIP')


@unittest.skipUnless(ARCHIVE, 'requires the retained 82dc CMP artifact ZIP')
class RetainedInputTests(unittest.TestCase):
    def test_exact_input_copy_and_refusals(self):
        with tempfile.TemporaryDirectory() as work, zipfile.ZipFile(ARCHIVE) as outer:
            work = Path(work).resolve()
            owned, inputs = work / 'owned', work / 'inputs'
            owned.mkdir()
            packed = outer.read('current-input/current-input.zip')
            self.assertEqual(sha(packed), '943be931424262b832bffb3f599c161c390978c4aa43c9f1f9d2f6d6f078a272')
            with zipfile.ZipFile(io.BytesIO(packed)) as inner:
                self.assertEqual(inner.namelist(), ['prepared.tar.gz'])
                prepared = inner.read('prepared.tar.gz')
            self.assertEqual(sha(prepared), '65a2c099e3527201af13e42010067a76f2b895547002da6f89ebd562075081eb')
            native = 'prepared/linux-native/lib/libvkd3d-shader.so.1.19.0'
            configured = 'prepared/work-linux-native/'
            with tarfile.open(fileobj=io.BytesIO(prepared)) as archive:
                for member in archive:
                    if member.isfile() and (member.name == native or member.name.startswith(configured)):
                        target = inputs / member.name
                        self.assertTrue(target.is_relative_to(inputs))
                        self.assertNotIn('..', Path(member.name).parts)
                        target.parent.mkdir(parents=True, exist_ok=True)
                        target.write_bytes(archive.extractfile(member).read())
                        target.chmod(member.mode)
            source, native = inputs / configured / 'vkd3d-2.1', inputs / native
            # Tool identity files are inert in this archive replay. Actual launch is tested separately.
            transpiler, clang = work / 'tool/bin/c2rust-transpile', work / 'cc/clang'
            for path in (transpiler, clang):
                path.parent.mkdir(parents=True)
                path.write_bytes(path.name.encode())
            kwargs = {'transpiler': transpiler, 'clang': clang}
            with self.assertRaisesRegex(ValueError, 'no reviewed immutable CMP contract'):
                admit_original(source, 'aarch64-apple-darwin', native, owned, **kwargs)
            with self.assertRaisesRegex(ValueError, 'overlaps'):
                admit_original(source, TARGET, native, inputs, **kwargs)
            self.assertEqual(list(owned.iterdir()), [])
            binding = admit_original(source, TARGET, native, owned, **kwargs)
            receipt = normalize(binding, owned)
            normalized = Path(binding['translation_source'])
            database = Path(binding['database_source'])
            shutil.copytree(normalized, database)
            self.assertEqual(file_identity(normalized / SITE)['sha256'], NORMALIZED_SITE)
            self.assertEqual(verify_cmp_binding(receipt, original=normalized, source=database, **kwargs), binding)
            with self.assertRaisesRegex(ValueError, 'source path differs'):
                verify_cmp_binding(receipt, original=normalized, source=normalized, **kwargs)
            with self.assertRaisesRegex(FileExistsError, 'File exists'):
                normalize(binding, owned)
            original_bytes = receipt.read_bytes()
            for field, previous, changed in (
                    ('target', TARGET, 'aarch64-apple-darwin'), ('order', 'zero-first', 'type-first'),
                    ('normalized_units_sha256', binding['normalized_units_sha256'], '0' * 64)):
                with self.subTest(field=field):
                    receipt.write_bytes(original_bytes.replace(previous.encode(), changed.encode()))
                    with self.assertRaises(ValueError):
                        verify_cmp_binding(receipt, original=normalized, source=database, **kwargs)
            receipt.write_bytes(original_bytes)
            native.chmod(0o644)
            with self.assertRaisesRegex(ValueError, 'fixed native library differs'):
                verify_cmp_binding(receipt, original=normalized, source=database, **kwargs)
            native.chmod(0o755)
            (database / SITE).write_bytes(b'wrong database source')
            with self.assertRaisesRegex(ValueError, 'database source manifest differs'):
                verify_cmp_binding(receipt, original=normalized, source=database, **kwargs)
            self.assertEqual(admit_original(source, TARGET, native, owned, **kwargs), binding)

    def test_retained_matrix_and_byte_corruption(self):
        with tempfile.TemporaryDirectory() as work, zipfile.ZipFile(ARCHIVE) as artifact:
            def retained_matrix(variant):
                matrix = Path(work) / variant
                matrix.mkdir()
                prefix = f'actual/{variant}/matrix/'
                for name in artifact.namelist():
                    relative = name.removeprefix(prefix)
                    if name.startswith(prefix) and relative and Path(relative).name == relative:
                        (matrix / relative).write_bytes(artifact.read(name))
                return matrix

            matrix = retained_matrix('correct')
            command = read_json(matrix / 'result.json')['cases'][0]['native']['command']
            driver, native = command[0], command[5]
            self.assertEqual(validate_matrix(matrix, native, driver=driver)['positive_equal'], 48)
            with self.assertRaisesRegex(ValueError, 'different driver'):
                validate_matrix(matrix, native, driver='/different/driver')
            opposite = retained_matrix('opposite')
            self.assertEqual(validate_matrix(opposite, native, diagnostic_opposite=True)['mismatches'],
                             ['branch-ps-2_0-1', 'branch-ps-3_0-1'])
            with self.assertRaisesRegex(ValueError, 'expected overall status'):
                validate_matrix(opposite, native)
            with self.assertRaisesRegex(ValueError, 'library binding differs'):
                validate_matrix(matrix, '/different/libvkd3d-shader.so')
            with self.assertRaisesRegex(ValueError, 'bytes differ'):
                (matrix / 'branch-ps-2_0-1.rust').write_bytes(b'')
                validate_matrix(matrix, native)


@unittest.skipUnless(os.environ.get('MDS_CMP_OS_TESTS') == '1', 'requires reviewed Linux CPython 3.12.3')
class LinuxCustodyTests(unittest.TestCase):
    def test_local_opt_in_is_explicit(self):
        with mock.patch.dict(os.environ, clear=True):
            with self.assertRaisesRegex(ValueError, 'explicit --local-linux'):
                with WrapperRun():
                    self.fail('unselected custody profile acquired ownership')

            with WrapperRun(local_linux=True) as owner:
                owner.checkpoint()

    def test_clean_process_and_reaped_orphan(self):
        with tempfile.TemporaryDirectory() as work, WrapperRun(local_linux=True) as owner:
            directory = Path(work)
            clean = owner.invoke([sys.executable, '-c', 'print("closed")'], directory, directory / 'clean.log', 10)
            self.assertEqual((clean['exit_code'], clean['custody_status']), (0, 'clean'))
            self.assertEqual(clean['owned_descendants_reaped'], [])
            orphan = 'import subprocess,sys; subprocess.Popen([sys.executable,"-c","import time; time.sleep(30)"],' \
                     ' start_new_session=True)'
            dirty = owner.invoke([sys.executable, '-c', orphan], directory, directory / 'orphan.log', 10)
            self.assertEqual(dirty['custody_status'], 'contaminated')
            self.assertEqual(len(dirty['owned_descendants_reaped']), 1)
            self.assertTrue((directory / 'CUSTODY_FAILED').is_file())
            self.assertFalse((directory / 'OWNED_WRITERS_UNPROVEN').exists())

    def test_actual_signal_revokes_ready_in_atomic_handoff(self):
        with tempfile.TemporaryDirectory() as work:
            module_dir = Path(__file__).resolve().parent
            script = """
import os
from pathlib import Path
import signal
import sys

sys.path.insert(0, sys.argv[1])
from cmp_custody import WrapperRun

root = Path(sys.argv[2])
class PendingSignalOwner(WrapperRun):
    def _drain_python(self):
        super()._drain_python()
        if self.phase == 'finishing':
            os.kill(os.getpid(), int(sys.argv[3]))

try:
    with PendingSignalOwner(local_linux=True) as owner:
        owner.root = root
        (root / 'correct-input').mkdir()
        (root / 'correct-input/receipt.json').write_text('{}')
        (root / 'output-manifest.json').write_text('{}')
        owner.publication_ready = True
except KeyboardInterrupt:
    sys.exit(97)
"""
            for number in (2, 15):
                with self.subTest(signal=number):
                    directory = Path(work) / str(number)
                    directory.mkdir()
                    process = subprocess.run([sys.executable, '-c', script, str(module_dir), str(directory),
                                              str(number)], check=False, timeout=10)
                    self.assertEqual(process.returncode, 97)
                    self.assertTrue((directory / 'CANCELLED').is_file())
                    self.assertTrue((directory / 'correct-input/INCOMPLETE').is_file())
                    self.assertTrue((directory / 'correct-input/receipt.cancelled.json').is_file())
                    self.assertFalse((directory / 'output-manifest.json').exists())


if __name__ == '__main__':
    unittest.main()
