#!/usr/bin/env python3
"""表示キーの範囲検査を外したとき、最短の違反と実際の失敗箇所を確認する。"""

import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

SOURCE = Path("rust/crates/mds-edit/src/register.rs")
GUARD = """            let Some(bone) = rig.bones.get(sel.bone as usize) else {
                continue;
            };
"""
INDEX = "            let bone = &rig.bones[sel.bone as usize];\n"


def remove_guard(source):
    if source.count(GUARD) != 1:
        raise ValueError("expected exactly one production display-selector guard")
    return source.replace(GUARD, INDEX, 1)


def require_detection(status, log, line):
    if status != 1:
        raise ValueError(f"expected verifier violation exit 1, got {status}")
    # 3フレームの表示貼り付けが同じ場所で失敗する。別の panic の断片を混ぜない。
    panic = (
        rf"^thread 'main'(?: \(\d+\))? panicked at (?:[^\n]*/)?crates/mds-edit/src/register\.rs:{line}:\d+:\n"
        r"index out of bounds: the len is 2 but the index is 4294967295$"
    )
    if len(re.findall(panic, log, re.MULTILINE)) != 3 or log.count("panicked at ") != 3:
        raise ValueError("expected the three out-of-bounds panics at the mutated selector")
    trace = """VIOLATION (3 hits): panic during edit
  shortest trace from a freshly loaded model:
    1. paste display key at frame 0
invalid keyframe pool

result: FAIL"""
    if not log.rstrip().endswith(trace) or log.count("VIOLATION") != 1:
        raise ValueError("missing shortest display-paste violation")


def main():
    if len(sys.argv) != 2:
        raise ValueError("usage: check_selector_mutation.py ARTIFACT_DIRECTORY")
    root = Path(__file__).resolve().parents[2]
    artifacts = Path(sys.argv[1]).resolve()
    artifacts.mkdir(parents=True, exist_ok=True)
    original = (root / SOURCE).read_text()
    mutated = remove_guard(original)
    line = original.count("\n", 0, original.index(GUARD)) + 1
    with tempfile.TemporaryDirectory(prefix="keypool-selector-") as temporary:
        copy = Path(temporary) / "repo"
        shutil.copytree(root / "rust", copy / "rust", ignore=shutil.ignore_patterns("target"))
        runner = Path("tools/keypool_check/run.sh")
        (copy / runner).parent.mkdir(parents=True)
        shutil.copy2(root / runner, copy / runner)
        (copy / SOURCE).write_text(mutated)
        dump = copy / "output.txt"
        dump.write_bytes(b"previous dump")
        environment = dict(os.environ, CARGO_TARGET_DIR=str(copy / "target"), RUST_BACKTRACE="0")
        output = artifacts / "mutation.log"
        with output.open("w") as log:
            result = subprocess.run(
                ["sh", str(copy / runner), "1", "--dump", str(dump)],
                cwd=copy, env=environment, stdout=log, stderr=subprocess.STDOUT, check=False,
            )
        (artifacts / "mutation-exit.txt").write_text(f"{result.returncode}\n")
        require_detection(result.returncode, output.read_text(), line)
        if dump.read_bytes() != b"previous dump":
            raise ValueError("failed mutation replaced the previous dump")
    if (root / SOURCE).read_text() != original:
        raise ValueError("production checkout changed during mutation check")
    print("PASS: removing the selector guard caused a display-paste bounds violation")


if __name__ == "__main__":
    main()
