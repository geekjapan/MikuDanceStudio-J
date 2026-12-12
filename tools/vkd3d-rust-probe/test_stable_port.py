import shutil
import tempfile
import unittest
from pathlib import Path

from check_stable_port import SOURCE, verify


class PortTests(unittest.TestCase):
    def test_manifest_covers_every_unit(self):
        self.assertEqual(sum(p.startswith("src/") for p in verify(SOURCE)), 24)

    def test_modified_missing_and_unlisted_units(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "port"
            shutil.copytree(SOURCE, root, ignore=shutil.ignore_patterns("target"))
            extra = root / "src/extra.rs"
            extra.touch()
            with self.assertRaises(ValueError):
                verify(root)
            extra.unlink()
            unit = root / "src/vkd3d_shader/spirv.rs"
            unit.write_bytes(b"")
            with self.assertRaises(ValueError):
                verify(root)
            unit.unlink()
            with self.assertRaises(ValueError):
                verify(root)
