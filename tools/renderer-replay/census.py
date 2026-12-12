"""実測した演算位置から、この試験でビルドした PE 内の直接分岐を追う。"""

from bisect import bisect_right
from collections import Counter, defaultdict
from pathlib import Path
import re
import shutil
import struct
import sys

from common import command, require, sample, sha


def acquire(path, env):
    if sys.platform == "win32":
        tool = shutil.which("llvm-objdump") or Path(env["PROGRAMFILES"]) / "LLVM/bin/llvm-objdump.exe"
        flags = ["--x86-asm-syntax=intel"]
    else:
        tool = "x86_64-w64-mingw32-objdump"
        flags = ["--insn-width=16", "-M", "intel"]
    for name in ("native", "profile"):
        command(path, name + "-code", [tool, "-d", *flags, path / (name + ".exe")], env)


class Image:
    def __init__(self, raw):
        self.raw = raw
        pe, = struct.unpack_from("<I", raw, 60)
        require(raw[:2] == b"MZ" and raw[pe:pe + 6] == b"PE\0\0d\x86", "x64 PE が必要")
        count, = struct.unpack_from("<H", raw, pe + 6)
        size, = struct.unpack_from("<H", raw, pe + 20)
        opt = pe + 24
        require(0 < count <= 96 and size >= 144 and raw[opt:opt + 2] == b"\x0b\x02", "PE ヘッダーが不正")
        self.base, = struct.unpack_from("<Q", raw, opt + 24)
        self.size, = struct.unpack_from("<I", raw, opt + 56)
        self.sections = []
        for i in range(count):
            start = opt + size + 40 * i
            rva, length, offset = struct.unpack_from("<III", raw, start + 12)
            flags, = struct.unpack_from("<I", raw, start + 36)
            require(offset + length <= len(raw), "PE セクションの範囲が不正")
            self.sections.append((rva, length, offset, flags))
        address, size = struct.unpack_from("<II", raw, opt + 112 + 3 * 8)
        require(0 < size <= 8 * 1024**2 and size % 12 == 0, "PE 例外テーブルが不正")
        self.ranges = [(a, b) for a, b, _ in struct.iter_unpack("<III", self.read(address, size, False)) if a]
        require(all(0 < a < b <= self.size for a, b in self.ranges) and
                self.ranges == sorted(self.ranges), "PE 関数範囲が不正")

    def read(self, rva, size, code=True):
        for begin, length, offset, flags in self.sections:
            if begin <= rva and rva + size <= begin + length:
                require(not code or flags & 0x20000000, "演算位置が実行セクション外")
                at = offset + (rva - begin)
                return self.raw[at:at + size]
        raise ValueError("PE セクション範囲外")

    def function(self, rva):
        i = bisect_right(self.ranges, (rva, self.size + 1)) - 1
        if i >= 0 and rva < self.ranges[i][1]:
            return self.ranges[i]
        return None


def roots(directory, image, name):
    log = (directory / (name + ".stdout")).read_text(encoding="utf-8").splitlines()
    if name == "native":
        dll = sample.load_json(log[0][3:])
        return [dll["site"] - dll["base"]], None
    rows = [sample.load_json(s[3:]) for s in log if s.startswith("FP ")]
    imports = [r for r in rows if r["stage"] == "runtime-imports"]
    base = next(r["base"] for r in rows if r["stage"] == "witness")
    require(len(imports) == (2 if directory.name == "observed" else 0) and
            all(r["image_size"] == image.size and r["image_base"] == base for r in imports),
            "実行中の PE 情報が違う")
    for slot in (imports[0]["slots"] if imports else []):
        require(slot["function"] in ("memcpy", "memset") and slot["owner"] <= slot["target"] <
                slot["owner"] + slot["size"], "実行時の DLL 参照が不正")
        image.read(slot["slot"], 8, False)
    sites = set()
    hardware = set()
    for row in rows:
        if row["stage"] in ("witness", "operation"):
            require(row["base"] == base, "実行中のベースアドレスが異なる")
            sites.update(p - base for p in row["sites"] + row.get("handoff_sites", []) if p)
            if row.get("kind") == "HardwareSeedWithFrozenRefinement":
                hardware.add((row["sites"][0] - base, row["sites"][2] - base))
    require(len(hardware) == 1, "逆数命令の実測区間が不明")
    return sorted(sites), hardware.pop()


# GNU と LLVM の Intel 構文。各命令のバイト列を保存した実行ファイルと照合する。
LINE = re.compile(rb"^\s*([0-9a-f]+):\s+((?:[0-9a-f]{2}\s+)+)(\S+)\s*(\S*)", re.I)


def verify(directory, name):
    file = directory / (name + ".exe")
    image = Image(file.read_bytes())
    sites, hardware = roots(directory, image, name)
    cursor = hardware[0] if hardware else None
    pending = set(sites)
    edges = defaultdict(list)
    fp = []
    with (directory / (name + "-code.stdout")).open("rb") as stream:
        for line in stream:
            instruction = LINE.match(line)
            if not instruction:
                continue
            raw, mnemonic, arg = instruction.group(2, 3, 4)
            rva = int(instruction[1], 16) - image.base
            inside = hardware and hardware[0] <= rva < hardware[1]
            branch = mnemonic.startswith((b"call", b"j"))
            if not (rva in pending or inside or branch):
                continue
            code = bytes.fromhex(raw.decode("ascii"))
            require(code == image.read(rva, len(code)), "命令列と実行ファイルが異なる")
            pending.discard(rva)
            if inside:
                require(rva == cursor, "逆数の計測区間に命令の欠落または重複がある")
                cursor += len(code)
                fp.append(mnemonic.decode("ascii"))
            if branch:
                target = int(arg, 16) - image.base if re.fullmatch(rb"(?:0x)?[0-9a-f]{6,}", arg) else None
                edges[image.function(rva)].append((rva, target))
    require(not pending, "演算位置と命令境界が一致しない")
    if hardware:
        require(cursor == hardware[1], "逆数の計測区間が最後の命令境界で終わらない")
        counts = Counter(fp)
        require([counts[k] for k in ("rcpss", "mulss", "addss", "subss")] == [1, 17, 13, 1],
                "逆数の計測区間の演算が変化した")
    seen = set()
    indirect = set()
    missing = set()
    todo = list(sites)
    total = 0
    while todo:
        rva = todo.pop()
        span = image.function(rva)
        if not span:
            missing.add(rva)
            continue
        if span in seen:
            continue
        seen.add(span)
        total += span[1] - span[0]
        require(len(seen) <= 4096 and total <= 16 * 1024**2 and span[1] - span[0] <= 128 * 1024,
                "直接分岐の集計上限を超えた")
        for origin, dest in edges[span]:
            if dest is None:
                indirect.add(origin)
            elif not span[0] <= dest < span[1]:
                todo.append(dest)
    require(seen, "関数範囲を解決できない")
    return {"executable_sha256": sha(file), "sites": sites, "hardware": fp, "bytes": total,
            "ranges": [list(pair) for pair in sorted(seen)], "indirect": sorted(indirect),
            "no_unwind_entry": sorted(missing), "compiled_semantics": "UnprovedAwaitingIndependentReview",
            "status": "CENSUS_INCOMPLETE_UNRESOLVED" if missing or indirect else "CENSUS_COMPLETE_DIAGNOSTIC_ONLY"}
