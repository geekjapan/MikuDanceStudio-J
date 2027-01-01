#!/usr/bin/env python3
"""実機を使わない検査と、取得済みの証跡を一部変更する否定試験。"""

import argparse
import copy
import json
from pathlib import Path
import shutil
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import census
import common
import gpu
import measure
import native
import run

EVIDENCE = None


class Checks(unittest.TestCase):
    def test_windows_paths_from_copied_environment(self):
        # Windows の os.environ は dict にコピーした時点で大文字のキーだけを持つ。
        env = {"SYSTEMROOT": "Windows", "PROGRAMFILES": "Program Files"}
        with tempfile.TemporaryDirectory() as tmp, patch.object(sys, "platform", "win32"):
            out = Path(tmp) / "out"
            argv = ["run.py", "windows", "--out", str(out)]
            with patch.object(run.os, "environ", env), patch.object(sys, "argv", argv), \
                    patch.object(run, "profile", side_effect=StopIteration) as profile:
                with self.assertRaises(StopIteration):
                    run.main()
                self.assertEqual(profile.call_args.args[-1], Path("Windows/System32/d3dx9_43.dll"))
            with patch.object(shutil, "which", return_value=None), patch.object(census, "command") as run_cmd:
                census.acquire(out, env)
                self.assertEqual(run_cmd.call_args.args[2][0], Path("Program Files/LLVM/bin/llvm-objdump.exe"))

    def test_input_matrix_and_transform_order(self):
        inputs = common.inputs()
        source = inputs["floor-top.x"]
        for i, name in enumerate(("floor-identity.x", "floor-affine.x")):
            wrapped = inputs[name]
            self.assertTrue(wrapped.endswith(source[16:] + b"\n}\n"))
            self.assertEqual(wrapped[:16], source[:16])
            self.assertIn(",".join(map(str, common.MATRICES[i])).encode() + b";;", wrapped)
        records = inputs["transforms.bin"]
        self.assertEqual(len(records), 15 * 76)
        self.assertEqual(inputs["operations.bin"], records[4 * 76:5 * 76] + records[14 * 76:])
        pairs = measure.direct_reference()
        self.assertEqual([pairs[i][0][0] for i in (4, 14)], [0x3f800000, 0x3eaaaaab])

    def test_precision(self):
        self.assertEqual([measure.refine(w, seed) for w, seed in measure.SEEDS.items()],
                         [0x3f7fffff, 0x3eaaaaaa])
        measure.check_mxcsr([0x1f80, 0x1fbf])
        for pair in ([0x1f80, 0x3f80], [0x1f80], [0x1f80, 0x11f80]):
            with self.assertRaises(ValueError):
                measure.check_mxcsr(pair)

    def test_legacy_shadow_comparison(self):
        records = common.inputs()["shadow.txt"].decode("ascii").strip().split("\n\n")
        self.assertEqual(len(records), 18)
        self.assertEqual(len({r.splitlines()[0] for r in records}), 18)
        calls = [r for r in records[0].splitlines() if r.startswith("CALL ")]
        self.assertEqual(calls, ["CALL 0 A 0 0 0 0 0", "CALL 1 M 0 0 0 42 1", "CALL 2 M 1 0 0 42 1"])
        self.assertNotIn(b"CALL 0 A", common.inputs()["mutant.txt"])

    def test_shadow_device_excludes_captured_floor(self):
        calls = [line.split()[2:] for line in common.inputs()["shadow.txt"].decode("ascii")
                 .split("\n\n")[0].splitlines() if line.startswith("CALL ")]
        trace = (common.ORACLE / "shadow-device.txt").read_text(encoding="ascii").splitlines()
        self.assertEqual(gpu.shadow_device_calls(calls, trace), calls[1:])
        for changed in (trace[1:], trace + trace[-1:], [trace[0], "DrawIndexedPrimitive 4 0 0 4 0 2", *trace[2:]],
                        [*trace[:-1], "DrawIndexedPrimitive 4 0 0 16 0 13"]):
            with self.assertRaises(ValueError):
                gpu.shadow_device_calls(calls, changed)

    def test_shadow_gate_leaves_the_old_experiment_unchanged(self):
        self.assertEqual(common.sample.FAILURES, {"selfshadow_30", "skin_0", "skin_30"})

    def test_current_golden_rejects_legacy_skin_failures_and_missing_tests(self):
        names = list(gpu.CONTRACT["calls"])
        rows = [f"test {name} ... ok" for name in names]
        summary = f"test result: ok. {len(names)} passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 1.23s"
        self.assertEqual(gpu.golden_results("\n".join([*rows, summary]), ""), dict.fromkeys(names, "ok"))
        for replacement in ("test skin_0 ... FAILED", "test skin_30 ... ok", ""):
            altered = [replacement if row == "test skin_0 ... ok" else row for row in rows]
            with self.subTest(replacement=replacement), self.assertRaises(ValueError):
                gpu.golden_results("\n".join([*altered, summary]), "")
        with self.assertRaises(ValueError):
            gpu.golden_results("\n".join([*rows, summary]), "SKIP")

    def test_legacy_geometry_controls(self):
        old = common.sample.load_json((common.ORACLE / "geometry.json").read_bytes())
        base = old["canonical"]
        self.assertEqual(base["indices"], old["scale"]["indices"])
        self.assertNotEqual(base["world"], old["scale"]["world"])
        self.assertNotEqual(base["upload"], old["scale"]["upload"])
        self.assertEqual(base["indices"][:2][::-1] + base["indices"][2:], old["winding"]["indices"])
        for key in ("world", "upload"):
            self.assertEqual(base[key], old["winding"][key])

    def test_cargo_rejects_duplicate_terminal_and_unknown_target(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            file = root / "build.stdout"
            row = {"reason": "compiler-artifact", "target": {"name": "test"}, "profile": {"test": True},
                   "executable": "test.exe", "filenames": ["test.exe"]}
            end = {"reason": "build-finished", "success": True}
            for rows in [[row, end, row], [row, end, end], [row, row, end], [end],
                         [row, {**end, "success": False}], [row, {**end, "success": 1}]]:
                file.write_text("".join(json.dumps(r) + "\n" for r in rows), encoding="utf-8")
                with self.assertRaises(ValueError):
                    common.cargo_artifact(root, "build", "test", True)

    def test_no_capture_on_invalid_mode(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            common.write_json(root / "sha256.json", {"files": {}, "sources": common.sources(), "mode": "new"})
            with patch("subprocess.run", side_effect=AssertionError("実行は禁止")), self.assertRaises(ValueError):
                run.verify(root)

    def test_edited_files(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            receipt = root / "log"
            receipt.write_bytes(b"original")
            common.write_json(root / "sha256.json", {"files": common.records(root)})
            for change in (lambda: receipt.write_bytes(b"edited"), receipt.unlink,
                           lambda: (root / "new").write_bytes(b"new")):
                change()
                with self.assertRaisesRegex(ValueError, "改変"):
                    run.verify(root)
                receipt.write_bytes(b"original")

    def test_rejects_invalid_pe(self):
        with self.assertRaises(ValueError):
            census.Image(bytes(640))

    def test_duplicate_json_and_nonfinite_input(self):
        for text in ('{"a":1,"a":2}', '{"a":1e999}', '{"a":NaN}'):
            with self.assertRaises(ValueError):
                common.sample.load_json(text)


class Captured(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.out = Path(scratch.name)
        self.profile = EVIDENCE / "opt2" if self.mode == "windows" else EVIDENCE

    def test_profile_rejects_broken_chain(self):
        log = (self.profile / "observed/profile.stdout").read_text(encoding="utf-8")
        original = [line for line in log.splitlines() if line.startswith("FP ")]
        changes = [
            ("witness", lambda row: row["received"].__setitem__(2, row["received"][0])),
            ("witness", lambda row: row["bytes"].pop()),
            ("operation", lambda row: row["values"].__setitem__(1, 0)),
            ("operation", lambda row: row["samples"].__setitem__(1, row["samples"][0] ^ 0x4000)),
            ("merge-lineage", lambda row: row["rows"][2].__setitem__(0, 0)),
            ("final-adjusted", lambda row: row["indices"].reverse()),
            ("direct", lambda row: row.update({"point": 99})),
        ]
        for stage, mutate in changes:
            with self.subTest(stage=stage):
                old = next(line for line in original if common.sample.load_json(line[3:])["stage"] == stage)
                row = common.sample.load_json(old[3:])
                mutate(row)
                (self.out / "profile.stdout").write_text(log.replace(old, "FP " + json.dumps(row), 1), encoding="utf-8")
                with self.assertRaises(ValueError):
                    measure.trace(self.out, True)

    def test_native_rejects_gaps_in_reciprocal_instructions(self):
        original = self.profile / "observed"
        copy = self.out / "observed"
        copy.mkdir()
        for name in ("profile.exe", "profile.stdout"):
            shutil.copyfile(original / name, copy / name)
        image = census.Image((copy / "profile.exe").read_bytes())
        _, (start, end) = census.roots(copy, image, "profile")
        # 四則演算の個数だけでは見つからない転送命令の欠落・二重記録も拒否する。
        target = "profile-code.stdout"
        with (original / target).open("rb") as stream:
            interval = []
            for line in stream:
                match = census.LINE.match(line)
                if match and start <= int(match[1], 16) - image.base < end:
                    interval.append(line)
        index = next(i for i, line in enumerate(interval[1:-1], 1)
                     if census.LINE.match(line)[3].startswith(b"mov"))
        for copies in (0, 2):
            with self.subTest(copies=copies):
                damaged = interval[:index] + [interval[index]] * copies + interval[index + 1:]
                (copy / target).write_bytes(b"".join(damaged))
                with self.assertRaisesRegex(ValueError, "欠落または重複"):
                    census.verify(copy, "profile")

    def test_native_rejects_changed_dll_or_mesh(self):
        original = self.profile / "observed"
        shutil.copyfile(original / "dll.json", self.out / "dll.json")
        rows = native.rows(original)
        for stage, key in [("dll", "rvas"), ("record", "table"), ("raw", "indices"),
                           ("direct", "coord"), ("operation", "vector")]:
            changed = copy.deepcopy(rows)
            next(r for r in changed if r["stage"] == stage)[key][0] = 7
            (self.out / "native.stdout").write_text("".join("DX " + json.dumps(r) + "\n" for r in changed),
                                                   encoding="utf-8")
            with self.assertRaises(ValueError):
                native.verify(self.out, True)

    def test_gpu_skin_depth(self):
        # 基点 aea1dd2f の 2 枚は超過数と最大誤差の両方で不合格。
        # 合否が同じでも個別投影の誤差に戻った場合は検出する。
        report = common.sample.load_json((EVIDENCE / "result.json").read_bytes())
        images = {row["test"]: row for row in report["images"]}
        for test, peak, error, over, total in (
            ("skin_0", [327, 237], 78, 147, 6935),
            ("skin_30", [360, 148], 112, 245, 7225),
        ):
            with self.subTest(test=test):
                image = images[test]
                metrics = image["metrics"]
                maxima = image["maxima"]
                self.assertEqual(maxima["documented_point"], peak)
                self.assertEqual(maxima["documented_error"], error)
                self.assertEqual(metrics["pixels"], 205206)
                self.assertTrue(metrics["passes"])
                self.assertLessEqual(metrics["over4"], 20)
                self.assertLessEqual(metrics["max"], 48)
                self.assertLess(metrics["over4"], over)
                self.assertLess(metrics["sum"], total)
                point, = [p for p in image["points"] if [p["x"], p["y"]] == peak]
                self.assertFalse(point["masked"])
                observed = max(abs(point["observer"][k] - point["golden"][k]) for k in range(3))
                self.assertEqual(maxima["actual_point_error"], observed)
                self.assertLess(observed, error)
                self.assertTrue(any(p["samples"] != p["accumulation_samples"] for p in image["points"]))

    def test_gpu_rejects_missing_or_truncated_accumulation(self):
        path = EVIDENCE / "samples/skin_0-0"
        shutil.copytree(path, self.out / path.name)
        call = self.out / path.name
        good = common.sample.capture_call(call, gpu.CONTRACT, accumulation=True)
        stages = call / "accumulation.bin"
        original = stages.read_bytes()
        for changed in (b"", bytes([2]) + original[1:]):
            stages.write_bytes(changed)
            with self.assertRaisesRegex(ValueError, "accumulation sample order/sources"):
                common.sample.capture_call(call, gpu.CONTRACT, accumulation=True)
        stages.write_bytes(original)
        index = next(i for i, entry in enumerate(good["accumulation"]) if entry["source"] == "composited")
        sample = call / f"accumulation-{index}.rgba"
        sample.write_bytes(b"")
        with self.assertRaisesRegex(ValueError, "accumulation sample size"):
            common.sample.capture_call(call, gpu.CONTRACT, accumulation=True)

    def test_gpu_shadow_boundaries(self):
        result = common.sample.load_json((EVIDENCE / "result.json").read_bytes())
        rows = {row["test"]: row for row in result["images"]}
        for name in ("selfshadow_0", "selfshadow_30", "selfshadow4096_0", "selfshadow4096_30"):
            with self.subTest(name=name):
                self.assertTrue(rows[name]["metrics"]["passes"])
        maxima = rows["selfshadow_30"]["maxima"]
        self.assertEqual(maxima["documented_error"], 56)
        self.assertEqual(len(maxima["actual_point_errors"]), 3)
        self.assertLessEqual(max(maxima["actual_point_errors"]), 4)

    def test_gpu_rejects_extra_filtered_tests(self):
        device = common.sample.load_json((EVIDENCE / "result.json").read_bytes())["device"]
        source = EVIDENCE / "scale"
        shutil.copyfile(source / "golden2.stderr", self.out / "golden2.stderr")
        stdout = (source / "golden2.stdout").read_text(encoding="utf-8")
        count = len(gpu.CONTRACT["calls"]) - 1 + gpu.FILTERED
        changed = stdout.replace(f"{count} filtered out", f"1{count} filtered out")
        self.assertNotEqual(changed, stdout)
        (self.out / "golden2.stdout").write_text(changed, encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "床の変形が未実行"):
            gpu.variant_report(self.out, device)

    def test_gpu_rejects_draw_changes(self):
        log = (EVIDENCE / "observed/golden2.stderr").read_text(encoding="utf-8")
        gpu.draw_report(log)
        for tag in ("step", "state", "upload", "model", "draw", "indices", "encode"):
            damaged = log.replace(f"RR {tag} ", "RR missing ", 1)
            with self.assertRaises(ValueError):
                gpu.draw_report(damaged)
        for variant in ("scale", "winding"):
            with self.assertRaises(ValueError):
                gpu.draw_report(log, variant)


def load_tests(loader, tests, pattern):
    suite = loader.loadTestsFromTestCase(Checks)
    if EVIDENCE:
        Captured.mode = common.sample.load_json((EVIDENCE / "sha256.json").read_bytes())["mode"]
        for name in loader.getTestCaseNames(Captured):
            if ((Captured.mode in ("windows", "cpu") and name.startswith("test_profile_")) or
                    (Captured.mode == "windows" and name.startswith("test_native_")) or
                    (Captured.mode == "gpu" and name.startswith("test_gpu_"))):
                suite.addTest(Captured(name))
    return suite


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--evidence", type=Path)
    EVIDENCE = parser.parse_args().evidence
    unittest.main(argv=[sys.argv[0]])
