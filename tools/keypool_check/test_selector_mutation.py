"""表示キー検査の異常を、無関係な失敗と取り違えないことを確認する。"""

from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import check_selector_mutation as mutation

PANIC = """thread 'main' (71) panicked at crates/mds-edit/src/register.rs:1:34:
index out of bounds: the len is 2 but the index is 4294967295
"""
TRACE = """VIOLATION (3 hits): panic during edit
  shortest trace from a freshly loaded model:
    1. paste display key at frame 0
invalid keyframe pool

result: FAIL
"""
REPORT = PANIC * 3 + TRACE


class MutationTests(unittest.TestCase):
    def test_one_guard(self):
        self.assertEqual(mutation.remove_guard(mutation.GUARD), mutation.INDEX)
        for source in ("", mutation.GUARD * 2, mutation.INDEX):
            with self.assertRaises(ValueError):
                mutation.remove_guard(source)

    def test_requires_the_mutated_index_and_the_shortest_trace(self):
        mutation.require_detection(1, REPORT, 1)
        mutation.require_detection(1, REPORT.replace(" (71)", ""), 1)
        for status in (0, 2, -11, 101):
            with self.subTest(status=status), self.assertRaises(ValueError):
                mutation.require_detection(status, REPORT, 1)
        for log in (
            "compiler error",
            TRACE,
            PANIC,
            PANIC + REPORT,
            REPORT.replace("register.rs", "other_register.rs", 1),
            REPORT.replace("mds-edit", "other-crate", 1),
            REPORT.replace(":1:34:", ":2:34:", 1),
            REPORT.replace("4294967295", "3", 1),
            REPORT.replace("len is 2", "len is 0"),
            REPORT.replace("frame 0", "frame 1"),
            REPORT.replace("1. paste", "2. paste"),
            REPORT.replace("display", "bone"),
            REPORT.replace("VIOLATION", "WARNING"),
            REPORT.replace("result: FAIL", "result: PASS"),
            REPORT.replace("3 hits", "2 hits"),
        ):
            with self.subTest(log=log), self.assertRaises(ValueError):
                mutation.require_detection(1, log, 1)

    def test_copy_is_isolated_and_dump_must_survive(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary) / "repo"
            source = root / mutation.SOURCE
            source.parent.mkdir(parents=True)
            source.write_text(mutation.GUARD)
            runner = root / "tools/keypool_check/run.sh"
            runner.parent.mkdir(parents=True)
            artifacts = Path(temporary) / "artifacts"
            for status, replace in [(1, False), (2, False), (1, True)]:
                runner.write_text(
                    "#!/bin/sh\nset -eu\n"
                    f"grep -Fq '{mutation.INDEX.strip()}' '{mutation.SOURCE}' || exit 3\n"
                    'test "$CARGO_TARGET_DIR" = "$PWD/target" || exit 4\n'
                    'test "$1" = 1 && test "$2" = --dump || exit 5\n'
                    + ('echo broken > "$3"\n' if replace else "")
                    + "cat <<'OUTPUT'\n" + REPORT + "OUTPUT\n"
                    + f"exit {status}\n"
                )
                with patch.object(mutation, "__file__", str(runner.with_suffix(".py"))), patch(
                    "sys.argv", ["check_selector_mutation.py", str(artifacts)]
                ):
                    if status == 1 and not replace:
                        mutation.main()
                    else:
                        with self.assertRaises(ValueError):
                            mutation.main()
                self.assertEqual(source.read_text(), mutation.GUARD)
                self.assertEqual((artifacts / "mutation-exit.txt").read_text(), f"{status}\n")
                self.assertFalse((root / "target").exists())


if __name__ == "__main__":
    unittest.main()
