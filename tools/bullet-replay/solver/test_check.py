"""保存基準、ビット比較、変異の判定、出力保護の境界を検査する。"""

from copy import deepcopy
from io import BytesIO
import json
import lzma
import os
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import Mock, patch

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from build import Build, diagnostic_solver, observe_simplex, overlay
import check
import common
import mixed
import mutations
import schema


class ArchiveChecks(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.index, cls.data = common.read_archive()

    def test_corpus(self):
        case = self.data["mixed"]
        inputs = case["input"].splitlines()
        self.assertEqual([int(row.split()[0]) for row in inputs], list(range(100)))
        self.assertEqual([int(row.split()[2], 16) for row in inputs[-4:]], [260, 260, 4, 4])
        self.assertEqual(len(case["stdout"].splitlines()), 200)
        self.assertEqual(case["coverage"]["events"], 77055)
        self.assertEqual(len(self.data["persistent"]), 84)
        self.assertEqual(sum(v["stdout"].count("G ") for v in self.data["persistent"].values()), 288)
        self.assertEqual(self.index["host"], common.LOCAL)

    def test_diagnostics_require_both_iteration_sites(self):
        source = (common.CORE / "solver.rs").read_text(encoding="utf-8")
        for anchor in ("                    iterations: 10,", "        for iteration in 0..10 {"):
            for changed in (source.replace(anchor, ""), source + "\n" + anchor):
                with self.subTest(anchor=anchor), self.assertRaises(ValueError):
                    diagnostic_solver(changed)

    def test_host_signatures(self):
        case = self.data["mixed"]
        for target, (_, count) in common.TARGETS.items():
            with self.subTest(target=target):
                profile = case["profiles"][target]
                mixed.pair_table(profile["pairs"], count)
                paths = profile["rust_sources"]
                ending = b"\r\n" if target.endswith("-windows-msvc") else b"\n"
                expected = {}
                for path in common.mixed_sources():
                    source = (common.ROOT / path).read_bytes().replace(b"\r\n", b"\n")
                    expected[path] = common.sha(source.replace(b"\n", ending))
                self.assertEqual(paths, expected)
                compiler = profile["rustc"].encode()
                with patch.object(mixed, "mixed_sources", return_value=expected):
                    host, _, inputs = mixed.select_profile(case, compiler)
                    self.assertEqual(host, target)
                    self.assertEqual(inputs, case["input"].encode().replace(b"\n", ending))
                    with self.assertRaises(ValueError):
                        mixed.select_profile(case, compiler + b"\n")
                with patch.object(mixed, "mixed_sources", return_value={}):
                    with self.assertRaises(ValueError):
                        mixed.select_profile(case, compiler)
        with self.assertRaises(ValueError):
            mixed.select_profile(case, b"host: x86_64-apple-darwin\n")

    def test_archive_integrity(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            original = (common.DATA / "index.json").read_bytes()
            with patch.object(common, "DATA", root):
                (root / "index.json").write_bytes(original + b" ")
                with self.assertRaisesRegex(ValueError, "索引"):
                    common.read_archive()
                (root / "index.json").write_bytes(original)
                (root / "cases.json.xz").write_bytes(b"bad")
                with self.assertRaisesRegex(ValueError, "cases.json.xz"):
                    common.read_archive()

    def test_mutation_sources(self):
        recipes = json.loads((common.HERE / "recipes.json").read_bytes())
        self.assertEqual({k: len(v) for k, v in recipes.items()}, mutations.COUNTS)
        for suite, variants in recipes.items():
            for name, edits in variants.items():
                with self.subTest(suite=suite, name=name):
                    self.assertTrue(mutations.changes_for(suite, edits))
        for edits in ([], [["solver.rs", "fn ", ""]], [["solver.rs", "missing()", ""]]):
            with self.assertRaises(ValueError):
                mutations.changes_for("mixed", edits)
        with self.assertRaises(ValueError):
            observe_simplex("")

    def test_dispatcher(self):
        for name, allocations, points in [("dispatcher", 126, 34), ("swap", 4, 0)]:
            case = self.data[name]
            raw, inputs = case["stdout"].encode(), case["input"].encode()
            schema.dispatcher(raw, inputs)
            allocated, shared = schema.native_dispatch(case["observer"])
            self.assertEqual((allocated, len(shared)), (allocations, points))
            for broken in (b"", raw.rstrip(), raw.replace(b" ", b"  ", 1), raw + b"Z 0\n", raw.rsplit(b"Z ", 1)[0]):
                with self.assertRaises(ValueError):
                    schema.dispatcher(broken, inputs)
        case = self.data["dispatcher"]
        lines = case["stdout"].splitlines()
        for kind, column, bad in [("O", 3, "29"), ("P", 4, "8"), ("M", 8, "5"),
                                  ("Q", 26, "2"), ("B", 4, "7FC00000"), ("L", 3, "2")]:
            row = next(line for line in lines if line.startswith(kind + " "))
            fields = row.split()
            fields[column] = bad
            raw = case["stdout"].replace(row, " ".join(fields), 1)
            with self.subTest(kind=kind), self.assertRaises(ValueError):
                schema.dispatcher(raw.encode(), case["input"].encode())
        for broken in ("RELEASE 0", "ALLOC 0", "ALLOC 0\nRELEASE 1", "ALLOC 0\nALLOC 0"):
            with self.assertRaises(ValueError):
                schema.native_dispatch(broken)
        with self.assertRaises(ValueError):
            schema.simplex(b"SIMPLEX 2\n")

    def test_world(self):
        for name, length, snapshots in [("objects", 478, 65), ("motion", 4748, 274)]:
            case = self.data[name]
            raw = case["stdout"].encode()
            lines = raw.splitlines()
            self.assertEqual(len(lines), length)
            self.assertEqual(len(case["observer"].splitlines()), snapshots)
            schema.world(name, raw, raw)
            schema.preserved(name, raw)
            for changed in (raw + lines[0], raw.removeprefix(lines[0] + b"\n"), raw.replace(b" N ", b" X ", 1)):
                with self.assertRaises(ValueError):
                    schema.world(name, changed, raw)
            fields = [("B", -5 if name == "motion" else -4, "0"), ("B", 8, "0000000g")]
            if name == "motion":
                fields.extend([("A", 5, "4"), ("B AP", -5, "6")])
            else:
                fields.extend([("J", 6, "2"), ("V Q", 3, "0"), ("O", 3, "bad")])
            for prefix, column, value in fields:
                row = next(line for line in lines if line.startswith(prefix.encode() + b" "))
                values = row.split()
                values[column] = value.encode()
                changed = raw.replace(row, b" ".join(values), 1)
                with self.subTest(name=name, prefix=prefix, column=column), self.assertRaises(ValueError):
                    schema.world(name, changed, raw)
            body = next(row for row in lines if row.startswith(b"B P "))
            signed_zero = raw.replace(body, body.replace(b"00000000", b"80000000", 1), 1)
            with self.assertRaises(ValueError):
                schema.preserved(name, signed_zero)
            if name == "objects":
                added = raw.replace(b"00000000", b"80000000", 1)
                schema.preserved(name, added)
                with self.assertRaises(ValueError):
                    check.compare(name, added, raw)

    def test_world_mutant_requires_valid_difference(self):
        raw = self.data["objects"]["stdout"].encode()
        fake = Mock()
        for actual in (raw, raw[:50], raw.rstrip(), raw.replace(b" ", b"  ", 1)):
            fake.execute.return_value = actual
            with self.assertRaises(ValueError):
                mutations.run_one(fake, Path("unused"), "objects", "survivor",
                                  [["runner.rs", "fn main()", "fn main() "]], self.data, b"")


class MixedChecks(unittest.TestCase):
    def setUp(self):
        self.pair = {"line": 1, "word": 13, "native": "ffc00000", "rust": "7fc00000",
                     "event": [71, 1, 0, -1, -1], "field": "pool[0].delta_linear[0]"}
        self.raw = b"71\t1\t0\t-1\t-1\t" + b"00000000\t" * 8 + b"7fc00000\n"
        self.native = self.raw.replace(b"7fc00000", b"ffc00000")

    def test_approved_pair_is_directional(self):
        self.assertEqual(mixed.native_line(self.raw, [self.pair]), self.native)
        for row in [self.native, self.raw.replace(b"71", b"72"), self.raw.rstrip(),
                    self.raw.replace(b"7fc00000", b"7fc00001"), self.raw[:12]]:
            with self.assertRaises(ValueError):
                mixed.native_line(row, [self.pair])
        for field, value in [("line", 0), ("word", 19), ("native", "7fc00000"), ("rust", "ffc00001"),
                             ("event", [70, 1, 0, -1, -1]), ("field", "pool[1].delta_linear[0]")]:
            with self.assertRaises(ValueError):
                mixed.pair_table([self.pair | {field: value}], 1)
        for pairs in ([], [self.pair, self.pair], [self.pair | {"line": 2}, self.pair]):
            with self.assertRaises(ValueError):
                mixed.pair_table(pairs, max(1, len(pairs)))

    def test_both_digests_and_every_unlisted_byte_are_required(self):
        host = common.LOCAL
        hashes = {"rust.trace": common.sha(self.raw), "native.trace": common.sha(self.native)}
        profile = {"captures": hashes, "pairs": [self.pair]}
        coverage = {"event_0": 1, "events": 1}
        with tempfile.TemporaryDirectory() as folder, patch.object(mixed, "DATA", Path(folder)), \
                patch.object(mixed, "TARGETS", {host: ("test", 1), "other": ("test", 1)}):
            (Path(folder) / "mixed.trace.xz").write_bytes(lzma.compress(self.native))
            for target in (host, "other"):
                result = mixed.compare_trace(BytesIO(self.raw), target, profile, coverage)
                self.assertFalse(result["raw_bit_equality"])
                for bad in [self.raw * 2, b"", self.raw.replace(b"00000000", b"80000000", 1),
                            self.raw.replace(b"00000000", b"7fc00000", 1)]:
                    with self.assertRaises(ValueError):
                        mixed.compare_trace(BytesIO(bad), target, profile, coverage)
                for name in hashes:
                    changed = deepcopy(profile)
                    changed["captures"][name] = "0" * 64
                    with self.assertRaises(ValueError):
                        mixed.compare_trace(BytesIO(self.raw), target, changed, coverage)
                with self.assertRaises(ValueError):
                    mixed.compare_trace(BytesIO(self.raw), target, profile, {"event_0": 0, "events": 1})

    def test_invalid_mutant_capture_is_not_a_detection(self):
        suffix = b"\t00000000" * 6 + b"\n"
        valid = b"".join(f"1\t{step}\t{kind}\t-1\t-1".encode() + suffix
                         for step in (0, 1) for kind in (0, 10))
        self.assertIsNone(mixed.mutant_trace(BytesIO(valid), valid, {1}))
        for bad in (b"", valid[:5], valid.split(b"\n", 1)[1], valid.replace(b"\t10\t", b"\t0\t", 1),
                    valid.replace(b"00000000", b"00000001", 1), valid.replace(b"00000000", b"z0000000", 1),
                    valid.replace(b"1\t", b"+1\t", 1), valid.replace(b"-1", b"0", 1), valid.replace(b"\n", b"\t00000000\n", 1)):
            with self.assertRaises(ValueError):
                mixed.mutant_trace(BytesIO(bad), valid, {1})
        final = b"1\t0\t00000000\n"
        for bad in (b"", final.rstrip(), final.replace(b"\n", b"\r\n"), final * 2, b"1\t0\tbad\n", b"2\t0\t00000000\n", b"1\t0\t00000000\t12345678\n"):
            with self.assertRaises(ValueError):
                mixed.final_rows(bad, final)


class IntegrityChecks(unittest.TestCase):
    def setUp(self):
        root = tempfile.TemporaryDirectory()
        self.addCleanup(root.cleanup)
        self.root = Path(root.name).resolve()

    def test_raw_bytes_membership_and_special_files(self):
        source = self.root / "src"
        source.mkdir()
        path = source / "solver.rs"
        path.write_bytes(b"x\n")
        original = common.snapshot(self.root, [source])
        path.write_bytes(b"x\r\n")
        self.assertNotEqual(original, common.snapshot(self.root, [source]))
        path.write_bytes(b"x\n")
        extra = source / "__pycache__"
        extra.mkdir()
        (extra / "new.rs").touch()
        self.assertNotEqual(original, common.snapshot(self.root, [source]))
        path.unlink()
        path.mkdir()
        with self.assertRaises(ValueError):
            common.snapshot(self.root, [source])
        path.rmdir()
        if hasattr(os, "mkfifo"):
            os.mkfifo(path)
            with self.assertRaises(ValueError):
                common.snapshot(self.root, [source])
            path.unlink()
        if os.name != "nt":
            path.symlink_to(extra)
            with self.assertRaises(ValueError):
                common.snapshot(self.root, [source])

    def test_module_paths_survive_visibility_and_attributes(self):
        root = self.root / "日本語 と空白"
        core = root / "core"
        core.mkdir(parents=True)
        runner = root / "persistent.rs"
        runner.write_text('#[path = "core/mod.rs"]\nmod core;\n', encoding="utf-8")
        folder = root / "generated"
        modules = {"solver": "pub ", "contact_solver": "pub ", "internal": "pub(crate) ", "private": ""}
        declarations = {name: f"{visibility}mod {name};" for name, visibility in modules.items()}
        (core / "mod.rs").write_text("#[allow(dead_code)]\n" + "\n".join(declarations.values()))
        for name in modules:
            (core / f"{name}.rs").write_text("fn original() {}")
        changes = {"solver.rs": "fn changed() {}", "private.rs": "fn private() {}"}
        with patch("build.CORE", core), patch("build.RUST", root):
            staged = overlay(folder, "persistent", changes)
        entry = (folder / "core.rs").read_text(encoding="utf-8")
        self.assertIn("#[allow(dead_code)]\n#[path = ", entry)
        self.assertIn((folder / "core.rs").as_posix(), staged.read_text(encoding="utf-8"))
        for name, declaration in declarations.items():
            filename = name + ".rs"
            target = (folder if filename in changes else core) / filename
            self.assertIn(f'#[path = "{target.as_posix()}"]\n{declaration}', entry)
            self.assertEqual((core / filename).read_text(), "fn original() {}")
            self.assertEqual((folder / filename).exists(), filename in changes)

    def test_existing_outputs_are_untouched(self):
        marker = self.root / "status.json"
        marker.write_bytes(b"previous result")
        with self.assertRaises(ValueError):
            check.check(self.root, False)
        self.assertEqual(marker.read_bytes(), b"previous result")
        with self.assertRaises(ValueError):
            check.check(common.HERE / "out", False)
        if os.name != "nt":
            target = self.root / "results"
            target.mkdir()
            out = self.root / "link"
            out.symlink_to(target, target_is_directory=True)
            with self.assertRaises(ValueError):
                check.check(out, False)
            self.assertFalse(list(target.iterdir()))

    def test_source_change_detected_even_on_failure(self):
        for disturbed in ("source", "generated"):
            for fail_early in (False, True):
                folder = self.root / f"{disturbed}-{fail_early}"
                sources = {"runner.rs": "unchanged"}

                def work(build, *args):
                    if disturbed == "source":
                        sources["extra.rs"] = "added"
                    else:
                        (build.generated / "extra.rs").touch()
                    if fail_early:
                        raise RuntimeError("initial error")

                with self.subTest(disturbed=disturbed, fail_early=fail_early), \
                        patch("build.sources", side_effect=lambda: dict(sources)), \
                        patch("check.sources", side_effect=lambda: dict(sources)), patch("check.verify", work):
                    with self.assertRaises(ValueError):
                        check.check(folder, True)
                    status = json.loads((folder / "status.json").read_bytes())
                    self.assertEqual(status["status"], "FAIL")
                    self.assertEqual(status["integrity"], "FAIL")
                    if fail_early:
                        self.assertEqual(status["error"], "initial error")

    def test_preserve_exit_code_and_source_violation_together(self):
        def work(build, *args):
            extra = build.generated / "added.rs"
            program = "import pathlib,sys; pathlib.Path(sys.argv[1]).touch(); raise SystemExit(9)"
            build.execute(self.root / "changed", [sys.executable, "-I", "-c", program, extra])

        with patch("build.sources", return_value={}), patch("check.sources", return_value={}), \
                patch("check.verify", work), self.assertRaises(ValueError):
            check.check(self.root, False)
        status = json.loads((self.root / "status.json").read_bytes())
        self.assertEqual(status["integrity"], "FAIL")
        self.assertIn("終了 9", status["error"])
        self.assertIn("生成ソース", status["integrity_error"])
        commands = json.loads((self.root / "commands.json").read_bytes())
        self.assertEqual(commands[0]["returncode"], 9)

    def test_early_error_never_leaves_a_pass_or_running_status(self):
        with patch("build.sources", side_effect=ValueError("bad input")), self.assertRaises(ValueError):
            check.check(self.root, False)
        status = json.loads((self.root / "status.json").read_bytes())
        self.assertEqual(status["status"], "FAIL")
        self.assertEqual(status["integrity"], "FAIL")
        self.assertEqual(status["mutations"], "NOT_RUN")

    def test_compile_failure_crash_or_survivor_is_not_a_detection(self):
        with patch("build.sources", return_value={}):
            build = Build(self.root)
            for code, test in ((1, False), (101, True), (0, True)):
                command = [sys.executable, "-I", "-c", f"raise SystemExit({code})"]
                with self.assertRaises(ValueError):
                    build.execute(self.root / f"code-{code}", command, failing_test=test)


if __name__ == "__main__":
    unittest.main()
