"""Rust の数学検証ツールを旧 C++ 版の入出力と照合する。"""

import hashlib
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
FIXTURES = HERE.parents[1] / "tests/fixtures/rust/math"


def compile_tool(case, stem):
    work = tempfile.TemporaryDirectory()
    case.addClassCleanup(work.cleanup)
    exe = Path(work.name) / (stem + (".exe" if os.name == "nt" else ""))
    subprocess.run(["rustc", "--edition=2021", "-O", HERE / f"{stem}.rs", "-o", exe], check=True)
    return exe


class HostDigest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.exe = compile_tool(cls, "math_digest_host")

    def test_filtered_blocks_in_output_order(self):
        # 8103cfbd の math_digest_host.cpp を Linux x86_64 で実行した出力。
        expected = """# math-digest 1 source=det_math.h blocks=0..2 block_size=1048576
digest sinf 0 a27436c75748b552
digest sinf 1 cfcb21a4e8e622f4
digest atan2f 0 1dcff4cddba566c8
digest atan2f 1 2a7b951918033990
digest powf 0 7d1fb7b26f34708a
digest powf 1 3fc5715692c774e3
"""
        for threads in ["0", "2"]:
            run = subprocess.run(
                [self.exe, "--func", "powf,sinf,atan2f", "--blocks", "0", "2", "--threads", threads],
                capture_output=True, check=True,
            )
            self.assertEqual(run.stdout, expected.encode())
            self.assertEqual(len(run.stderr.splitlines()), 3)

    def test_decimal_prefix_matches_legacy_cli(self):
        run = subprocess.run(
            [self.exe, "--func", "sinf", "--blocks", "1x", "2", "--threads", "0"],
            capture_output=True, check=True,
        )
        self.assertEqual(run.stdout.splitlines()[1:], [b"digest sinf 1 cfcb21a4e8e622f4"])

    def test_last_block_has_only_nans(self):
        lines = subprocess.run(
            [self.exe, "--blocks", "4095", "4096"], capture_output=True, check=True
        ).stdout.decode().splitlines()
        names = "sinf cosf tanf asinf acosf atanf atan2f expf logf powf".split()
        self.assertEqual(lines[1:], [f"digest {fn} 4095 3de932d62c325071" for fn in names])

    def test_invalid_options(self):
        for args in ["--blocks 0 0", "--blocks 0 4097", "--blocks 1", "--threads", "--no-fma3"]:
            run = subprocess.run([self.exe, *args.split()], capture_output=True)
            self.assertEqual(run.returncode, 2)
            self.assertEqual(run.stdout, b"")


def d3dx_references():
    """旧 C++ で取得した 2 環境の本文を復元する。入力と戻り値は共通。"""
    windows = (FIXTURES / "d3dx-vectors.txt").read_bytes().splitlines()[4:]
    wine = windows.copy()
    slots = {
        tuple(row.split()[1:3]): i for i, row in enumerate(windows)
        if row.startswith(b"d3dx ")
    }
    for row in (FIXTURES / "d3dx-epyc7763-wine.txt").read_bytes().splitlines():
        name, index, *fields = row.split()
        i = slots.pop((name, index))
        changes = {field.partition(b"=")[0]: field for field in fields}
        allowed = {b"angle"} if name == b"quatToAxisAngle" else {b"det", b"out"}
        if not changes.keys() <= allowed:
            raise ValueError(f"D3DX の差分に出力以外の欄があります {row!r}")
        wine[i] = b" ".join(changes.get(w.partition(b"=")[0], w) for w in windows[i].split())
    # 8103cfbd の旧 C++ が AMD EPYC 7763 と Wine 9.0 で出力した本文全体。
    original = "9f6adae3b0cfd93859f6fcd52f5d52be4d992be933322eba2480f833b9d09631"
    if hashlib.sha256(b"\n".join(wine)).hexdigest() != original:
        raise ValueError("旧 C++ の D3DX 出力を差分から復元できません")
    return windows, wine


def check_d3dx(body, *, wine):
    """角度は実行環境、ほかの演算は全行を通じて同じ CPU の記録と照合する。"""
    intel, amd = d3dx_references()
    if len(body) != len(intel):
        raise AssertionError(f"D3DX の行数 {len(body)}、期待値 {len(intel)}")
    use_amd = None
    for line, (actual, native, other) in enumerate(zip(body, intel, amd), start=5):
        if native.startswith(b"d3dx quatToAxisAngle "):
            # d3dx9_43.dll が呼ぶ msvcrt.acosf は Windows と Wine で異なる。
            expected = other if wine else native
        else:
            if use_amd is None and native != other:
                use_amd = actual == other
            expected = other if use_amd else native
        if actual != expected:
            raise AssertionError(f"D3DX {line} 行目\n期待値 {expected!r}\n実測値 {actual!r}")


class D3dxReferences(unittest.TestCase):
    def test_windows_angles_on_amd(self):
        intel, amd = d3dx_references()
        native_amd = [
            x if x.startswith(b"d3dx quatToAxisAngle ") else y
            for x, y in zip(intel, amd)
        ]
        check_d3dx(intel, wine=False)
        check_d3dx(amd, wine=True)
        check_d3dx(native_amd, wine=False)
        with self.assertRaises(AssertionError):
            check_d3dx(amd, wine=False)

    def test_no_mixed_cpu_or_one_bit_changes(self):
        intel, amd = d3dx_references()
        mixed = intel.copy()
        i = next(i for i, (x, y) in enumerate(zip(intel, amd)) if x != y)
        mixed[i] = amd[i]
        with self.assertRaises(AssertionError):
            check_d3dx(mixed, wine=False)
        for key in [b"a=", b"out=", b"angle="]:
            bad = intel.copy()
            i = next(i for i, row in enumerate(bad) if b" " + key in row)
            start = bad[i].index(b" " + key) + 1 + len(key)
            bits = int(bad[i][start:start + 8], 16) ^ 1
            bad[i] = bad[i][:start] + f"{bits:08x}".encode() + bad[i][start + 8:]
            with self.assertRaises(AssertionError):
                check_d3dx(bad, wine=False)


@unittest.skipUnless(os.name == "nt" or "MDS_MATH_VECTORS" in os.environ, "Windows x64 用")
class WindowsVectors(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.exe = os.environ.get("MDS_MATH_VECTORS") or compile_tool(cls, "math_vectors")

    def test_d3dx(self):
        output = subprocess.check_output([self.exe, "d3dx"])
        self.assertNotIn(b"\r", output)
        actual = output.splitlines()
        self.assertEqual(actual[0], b"# math-vectors 1 mode=d3dx")
        self.assertTrue(actual[3].lower().endswith(b"d3dx9_43.dll"))
        # Windows 以外では MDS_MATH_VECTORS に Wine 起動用のラッパーを渡す。
        with self.subTest(cpu=actual[1], module=actual[3]):
            check_d3dx(actual[4:], wine=os.name != "nt")

    def test_seed(self):
        one = subprocess.check_output([self.exe, "d3dx", "--seed", "0x1"])
        self.assertEqual(one, subprocess.check_output([self.exe, "d3dx", "--seed", "1"]))
        self.assertIn(b"# seed=0x1\n", one)
        initial = (FIXTURES / "d3dx-vectors.txt").read_bytes().splitlines()
        self.assertNotEqual(one.splitlines()[5], initial[5])

    def test_unsigned_seed_conversion(self):
        limit = subprocess.check_output([self.exe, "d3dx", "--seed", "0xffffffffffffffff"])
        self.assertIn(b"# seed=0xffffffffffffffff\n", limit)
        for seed in ["-1", "18446744073709551616"]:
            self.assertEqual(subprocess.check_output([self.exe, "d3dx", "--seed", seed]), limit)

    def test_ucrt(self):
        # Wine の UCRT と Windows の UCRT は一部の数学関数が異なる。
        names = ["sinf", "cosf", "logf"] if os.name == "nt" else ["sinf", "cosf"]
        for args in [[], ["--no-fma3"]]:
            output = subprocess.check_output(
                [self.exe, "crt", "--blocks", "1016", "1018", "--threads", "2",
                 "--func", ",".join(reversed(names)), *args]
            ).decode().splitlines()
            if args:
                self.assertIn("fma3_enabled=0 ", output[4])
            mode = "nofma3" if "fma3_enabled=0 " in output[4] else "fma3"
            reference = (FIXTURES / f"crt-digests-{mode}.txt").read_text().splitlines()
            expected = [
                line for line in reference
                if line.startswith("digest ") and line.split()[1] in names
                and line.split()[2] in ("1016", "1017")
            ]
            self.assertEqual(output[5:], [*expected, "# end crt"])

    def test_usage(self):
        for args in ["", "d3dx --threads 2", "d3dx --seed", "crt --blocks 2 2", "crt --other"]:
            run = subprocess.run([self.exe, *args.split()], capture_output=True)
            self.assertEqual(run.returncode, 2)
            self.assertEqual(run.stdout, b"")


if __name__ == "__main__":
    unittest.main()
