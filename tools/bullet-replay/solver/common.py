"""Bullet 再生試験の入力と実行記録。"""

import hashlib
import json
import lzma
from pathlib import Path
import re

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CORE = ROOT / "rust/crates/mds-bullet/src/core"
CRT = ROOT / "rust/crates/mds-crtmath/src"
DATA = HERE / "data"
LOCAL = "x86_64-unknown-linux-gnu"
INDEX_SHA256 = "5e895a6b7f707e299d1d701fab42c787d2482036055dc091c91eae071814bafa"
TARGETS = {
    LOCAL: ("linuxx64", 696),
    "aarch64-unknown-linux-gnu": ("linuxarm", 1948),
    "aarch64-apple-darwin": ("macarm", 1948),
    "x86_64-pc-windows-msvc": ("windows", 954),
}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def file_sha(path):
    require(not path.is_symlink() and path.is_file(), f"通常ファイルが必要 {path}")
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def save(path, value):
    temp = path.with_suffix(".tmp")
    temp.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n", encoding="utf-8", newline="\n")
    temp.replace(path)


def snapshot(root, paths):
    """ファイルの追加や削除も検出する。リンクはたどらない。"""
    members = {}

    def visit(path):
        name = path.relative_to(root).as_posix()
        require(not path.is_symlink() and not path.is_junction(), f"リンクを含む検査対象 {name}")
        if path.is_dir():
            require(path.suffix not in {".rs", ".py", ".tsv", ".json", ".xz"}, f"入力がディレクトリ {name}")
            for entry in sorted(path.iterdir()):
                visit(entry)
        else:
            members[name] = file_sha(path)

    for path in paths:
        for parent in path.relative_to(root).parents:
            p = root / parent
            require(not p.is_symlink() and not p.is_junction(), f"リンクを含む入力 {p}")
        visit(path)
    return members


def sources():
    return snapshot(ROOT, [CORE, CORE.parents[1] / "tests", CRT, HERE])


def mixed_sources():
    paths = [HERE / "rust/mixed.rs", HERE / "rust/support.rs"]
    snapshot(ROOT, paths)
    for driver in paths.copy():
        includes = re.findall(r'#\[path = "([^"]+)"\]', driver.read_text(encoding="utf-8"))
        paths.extend((driver.parent / path).resolve() for path in includes)
    return snapshot(ROOT, [*paths, CRT])


def read_archive():
    content = (DATA / "index.json").read_bytes().replace(b"\r\n", b"\n")
    require(sha(content) == INDEX_SHA256, "固定基準の索引の SHA-256 が不一致")
    index = json.loads(content)
    require(set(index["files"]) == {"cases.json.xz", "mixed.trace.xz"}, "データの一覧が不一致")
    recipes = (HERE / "recipes.json").read_bytes().replace(b"\r\n", b"\n")
    require(sha(recipes) == index["mutations_sha256"], "変異の定義が不一致")
    for name, digest in index["files"].items():
        require(file_sha(DATA / name) == digest, f"基準の SHA-256 が不一致 {name}")
    with lzma.open(DATA / "cases.json.xz") as raw:
        data = json.load(raw)
    # 旧版の実行記録は不変。移植後に変更した Rust ファイルだけを索引で再固定する。
    for target, profile in data["mixed"]["profiles"].items():
        ending = "crlf" if target.endswith("-windows-msvc") else "lf"
        for path, hashes in index["mixed_source_updates"].items():
            require(path in profile["rust_sources"] and set(hashes) == {"lf", "crlf"},
                    f"混合ソルバーのソース更新が不正 {path}")
            profile["rust_sources"][path] = hashes[ending]
    return index, data
