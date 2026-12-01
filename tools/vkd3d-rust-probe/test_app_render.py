import io
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
import unittest

from app_render import FIXTURES, LIBRARY, ROOT, digest, prepare_package


class AppRenderPackageTests(unittest.TestCase):
    def test_replace_only_the_pinned_package_library(self):
        root = 'mds-app-test-linux-amd64'
        payload = {'mds-app': b'app', 'README.txt': b'readme', 'licenses/NOTICE': b'license',
                   LIBRARY: b'native'}

        def make_archive(path, files):
            with tarfile.open(path, 'w:gz') as package:
                for name, data in files.items():
                    member = tarfile.TarInfo(f'{root}/{name}')
                    member.size = len(data)
                    member.mode = 0o755 if name == 'mds-app' else 0o644
                    package.addfile(member, io.BytesIO(data))

        with tempfile.TemporaryDirectory() as scratch:
            source = Path(scratch) / 'package.tar.gz'
            output = Path(scratch) / 'new'
            output.mkdir()
            rust = Path(scratch) / 'shader.so'
            rust.write_bytes(b'rust')
            make_archive(source, payload)
            pin = digest(source)
            candidate, name = prepare_package(source, pin, output, rust)
            self.assertEqual(name, root)
            self.assertEqual(digest(source), pin)
            with tarfile.open(candidate) as package:
                self.assertEqual(package.getmember(f'{root}/mds-app').mode, 0o755)
                actual = {member.name.removeprefix(root + '/'): package.extractfile(member).read()
                          for member in package}
            self.assertEqual(actual, payload | {LIBRARY: b'rust'})
            make_archive(source, payload | {'libvkd3d-shader.so': b'alternate'})
            with self.assertRaisesRegex(RuntimeError, 'SHA-256 differs'):
                prepare_package(source, pin, output, rust)
            with self.assertRaisesRegex(RuntimeError, 'one shader library'):
                prepare_package(source, digest(source), output, rust)

    def test_mme_compare_rejects_animation_frame_reuse(self):
        golden = FIXTURES / 'mmegold'
        compare = [sys.executable, '-I', ROOT / 'tools/package/compare.py', '--mme']
        with tempfile.TemporaryDirectory() as scratch:
            (Path(scratch) / 'anime-4.png').write_bytes((golden / 'anime-0.png').read_bytes())
            bad = subprocess.run([*compare, scratch, golden, 'anime', '4'],
                                 capture_output=True, text=True, check=False)
            self.assertEqual(bad.returncode, 1, bad.stdout + bad.stderr)
            self.assertIn('MME golden rule (within 4 >= 0.995, flat == 0): FAIL', bad.stdout)


if __name__ == '__main__':
    unittest.main()
