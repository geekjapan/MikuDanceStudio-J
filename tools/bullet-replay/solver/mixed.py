"""混合ソルバーのトレースを、展開した一時ファイルを作らず照合する。"""

from collections import Counter, defaultdict
from contextlib import nullcontext
import hashlib
import io
import lzma
import re

from common import DATA, LOCAL, TARGETS, mixed_sources, require, sha

DIRECTED = {260: (96, 97), 4: (98, 99)}
SUBSET = {1, 3, 4, 9, 15, 49, 51, 52, 57, 63, 96, 97, 98, 99}
WORDS = re.compile(rb"(?:[0-9a-f]{8}\t)*[0-9a-f]{8}\n")


def select_profile(mixed, compiler):
    match = re.search(rb"^host: (\S+)$", compiler, re.MULTILINE)
    require(match, "rustc -vV からターゲットを取得できません")
    host = match[1].decode("ascii")
    require(host in TARGETS, f"基準のない実行環境 {host}")
    profile = mixed["profiles"][host]
    require(sha(compiler) == profile["compiler"]["rust-target.txt"], "Rust のコンパイラーが基準と異なります")
    require(mixed_sources() == profile["rust_sources"], "混合ソルバーの計算元または改行が基準と異なります")
    inputs = mixed["input"].encode("ascii")
    if host.endswith("-windows-msvc"):
        inputs = inputs.replace(b"\n", b"\r\n")
    require(sha(inputs) == profile["captures"]["inputs.tsv"], "混合ソルバーの入力が不一致")
    return host, profile, inputs


def pair_table(pairs, count):
    require(len(pairs) == count, f"承認済みの NaN 差は {count} 語です")
    by_line = defaultdict(list)
    previous = (0, 0)
    for pair in pairs:
        position = pair["line"], pair["word"]
        word = pair["word"]
        require(pair["line"] >= 1 and position > previous and 13 <= word <= 18, f"NaN の位置または順序が不正 {position}")
        require(len(pair["event"]) == 5 and pair["event"][:2] == [71, 1], f"NaN の対象が不正 {pair}")
        vector = "delta_linear" if word < 16 else "delta_angular"
        require(pair["field"] == f"pool[0].{vector}[{(word - 13) % 3}]", f"フィールドが不正 {pair}")
        require({pair["native"], pair["rust"]} == {"7fc00000", "ffc00000"}, f"NaN の値が不正 {pair}")
        by_line[pair["line"]].append(pair)
        previous = position
    return by_line


def native_line(raw, pairs):
    require(raw.endswith(b"\n"), "NaN の観測行に終端がありません")
    fields = raw.removesuffix(b"\n").split(b"\t")
    event = list(map(int, fields[:5]))
    for pair in pairs:
        word = pair["word"]
        require(event == pair["event"] and word < len(fields) and fields[word] == pair["rust"].encode(),
                f"NaN の観測が不一致 {pair}")
        fields[word] = pair["native"].encode()
    return b"\t".join(fields) + b"\n"


def compare_trace(stream, host, profile, coverage, selected=None):
    expected = profile["captures"]
    pairs = pair_table(profile["pairs"], TARGETS[host][1])
    actual = hashlib.sha256()
    native = hashlib.sha256()
    kinds = Counter()
    # 再採取した Linux x64 では旧版の全行も照合する。別ホストは当時の両 SHA-256 を要求する。
    source = lzma.open(DATA / "mixed.trace.xz") if host == LOCAL else nullcontext()
    with source as original:
        for number, line in enumerate(stream, 1):
            actual.update(line)
            row = native_line(line, pairs.pop(number)) if number in pairs else line
            if original is not None:
                baseline = original.readline()
                if row != baseline:
                    word = next((n for n, (a, b) in enumerate(zip(row.split(), baseline.split())) if a != b), None)
                    raise ValueError(f"混合トレース {number} 行の語 {word} が不一致")
            native.update(row)
            case, _, kind, _ = row.split(b"\t", 3)
            kinds[int(kind)] += 1
            if selected is not None and int(case) in SUBSET:
                selected.write(row)
        require(original is None or not original.read(1), "混合トレースが途中で終了")
    require(not pairs, "承認済みの観測位置が不足")
    require(actual.hexdigest() == expected["rust.trace"], "Rust トレースの SHA-256 が不一致")
    require(native.hexdigest() == expected["native.trace"], "旧版トレースの SHA-256 が不一致")
    counts = {int(name[6:]): value for name, value in coverage.items() if name.startswith("event_")}
    require(kinds == counts and sum(kinds.values()) == coverage["events"], "イベント別件数が不一致")
    return {"rust": actual.hexdigest(), "native": native.hexdigest(), "events": sum(kinds.values()),
            "different_words": len(profile["pairs"]), "raw_bit_equality": False}


def final_rows(actual, expected, exact=False):
    require(actual.endswith(b"\n") and b"\r" not in actual, "解の行終端が不正")
    rows = actual.splitlines()
    reference = expected.splitlines()
    require(len(rows) == len(reference) > 0, "混合ソルバーの解の数が不一致")
    for row, original in zip(rows, reference):
        parts = row.split(b"\t")
        old = original.split(b"\t")
        require(parts[:2] == old[:2] and len(parts) == len(old), "解の番号または長さが不正")
        require(WORDS.fullmatch(b"\t".join(parts[2:]) + b"\n"), "解に不正な浮動小数点表現")
    if exact:
        require(actual == expected, "最終状態のビット列が不一致")


def validate_event(line):
    header = line.split(b"\t", 5)
    require(len(header) == 6 and WORDS.fullmatch(header[5]), "不正な混合トレース")
    require(all(re.fullmatch(rb"(?:-1|0|[1-9][0-9]*)", word) for word in header[:5]), "不正なイベント番号")
    case, step, kind, iteration, index = map(int, header[:5])
    require(0 <= kind <= 12 and -1 <= iteration < 10 and index >= -1, "イベントの種類または添字が不正")
    require((iteration == -1) == (kind in (0, 10, 11, 12)) and (index == -1) == (kind in (0, 10)),
            "イベントに対応しない反復番号または添字")
    fields = header[5].split(b"\t")
    cursor = 0

    def skip(width):
        nonlocal cursor
        require(cursor < len(fields), "混合トレースの個数指定が不足")
        count = int(fields[cursor], 16)
        cursor += 1 + count * width
        require(cursor <= len(fields) and count <= len(fields), "混合トレースの長さが不正")
        return count

    for size in (19, 29, 29, 29, 71):
        skip(size)
    for _ in range(skip(0)):
        skip(29)
    require(cursor == len(fields), "混合トレースに余分な語")
    return case, step, kind, iteration, index


def mutant_trace(stream, baseline, cases):
    expected = io.BytesIO(baseline)
    solves = iter((case, step) for case in sorted(cases) for step in (0, 1))
    current = None
    difference = None
    for event, row in enumerate(stream, 1):
        key = validate_event(row)
        if key[2] == 0:
            require(current is None, "直前の解が未完了")
            current = next(solves, None)
        require(key[:2] == current, f"混合トレースの順序が不正 {key}")
        if key[2] == 10:
            current = None
        reference = expected.readline()
        if reference != row and difference is None:
            left, right = reference.split(), row.split()
            word = next((n for n, (x, y) in enumerate(zip(left, right)) if x != y), min(len(left), len(right)))
            difference = {"line": event, "event": tuple(map(int, left[:5])), "actual": key, "word": word,
                          "left": left[word].decode() if word < len(left) else None,
                          "right": right[word].decode() if word < len(right) else None}
    require(difference is not None or not expected.read(1), "混合トレース末尾が不足")
    require(current is None and next(solves, None) is None, "混合トレースに未完了の解")
    return difference


def subset(data, ids):
    return b"".join(row for row in io.BytesIO(data) if int(row.split(b"\t", 1)[0]) in ids)
