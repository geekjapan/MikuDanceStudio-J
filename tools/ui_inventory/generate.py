#!/usr/bin/env python3
"""固定した UI 一覧と現存するリソースを検証して Rust の検査を実行する。"""
import hashlib
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
TSV = HERE / "inventory.tsv"
README = HERE / "README.md"
REFERENCE = HERE / "reference.tsv"
RESOURCES = {
    "res/templates/menu/menus.rc": "d9165c97b144896c07591a4a67f0f1210e67b617cf0f5befc6e3f60b9e371a24",
    "res/templates/dialog/dialogs.rc": "dd827310f8174219b421c72dda5297204bec931dc1a88197a908ebd9e666ceab",
}


def verified(path, digest):
    data = path.read_bytes()
    if hashlib.sha256(data).hexdigest() != digest:
        raise ValueError(f"{path} の SHA-256 が基準と異なります")
    return data


def main(argv):
    mode = argv[1] if len(argv) > 1 else ""
    if len(argv) > 2 or mode not in ("", "--check", "--progress"):
        print("使い方: generate.py [--check|--progress]", file=sys.stderr)
        return 2
    try:
        data = b""
        if mode != "--progress":
            data = verified(REFERENCE, "2f3593b5ac269e0246314d430bb6f9759c58ebcd66bc995e7b0db316fe82f4b7")
            for path, digest in RESOURCES.items():
                verified(ROOT / path, digest)
        with tempfile.TemporaryDirectory() as tmp:
            exe = Path(tmp) / "inventory.exe"
            subprocess.run(["rustc", "+1.95.0", "--edition=2021", HERE / "inventory.rs", "-o", exe],
                           check=True)
            return subprocess.run([exe, mode, TSV, README], input=data).returncode
    except (OSError, ValueError, subprocess.CalledProcessError) as e:
        print(f"generate.py: {e}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
