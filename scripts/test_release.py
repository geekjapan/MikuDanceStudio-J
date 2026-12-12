"""タグの整合、CPU 種別、同梱物、再展開時の改変検知をローカルで検証する。"""
from pathlib import Path
import struct
import subprocess
import sys
import tarfile
import tempfile
import unittest
from unittest.mock import patch
import warnings
import zipfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
import release


def binary(target, executable):
    data = bytearray(256)
    if target == "windows-x64":
        data[:2] = b"MZ"
        struct.pack_into("<I", data, 60, 128)
        struct.pack_into("<4sH16xHH", data, 128, b"PE\0\0", 0x8664,
                         2 if executable else 0x2002, 0x20B)
    elif target.startswith("linux-"):
        data[:6] = b"\x7fELF\x02\x01"
        struct.pack_into("<HH", data, 16, 2 if executable else 3, 62 if target == "linux-amd64" else 183)
        struct.pack_into("<QQ", data, 24, 4096 if executable else 0, 64)
        struct.pack_into("<HH", data, 54, 56, 1)
        struct.pack_into("<I", data, 64, 3 if executable else 1)
    else:
        struct.pack_into("<II4xI", data, 0, 0xFEEDFACF, 0x0100000C, 2 if executable else 6)
    return bytes(data)


class Release(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.tag = "v" + release.version()

    def package(self, target, tag=None):
        inputs = self.root / target
        inputs.mkdir(exist_ok=True)
        exe = inputs / release.TARGETS[target].exe
        exe.write_bytes(binary(target, True))
        for lib in release.runtime_files(target):
            (inputs / lib).write_bytes(binary(target, False))
        (inputs / "MMDxShow.dll").write_bytes(b"not part of mds-app")
        return release.package(target, exe, inputs, self.root, tag)

    def test_version_format_and_windows_resource_boundary(self):
        with patch.object(release, "ROOT", self.root):
            for value in ("0.00", "01.01", "1.1", "1.001", "65536.00", "1.00-beta", "1.00\n2.00"):
                (self.root / "VERSION").write_text(value)
                with self.subTest(value=value), self.assertRaises(ValueError):
                    release.version()
            (self.root / "VERSION").write_text("65535.08\n")
            self.assertEqual(release.version(), "65535.08")

    def test_ref_is_an_existing_tag_at_head(self):
        with patch.object(release, "revision", side_effect=["abc", "abc"]) as revision:
            release.check_tag(self.tag, True)
            self.assertEqual(revision.call_args_list[0].args, (f"refs/tags/{self.tag}",))
        with patch.object(release, "revision", side_effect=["abc", "def"]), self.assertRaises(ValueError):
            release.check_tag(self.tag, True)
        with patch.object(release, "revision", side_effect=subprocess.CalledProcessError(1, "git")), \
                self.assertRaises(subprocess.CalledProcessError):
            release.check_tag(self.tag, True)
        for value in ("", self.tag[1:], self.tag + "-rc", "refs/tags/" + self.tag, "v99999.99"):
            with self.subTest(tag=value), self.assertRaises(ValueError):
                release.check_tag(value)
        with self.assertRaises(ValueError):
            release.stem("linux-amd64", self.tag)

    def test_cross_platform_packages_round_trip(self):
        for target, info in release.TARGETS.items():
            with self.subTest(target=target):
                tag = self.tag if target == "windows-x64" else None
                archive = self.package(target, tag)
                if tag:
                    self.assertEqual(archive.name, f"MikuDanceStudio-{tag}-windows-x64.zip")
                directory = self.root / ("unpack-" + target)
                exe = release.unpack(archive, target, directory, tag)
                self.assertEqual(exe.name, info.exe)
                self.assertEqual(exe.read_bytes(), binary(target, True))
                self.assertFalse((directory / "MMDxShow.dll").exists())
                self.assertFalse((directory / "Data/MMDxShow.dll").exists())
                self.assertFalse((directory / "MikuDanceStudio.exe").exists())
                self.assertEqual((directory / "VERSION").read_bytes(), (release.ROOT / "VERSION").read_bytes())
                self.assertTrue((directory / "licenses/vkd3d/SOURCE.md").is_file())
                self.assertTrue((directory / "licenses/bullet-2.75/LICENSE.txt").is_file())

    def test_mislabeled_or_truncated_binary_is_rejected(self):
        for target, info in release.TARGETS.items():
            for other in release.TARGETS:
                if target != other:
                    with self.subTest(target=target, other=other), self.assertRaises(ValueError):
                        release.check_binary(target, info.exe, binary(other, True))
            with self.assertRaises(ValueError):
                release.check_binary(target, info.exe, binary(target, True)[:25])
        exe = release.TARGETS["windows-x64"].exe
        dll = release.TARGETS["windows-x64"].library
        pe = bytearray(binary("windows-x64", True))
        with self.assertRaises(ValueError):
            release.check_binary("windows-x64", dll, pe)
        for machine in (0x14C, 0xAA64):
            struct.pack_into("<H", pe, 132, machine)
            with self.assertRaises(ValueError):
                release.check_binary("windows-x64", exe, pe)

    def test_linux_pie_is_distinct_from_shared_library(self):
        for target in ("linux-amd64", "linux-arm64"):
            info = release.TARGETS[target]
            pie = bytearray(binary(target, True))
            struct.pack_into("<H", pie, 16, 3)
            release.check_binary(target, info.exe, pie)
            with self.assertRaises(ValueError):
                release.check_binary(target, info.library, pie)
            with self.assertRaises(ValueError):
                release.check_binary(target, info.exe, binary(target, False))
            for field, offset, value in (("<Q", 24, 0), ("<Q", 32, 224), ("<H", 54, 0),
                                         ("<H", 56, 4), ("<I", 64, 1)):
                broken = bytearray(pie)
                struct.pack_into(field, broken, offset, value)
                with self.assertRaises(ValueError):
                    release.check_binary(target, info.exe, broken)

    def test_runtime_is_required_and_old_zip_is_preserved(self):
        archive = self.package("windows-x64", self.tag)
        before = archive.read_bytes()
        inputs = self.root / "windows-x64"
        (inputs / "libgcc_s_seh-1.dll").unlink()
        with self.assertRaises(FileNotFoundError):
            release.package("windows-x64", inputs / "mds-app.exe", inputs, self.root, self.tag)
        self.assertEqual(archive.read_bytes(), before)

    def test_modified_archives_are_rejected_even_with_a_new_checksum(self):
        for failure in ("checksum", "traversal", "duplicate", "empty", "notice", "renamed-dll"):
            with self.subTest(failure=failure):
                archive = self.package("windows-x64", self.tag)
                stem = archive.stem
                digest = archive.with_name(archive.name + ".sha256")
                if failure == "checksum":
                    digest.write_bytes(b"bad checksum")
                else:
                    with warnings.catch_warnings(), zipfile.ZipFile(archive, "w") as bundle:
                        warnings.simplefilter("ignore", UserWarning)
                        if failure == "traversal":
                            bundle.writestr(f"{stem}/../unexpected.txt", b"bad")
                        elif failure == "duplicate":
                            for _ in range(2):
                                bundle.writestr(f"{stem}/mds-app.exe", binary("windows-x64", True))
                        elif failure == "notice":
                            bundle.writestr(f"{stem}/licenses/LICENSE", b"changed")
                        elif failure == "renamed-dll":
                            bundle.writestr(f"{stem}/mds-app.exe", binary("windows-x64", False))
                    digest.write_bytes(release.checksum(archive))
                with self.assertRaises(ValueError):
                    release.unpack(archive, "windows-x64", self.root / failure, self.tag)
                self.assertFalse((self.root / "unexpected.txt").exists())

    def test_tar_symlink_is_rejected(self):
        archive = self.root / "example.tar.gz"
        with tarfile.open(archive, "w:gz") as bundle:
            entry = tarfile.TarInfo("package/mds-app")
            entry.type = tarfile.SYMTYPE
            entry.linkname = "../../elsewhere"
            bundle.addfile(entry)
        with self.assertRaises(ValueError):
            list(release.members(archive, "linux-amd64"))


if __name__ == "__main__":
    unittest.main()
