"""Rust の数学検証ツールを旧 C++ 版の入出力と照合する。"""

import hashlib
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

HERE = Path(__file__).resolve().parent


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


@unittest.skipUnless(os.name == "nt" or "MDS_MATH_VECTORS" in os.environ, "Windows x64 用")
class WindowsVectors(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.exe = os.environ.get("MDS_MATH_VECTORS") or compile_tool(cls, "math_vectors")
        cls.fixtures = HERE.parents[1] / "tests/fixtures/rust/math"

    def test_d3dx(self):
        output = subprocess.check_output([self.exe, "d3dx"])
        self.assertNotIn(b"\r", output)
        expected = (self.fixtures / "d3dx-vectors.txt").read_text().splitlines()
        actual = output.decode().splitlines()
        self.assertEqual(actual[0], expected[0])
        self.assertTrue(actual[3].lower().endswith("d3dx9_43.dll"))
        self.assertEqual(len(actual), len(expected))
        # Intel i9-12900K と AMD EPYC 7763 では D3DX の出力が異なる。
        # どちらも旧 C++ の全入力・出力、件数、終端を照合する。
        if actual[4:] != expected[4:]:
            amd = "9f6adae3b0cfd93859f6fcd52f5d52be4d992be933322eba2480f833b9d09631"
            self.assertEqual(hashlib.sha256(b"\n".join(output.splitlines()[4:])).hexdigest(), amd)

    def test_seed(self):
        one = subprocess.check_output([self.exe, "d3dx", "--seed", "0x1"])
        self.assertEqual(one, subprocess.check_output([self.exe, "d3dx", "--seed", "1"]))
        self.assertIn(b"# seed=0x1\n", one)
        initial = (self.fixtures / "d3dx-vectors.txt").read_bytes().splitlines()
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
            reference = (self.fixtures / f"crt-digests-{mode}.txt").read_text().splitlines()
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
