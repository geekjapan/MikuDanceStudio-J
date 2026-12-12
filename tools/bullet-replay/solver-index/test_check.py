#!/usr/bin/env python3
"""元記録の解釈、登録順、使用中の所有者、照合失敗時の扱いを検査する。"""
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import build
import check
import reference


class Records(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data = reference.load(None)

    def test_reverse_control_checks_each_phase(self):
        observed = self.data["observed-events"]
        reversed_data = check.reversed_events(observed)
        self.assertEqual(check.reversed_events(reversed_data), observed)
        for name in (b"setup_a", b"finish"):
            bad = observed.replace(b"access " + name, b"missing", 1)
            with self.assertRaises(ValueError):
                check.reversed_events(bad)
        with self.assertRaises(ValueError):
            check.compare(reversed_data, observed, "順序")

    def test_coverage(self):
        scenes = check.characterize(self.data)
        self.assertEqual(len(scenes), 36)
        self.assertEqual(sum(s["groups"] for s in scenes.values()), 96)
        self.assertEqual(sum(s["reset_changes_velocity"] for s in scenes.values()), 6)
        self.assertEqual(sum(len(s["retained"]) for s in scenes.values()), 12)
        self.assertEqual(sum(bool(s["outside_live_size"]) for s in scenes.values()), 4)
        self.assertEqual(sum(s["outside_live_size"] for s in scenes.values()), 168)

    def test_repeated_case_and_different_order_fail(self):
        data = self.data["original"]
        for changed in (data + data, data.replace(b"k0-o012-n1", b"k0-o021-n1"),
                        data.replace(b"k0-o012-n1", b"k3-o012-n1")):
            with self.assertRaises(ValueError):
                check.split_cases(changed)

    def test_aliases_and_unoccupied_entries_are_separate(self):
        cases = check.characterize(self.data)
        self.assertEqual(cases["k0-o012-n2"]["outside_live_size"], 0)
        self.assertEqual(cases["k0-o012-n2"]["retained"], [0, 0])
        self.assertEqual(cases["k0-o210-n2"]["outside_live_size"], 42)
        self.assertEqual(cases["k1-o210-n2"]["retained"], [])

    def test_missing_reset_rejected(self):
        data = dict(self.data, reset=self.data["original"])
        with self.assertRaisesRegex(ValueError, "速度"):
            check.characterize(data)

    def test_invalid_association_rejected(self):
        data = self.data.copy()
        data["observed-events"] = data["observed-events"].replace(b"owner=-3", b"owner=0", 1)
        with self.assertRaisesRegex(ValueError, "所有者"):
            check.characterize(data)

    def test_input_and_float_bits_are_exact(self):
        output = self.data["original"]
        for changed in (output + b"\n", output[:-1], output.replace(b"00000000", b"80000000", 1)):
            with self.assertRaisesRegex(ValueError, "行目"):
                check.compare(changed, output, "original")

    def test_older_result_does_not_survive_a_failed_run(self):
        with tempfile.TemporaryDirectory() as folder:
            report = Path(folder) / "solver-index.json"
            report.write_bytes(b"{}")
            with patch.object(sys, "argv", ["check.py", "--out-dir", folder]), \
                    patch.object(reference, "load", side_effect=ValueError):
                with self.assertRaises(ValueError):
                    check.main()
            self.assertFalse(report.exists())


class Observation(unittest.TestCase):
    @staticmethod
    def accesses(order):
        return "\n".join(f"access line={line} index={i} size=3 capacity=4 owner={i - 1}"
                         for line in (1510, 1511, 1512) for i in order)

    def test_compiler_argument_order_is_immaterial(self):
        forward = list(reference.events(self.accesses([1, 2])))
        backward = list(reference.events(self.accesses([2, 1])))
        self.assertEqual(forward, backward)
        self.assertEqual(len(forward), 2)
        alias = list(reference.events(self.accesses([1, 1])))
        self.assertEqual(alias[0], alias[1])
        self.assertNotEqual(forward, alias)

    def test_missing_or_reordered_access_is_rejected(self):
        valid = self.accesses([1, 2])
        for bad in (valid.replace("1510", "1511"), valid.rsplit("\n", 1)[0],
                    valid.replace("owner=0", "owner=1", 1), valid.replace("index=1", "index=4"),
                    valid.replace("size=3", "size=5"), valid.replace("owner=1", "owner=-3")):
            with self.assertRaises(ValueError):
                list(reference.events(bad))

    def test_reversal_does_not_affect_reset(self):
        with tempfile.TemporaryDirectory() as folder:
            core = Path(folder)
            for name in ("solver.rs", "contact_solver.rs"):
                src = build.CRATES / "mds-bullet/src/core" / name
                (core / name).write_bytes(src.read_bytes())
            build.instrument(core)
            before = {f: f.read_bytes() for f in core.iterdir()}
            build.reverse_access_order(core)
            for f, original in before.items():
                self.assertNotEqual(f.read_bytes(), original)
            build.reverse_access_order(core, restore=True)
            for f, original in before.items():
                self.assertEqual(f.read_bytes(), original)

    def test_instrumentation_only_modifies_one_site(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "example.rs"
            path.write_bytes(b"one\ntwo\none\n")
            for key in ("one", "three"):
                with self.assertRaises(ValueError):
                    build.edit(path, key, "replacement")
            self.assertEqual(path.read_bytes(), b"one\ntwo\none\n")


if __name__ == "__main__":
    unittest.main()
