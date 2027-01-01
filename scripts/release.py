"""既存の版タグを検証し、Rust 版 mds-app と対応する実行時ライブラリを梱包する。"""
import argparse
from dataclasses import dataclass
import hashlib
import io
from pathlib import Path
import re
import stat
import struct
import subprocess
import tarfile
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]


@dataclass(frozen=True)
class Target:
    label: str
    exe: str
    library: str
    extension: str


TARGETS = {
    "windows-x64": Target("windows-x86_64", "mds-app.exe", "libvkd3d-shader-1.dll", ".zip"),
    "linux-amd64": Target("linux-amd64", "mds-app", "libvkd3d-shader.so.1", ".tar.gz"),
    "linux-arm64": Target("linux-arm64", "mds-app", "libvkd3d-shader.so.1", ".tar.gz"),
    "macos": Target("macos", "mds-app", "libvkd3d-shader.1.dylib", ".tar.gz"),
}


def version():
    value = (ROOT / "VERSION").read_text(encoding="utf-8").strip()
    if not re.fullmatch(r"[1-9][0-9]*\.[0-9]{2}", value):
        raise ValueError("VERSION must have the form 10.00")
    if int(value.split(".")[0]) > 65535:
        raise ValueError("VERSION major exceeds the Windows version-resource limit")
    return value


def revision(ref="HEAD"):
    return subprocess.check_output(
        ["git", "rev-parse", "--verify", f"{ref}^{{commit}}"], cwd=ROOT, text=True
    ).strip()


def check_tag(tag, verify_ref=False):
    expected = f"v{version()}"
    if tag != expected:
        raise ValueError(f"Tag {tag!r} does not match VERSION ({expected})")
    if verify_ref and revision(f"refs/tags/{tag}") != revision():
        raise ValueError(f"HEAD is not the commit of tag {tag}")


def stem(target, tag):
    if tag is not None:
        check_tag(tag)
        if target != "windows-x64":
            raise ValueError("Only Windows x64 is published for a tag")
        return f"MikuDanceStudio-{tag}-windows-x64"
    short = subprocess.check_output(["git", "rev-parse", "--short", "HEAD"], cwd=ROOT, text=True)
    return f"mds-app-{version()}-{short.strip()}-{TARGETS[target].label}"


def runtime_files(target):
    files = [TARGETS[target].library]
    if target != "windows-x64":
        return files
    notices = ROOT / "licenses/mingw-runtime"
    for row in (notices / "dlls.tsv").read_text(encoding="utf-8").splitlines():
        dll, _, _, notice = row.split("\t")
        if (not re.fullmatch(r"lib[\w.-]+\.dll", dll, re.ASCII) or dll in files
                or Path(notice).name != notice or not (notices / notice).is_file()):
            raise ValueError(f"Invalid or unlicensed MinGW runtime: {row}")
        files.append(dll)
    if "libgcc_s_seh-1.dll" not in files:
        raise ValueError("Missing MinGW runtime notice for libgcc_s_seh-1.dll")
    return files


def check_binary(target, name, data):
    """ラベルと CPU 種別を照合し、実行ファイルと DLL の取り違えも拒否する。"""
    executable = name == TARGETS[target].exe
    valid = False
    if target == "windows-x64" and data[:2] == b"MZ" and len(data) >= 64:
        pe = int.from_bytes(data[60:64], "little")
        if pe >= 64 and pe + 26 <= len(data):
            signature, machine, flags, magic = struct.unpack_from("<4sH16xHH", data, pe)
            valid = (signature == b"PE\0\0" and machine == 0x8664 and magic == 0x20B
                     and flags & 2 and bool(flags & 0x2000) != executable)
    elif target.startswith("linux-") and data[:6] == b"\x7fELF\x02\x01" and len(data) >= 64:
        kind, machine = struct.unpack_from("<HH", data, 16)
        expected = 62 if target == "linux-amd64" else 183
        entry, table = struct.unpack_from("<QQ", data, 24)
        size, count = struct.unpack_from("<HH", data, 54)
        if machine == expected and size == 56 and count and 64 <= table <= len(data) - size * count:
            # 動的リンクの PIE も共有ライブラリも ET_DYN。配布用の実行ファイルには
            # PT_INTERP とエントリーポイントの両方がある。
            interp = any(struct.unpack_from("<I", data, table + i * size)[0] == 3 for i in range(count))
            if executable:
                valid = kind in (2, 3) and entry != 0 and interp
            else:
                valid = kind == 3 and not interp
    elif target == "macos" and len(data) >= 32:
        magic, cpu, kind = struct.unpack_from("<II4xI", data)
        valid = magic == 0xFEEDFACF and cpu == 0x0100000C and kind == (2 if executable else 6)
    if not valid:
        raise ValueError(f"Wrong binary format or architecture for {target}: {name}")


def metadata(target):
    product = TARGETS[target]
    files = {
        name: (ROOT / name).read_bytes() for name in ("LICENSE", "LICENSE-MIT", "README.md", "VERSION")
    }
    for name in ("RELEASES.md", "PACKAGING.md", "AGENT_API.md"):
        files[name] = (ROOT / "docs" / name).read_bytes()
    tracked = subprocess.check_output(["git", "ls-files", "-z", "--", "licenses"], cwd=ROOT)
    for relative in tracked.decode("utf-8").split("\0"):
        if not relative:
            continue
        path = ROOT / relative
        if path.is_symlink():
            raise ValueError(f"Unexpected link in licenses: {path}")
        files[relative] = path.read_bytes()
    for name in ("LICENSE", "LICENSE-MIT", "FORK.md", "README.md", "crates.tsv",
                 "THIRD-PARTY.txt", "bullet-2.75/LICENSE.txt", "mds-crtmath/AOCL-LibM.txt",
                 "sfu-sim/LICENSE.txt",
                 "rust/COPYRIGHT-library.html", "vkd3d/LICENSE", "vkd3d/COPYING",
                 "vkd3d/SOURCE.md", "mingw-runtime/dlls.tsv"):
        if not files.get("licenses/" + name):
            raise ValueError(f"Missing license: {name}")
    for src, copy in (("LICENSE", "LICENSE"), ("LICENSE-MIT", "LICENSE-MIT"), ("docs/FORK.md", "FORK.md")):
        if files["licenses/" + copy] != (ROOT / src).read_bytes():
            raise ValueError(f"Stale license: {copy}")
    cmd = product.exe if target == "windows-x64" else "./" + product.exe
    windows = ("MoCap の Data\\DxOpenNI.dll は別途必要で、同梱していません。\n"
               if target == "windows-x64" else "")
    files["README.txt"] = (
        f"MikuDanceStudio-J {version()}  {product.label}\n{revision()}\n\n"
        f"{cmd} [scene.pmm]\n"
        f"{cmd} --frame-dump scene.pmm out 0 3\n"
        f"{cmd} --mds-trace scene.pmm trace.txt 2\n"
        f"{cmd} --mds-script edit.txt out\n"
        f"{cmd} --mds-mesh-dump scene.pmm out cube.x\n"
        f"{cmd} --agent help\n"
        f"{cmd} --agent mcp --read-root <作品のフォルダー> --write-root <出力のフォルダー>\n\n"
        f"フォルダー全体を展開してください。出力先フォルダーは事前に作成します。\n"
        f"MME には同梱の {product.library} が必要です。\n"
        f"Claude Code や Codex などの AI エージェントから使う手順は AGENT_API.md にあります。\n"
        f"{windows}動作環境は PACKAGING.md、使用許諾と保留部分は licenses/FORK.md を参照してください。\n"
    ).encode("utf-8")
    return files


def checksum(path):
    return f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {path.name}\n".encode("ascii")


def package(target, binary, runtime_dir, output, tag=None):
    product = TARGETS[target]
    name = stem(target, tag)
    if binary.name != product.exe:
        raise ValueError(f"Expected the Cargo executable {product.exe}")
    files = metadata(target)
    for path in [binary, *(runtime_dir / lib for lib in runtime_files(target))]:
        data = path.read_bytes()
        check_binary(target, path.name, data)
        files[path.name] = data
    output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=output) as tmp:
        archive = Path(tmp) / (name + product.extension)
        if product.extension == ".zip":
            with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as bundle:
                for relative, data in files.items():
                    bundle.writestr(f"{name}/{relative}", data)
        else:
            with tarfile.open(archive, "w:gz") as bundle:
                for relative, data in files.items():
                    info = tarfile.TarInfo(f"{name}/{relative}")
                    info.mode = 0o755 if relative == product.exe else 0o644
                    info.size = len(data)
                    bundle.addfile(info, io.BytesIO(data))
        digest = archive.with_name(archive.name + ".sha256")
        digest.write_bytes(checksum(archive))
        archive.replace(output / archive.name)
        digest.replace(output / digest.name)
    return output / archive.name


def members(path, target):
    if TARGETS[target].extension == ".zip":
        with zipfile.ZipFile(path) as bundle:
            for entry in bundle.infolist():
                if entry.is_dir() or stat.S_ISLNK(entry.external_attr >> 16):
                    raise ValueError(f"Unexpected ZIP entry: {entry.filename}")
                yield entry.filename, bundle.read(entry)
    else:
        with tarfile.open(path, "r:gz") as bundle:
            for entry in bundle:
                if not entry.isfile():
                    raise ValueError(f"Unexpected tar entry: {entry.name}")
                if entry.name.endswith("/mds-app") and not entry.mode & 0o100:
                    raise ValueError("mds-app is not executable")
                yield entry.name, bundle.extractfile(entry).read()


def unpack(path, target, directory, tag=None):
    """配布物のハッシュ、同梱物、文書の内容、CPU 種別を検査し、空の場所に展開する。"""
    product = TARGETS[target]
    name = stem(target, tag)
    if path.name != name + product.extension:
        raise ValueError(f"Unexpected archive name: {path.name}")
    if path.with_name(path.name + ".sha256").read_bytes() != checksum(path):
        raise ValueError(f"Checksum mismatch: {path}")
    docs = metadata(target)
    expected = {f"{name}/{item}": item for item in [*docs, product.exe, *runtime_files(target)]}
    directory.mkdir()
    for member, data in members(path, target):
        relative = expected.pop(member, None)
        if relative is None:
            raise ValueError(f"Unexpected or duplicate member: {member}")
        if relative in docs:
            if data != docs[relative]:
                raise ValueError(f"Document differs: {relative}")
        else:
            check_binary(target, relative, data)
        destination = directory / relative
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_bytes(data)
    if expected:
        raise ValueError(f"Missing members: {sorted(expected)}")
    exe = directory / product.exe
    exe.chmod(0o755)
    return exe


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tag")
    parser.add_argument("--verify-ref", action="store_true")
    parser.add_argument("--target", choices=TARGETS)
    parser.add_argument("--binary", type=Path)
    parser.add_argument("--runtime-dir", type=Path)
    parser.add_argument("--output", type=Path, default=ROOT / "out/release")
    args = parser.parse_args()
    try:
        if args.verify_ref and args.tag is None:
            parser.error("--verify-ref requires --tag")
        if args.tag is not None:
            check_tag(args.tag, args.verify_ref)
        inputs = (args.target, args.binary, args.runtime_dir)
        if any(inputs):
            if not all(inputs):
                parser.error("--target, --binary and --runtime-dir are required together")
            if subprocess.check_output(["git", "status", "--porcelain", "--", "licenses"], cwd=ROOT):
                parser.error("licenses/ differs from the checked-out commit")
            print(package(*inputs, args.output, args.tag))
        else:
            print(version())
    except (OSError, ValueError, subprocess.CalledProcessError) as exc:
        parser.error(str(exc))


if __name__ == "__main__":
    main()
