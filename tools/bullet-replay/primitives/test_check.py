#!/usr/bin/env python3
"""再生する記録と、誤った実装を検出したという判定を検証する。"""
import gzip
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch
from zipfile import ZipFile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import check
import controls
import hosts
import mutations


class Replay(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.work = Path(directory.name).resolve()

    def test_captured_hosts_only(self):
        for system, machine in (("linux", "x86_64"), ("win32", "AMD64")):
            self.assertEqual(hosts.profile(system, machine), "x64")
        for system, machine in (("darwin", "arm64"), ("linux", "aarch64")):
            self.assertEqual(hosts.profile(system, machine), "arm64")
        for system, machine in (("win32", "ARM64"), ("darwin", "x86_64"), ("linux", "i686")):
            with self.assertRaises(ValueError):
                hosts.profile(system, machine)

    def test_archive_selection_and_damage(self):
        captures = hosts.stage(self.work)
        items = [r for capture in captures.values() for r in capture["archives"]]
        self.assertEqual(len({entry["artifact"] for entry in items}), 15)
        (self.work / f"{items[0]['artifact']}.zip").write_bytes(b"invalid")
        with self.assertRaisesRegex(ValueError, "ZIP"):
            hosts.verify_archives(self.work, self.work, check.ROOT / check.TESTS, captures)
        (self.work / "source.json").write_bytes((hosts.DATA / "source.json").read_bytes() + b" ")
        with self.assertRaisesRegex(ValueError, "目録"):
            hosts.stage(self.work, self.work)

    def test_changed_record_rejected(self):
        (self.work / "source.json").write_bytes((hosts.DATA / "source.json").read_bytes())
        (self.work / "factors-msvc.tsv.gz").write_bytes(gzip.compress(b"0\n"))
        with self.assertRaisesRegex(ValueError, "計測内容"):
            hosts.stage(self.work, self.work)

    def test_query_outputs_are_compared_in_full(self):
        check.stage_traces(self.work)
        hosts.stage(self.work)
        for arch in ("x64", "arm64"):
            paths = hosts.query_paths(self.work, arch)
            for name, (_, data) in paths.items():
                actual = self.work / (name + "-actual.tsv")
                actual.write_bytes(data.read_bytes().replace(b"\n", b"\r\n"))
            self.assertEqual(sum(v["lines"] for v in hosts.verify_actual(self.work, arch).values()),
                             15268)
            pair = self.work / "gjk-pair-actual.tsv"
            data = pair.read_bytes()
            lines = data.splitlines(keepends=True)
            for label, changed in (("truncated", data[:-2]), ("extra", data + lines[-1]),
                                   ("duplicate", lines[1] + b"".join(lines[1:])),
                                   ("reordered", lines[1] + lines[0] + b"".join(lines[2:]))):
                with self.subTest(arch=arch, change=label):
                    pair.write_bytes(changed)
                    with self.assertRaisesRegex(ValueError, "gjk-pair"):
                        hosts.verify_actual(self.work, arch)
        for x64, arm in zip(hosts.query_paths(self.work, "x64").values(),
                            hosts.query_paths(self.work, "arm64").values()):
            self.assertEqual(x64[0], arm[0])
            self.assertNotEqual(x64[1].read_bytes(), arm[1].read_bytes())

    def test_joint_fixture_restored_after_failure(self):
        tests = self.work / "tests"
        (tests / "solver_data").mkdir(parents=True)
        (tests / "pure_bullet").mkdir()
        files = {tests / "solver_data/native-x86_64.tsv": b"old",
                 tests / "solver_data/factors.tsv": b"factors",
                 tests / "pure_bullet/joint_solver.rs": b"assert_eq!(row_events, 20_580);\r\n"}
        for path, data in files.items():
            path.write_bytes(data)
        (self.work / "joint-msvc.tsv").write_bytes(b"new")
        (self.work / "factors-msvc.tsv").write_bytes(b"new factors")
        with self.assertRaisesRegex(RuntimeError, "中断"):
            with hosts.msvc_joint(self.work, tests):
                self.assertEqual((tests / "solver_data/native-x86_64.tsv").read_bytes(), b"new")
                self.assertEqual((tests / "solver_data/factors.tsv").read_bytes(), b"new factors")
                self.assertIn(b"20_640", (tests / "pure_bullet/joint_solver.rs").read_bytes())
                raise RuntimeError("中断")
        for path, data in files.items():
            self.assertEqual(path.read_bytes(), data)

    def test_full_selection(self):
        self.assertEqual(len(check.required_tests(False)), 97)
        tests = check.required_tests(True)
        self.assertEqual(len(tests), 11)
        for group in check.PROFILES:
            self.assertIn(mutations.TESTS[group][1], tests)

    def test_zip_and_current_records(self):
        records = check.stage_traces(self.work)
        self.assertEqual(len(records["files"]), 16)
        archive = self.work / "test.zip"
        with ZipFile(archive, "w") as saved:
            for name, filename in check.trace_paths():
                saved.write(self.work / filename, name)
        with self.assertRaisesRegex(ValueError, "SHA-256"):
            check.verify_archive(archive, self.work, records)
        records["sha256"] = hashlib.sha256(archive.read_bytes()).hexdigest()
        (self.work / "box-box-native.tsv").write_bytes(b"")
        with self.assertRaisesRegex(ValueError, "box-box/native"):
            check.verify_archive(archive, self.work, records)

    def test_fixed_paths_cannot_escape_fixture_directory(self):
        data = json.loads((HERE / "linux-x64/source.json").read_bytes())
        data["fixed"]["math/native.tsv"]["path"] = "../escape.tsv"
        with self.assertRaisesRegex(ValueError, "パス"):
            list(check.fixed_paths(data))

    def test_record_corruption(self):
        data = (HERE / "linux-x64/source.json").read_bytes()
        (self.work / "source.json").write_bytes(data)
        (self.work / "box-box-inputs.tsv.gz").write_bytes(gzip.compress(b"corrupt"))
        with self.assertRaisesRegex(ValueError, "box-box/inputs"):
            check.stage_traces(self.work, self.work)
        records = json.loads(data)
        del records["files"]["gjk-epa/native.tsv"]
        (self.work / "source.json").write_text(json.dumps(records), encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "不足"):
            check.stage_traces(self.work, self.work)

    def test_wake_comparison_detects_missing_and_unexpected_branches(self):
        data = b"I 7\nO sleep 2\nO wake_A_before\nO wake_A_after\n"
        rows = controls.wake_rows(data)
        self.assertNotIn(b"sleep", rows)
        controls.compare_wake(rows, rows, "test")
        for bad in (rows[:4], rows + b"O wake_B_after\n", rows.replace(b"_A", b"_B"), rows.rstrip()):
            with self.subTest(bad=bad), self.assertRaisesRegex(ValueError, "ケース 7"):
                controls.compare_wake(rows, bad, "test")

    def test_wake_observer_needs_both_call_sites(self):
        src = (check.ROOT / check.BULLET / "src/core/islands.rs").read_text(encoding="utf-8")
        test = (check.ROOT / check.TESTS / "pure_bullet/islands.rs").read_text(encoding="utf-8")
        self.assertEqual(controls.instrument(src, test)[0].count("crate::wake("), 4)
        for bad in (src + src, src.replace("activate(false,", "activate(true,", 1)):
            with self.assertRaises(ValueError):
                controls.instrument(bad, test)

    def test_signed_zero_matches_the_old_failure(self):
        data = json.loads((HERE / "linux-x64/source.json").read_bytes())
        raw = (check.ROOT / check.TESTS / "gjk_epa_data/raw-native-linux-x64.tsv").read_bytes()
        self.assertNotEqual(controls.sha(raw), data["signed_zero"]["native"])
        self.assertEqual(controls.sha(raw.replace(b"00000000", b"80000000", 1)),
                         data["signed_zero"]["native"])

    def test_summary_rejects_missing_duplicate_and_ignored(self):
        log = (b"test a ... ok\r\ntest b - should panic ... ok\r\n"
               b"test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;\r\n")
        self.assertEqual(check.check_results(log, {"a", "b"}), ["a", "b"])
        for invalid in (log.replace(b"test a", b"test c"), log.replace(b"test a", b"test b"),
                        log.replace(b"0 ignored", b"1 ignored"), log.replace(b"2 passed", b"12 passed")):
            with self.subTest(invalid=invalid), self.assertRaises(RuntimeError):
                check.check_results(invalid, {"a", "b"})

    def test_failed_run_removes_old_summary(self):
        report = self.work / "primitives.json"
        report.write_bytes(b"{}")
        failure = ValueError()
        with patch.object(sys, "argv", ["check.py", "--out-dir", str(self.work)]), \
                patch.object(check, "stage_traces", side_effect=failure):
            with self.assertRaises(ValueError) as raised:
                check.main()
        self.assertIs(raised.exception, failure)
        self.assertEqual(list(self.work.iterdir()), [])

    def test_mutation_inventory(self):
        cases = 0
        for group in mutations.TESTS:
            for edits in mutations.cases_for(group).values():
                self.assertTrue(mutations.mutate(check.ROOT / check.BULLET, edits))
                cases += 1
        self.assertEqual(cases, 80)
        self.assertEqual(len(mutations.checksums()), 74)

    def test_mutation_only_edits_unique_rust_sources(self):
        (self.work / "x.rs").write_bytes(b"aa")
        for changes in [[], [("x.rs", "a", "b")], [("x.rs", "a", "a")],
                        [("x.rs", "c", "a")], [("x.txt", "x", "y")], [("../x.rs", "x", "y")]]:
            with self.subTest(changes=changes), self.assertRaises(ValueError):
                mutations.mutate(self.work, changes)

    def test_mutation_restores_source_on_build_failure(self):
        original = b"before\r\n"
        path = self.work / "x.rs"
        path.write_bytes(original)

        def build():
            self.assertEqual(path.read_bytes(), b"after\n")
            raise RuntimeError("build failed")

        with patch.object(mutations, "cases_for", return_value={"one": [("x.rs", "before", "after")]}), \
                patch.object(mutations, "checksums", return_value={}):
            with self.assertRaisesRegex(RuntimeError, "build failed"):
                mutations.run("simplex", self.work, self.work, {}, {}, build)
        self.assertEqual(path.read_bytes(), original)


class Diagnosis(unittest.TestCase):
    def test_inequality(self):
        data = "assertion `left == right` failed: operation 12\n  left: (1, 0)\n right: (2, 0)"
        self.assertEqual(mutations.diagnostic(data, "operation "), data)
        for other in (data.replace("(2", "(1"), data.splitlines()[0], data.replace("operation", "event")):
            self.assertFalse(mutations.diagnostic(other, "operation "))

    def test_specific_failure_only(self):
        marker = "MDS_TEST"
        body = f"{marker}_BEGIN\n42\n{marker}_END"
        digest = hashlib.sha256(body.encode()).hexdigest()
        log = f"test check ... FAILED\nthread 'check' panicked at path:1\n{body}\n0 passed; 1 failed;"

        def failed(stdout, code=101):
            result = subprocess.CompletedProcess([], code, stdout)
            return mutations.mismatch(result, "check", marker, digest)

        self.assertTrue(failed(log))
        self.assertFalse(failed(log, 0))
        self.assertFalse(failed(log, 1))
        for bad in (log.replace("test check", "test other"), log.replace("42", "41"),
                    log.replace("_END", ""), log + "\n" + body, log + "\npanicked at test.rs"):
            self.assertFalse(failed(bad))


if __name__ == "__main__":
    unittest.main()
