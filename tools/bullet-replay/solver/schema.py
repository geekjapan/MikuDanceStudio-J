"""数値の差を検出と数える前に、再生した記録が最後まで読めることを確認する。"""

from collections import Counter
import re

from common import require, sha

WORD = re.compile(r"[0-9a-f]{8}")
INTEGER = re.compile(r"-?(?:0|[1-9][0-9]*)")
BOOL_FIELDS = {6, 11, 16, 21, 28, 35, 40, 44, 48, 52, 56, 60}


def integer(value, low, high):
    require(INTEGER.fullmatch(value) and low <= int(value) <= high, f"整数の範囲外 {value}")


def words(values):
    require(all(WORD.fullmatch(x) for x in values), "浮動小数点のビット表現が不正")


def lines(raw):
    records = raw.decode("ascii").splitlines()
    require(raw == "".join(" ".join(row.split()) + "\n" for row in records).encode(), "行終端または列の区切りが不正")
    return records


def dispatcher(raw, commands):
    rows = iter(lines(raw))
    inputs = commands.decode("ascii").splitlines()
    live = set()

    def record(kind, *indices):
        line = next(rows, "").split()
        prefix = [kind, *(str(n) for n in indices)]
        require(line[:len(prefix)] == prefix, f"期待した行 {prefix}、実際 {line[:len(prefix)]}")
        return line

    for i, command in enumerate(inputs):
        operation, *args = command.split()
        head = record("O", i, operation)
        pairs, manifolds = map(int, head[3:])
        require(0 <= pairs <= 28 and 0 <= manifolds <= 4096, f"衝突数が不正 {head}")
        for pair in range(pairs):
            left, right, owner = map(int, record("P", i, pair)[3:])
            require(0 <= left < right < 8 and owner >= 0, "ペアの所有者が不正")
        for index in range(manifolds):
            line = record("M", i, index)
            require(len(line) == 9 and int(line[3]) > 0, "マニフォールドの形式が不正")
            for body in line[4:6]:
                integer(body, 0, 7)
            words(line[6:8])
            integer(line[8], 0, 4)
            for point in range(int(line[8])):
                contact = record("Q", i, index, point)
                require(len(contact) in (27, 33) and contact[26] in ("0", "1"), "接触点の形式が不正")
                words(contact[4:25])
                integer(contact[25], 0, 2**31 - 1)
                require(len(contact) == 27 + 6 * int(contact[26]), "摩擦方向の有無が不一致")
                words(contact[27:])
        if operation == "F":
            live.clear()
        if operation == "N":
            live.add(int(args[0]))
        for body in sorted(live):
            values = record("B", i, body)[3:]
            require(len(values) == 9, "物体の位置と速度が不足")
            words(values)
        if operation == "S":
            for index in range(manifolds):
                alias = record("L", i, index)
                require(len(alias) == 4 and alias[3] in ("0", "1"), "接触点の共有判定が不正")
    require(record("Z", len(inputs)) == ["Z", str(len(inputs))], "最終行が不正")
    require(next(rows, None) is None, "衝突記録に余分な行")


def native_dispatch(log):
    live = 0
    allocations = 0
    shared = []
    for line in log.splitlines():
        event, *args = line.split()
        if event == "ALLOC":
            require(args == [str(live)], f"旧版の割り当て順が不正 {line}")
            live += 1
            allocations += 1
        elif event == "RELEASE":
            require(len(args) == 1, f"旧版の解放記録が不正 {line}")
            integer(args[0], 0, live - 1)
            live -= 1
        elif event == "SIMPLEX":
            require(args == ["1"], "旧版の単体法の共有判定が不正")
            shared.append(line)
        else:
            require(event == "ALGORITHM" and len(args) == 2, f"旧版の生成記録が不正 {line}")
            for value in args:
                integer(value, 0, 7)
    require(allocations and not live, "旧版のマニフォールド割り当てと解放が不一致")
    return allocations, shared


def simplex(raw):
    records = lines(raw)
    require(all(line in ("SIMPLEX 0", "SIMPLEX 1") for line in records), "単体法の共有記録が不正")
    return records


def preserved(name, raw):
    lines = raw.splitlines(keepends=True)
    if name == "objects":
        rows = [row for row in lines if row.split()[1] in (b"P", b"M")
                and not row.startswith((b"O ", b"W P 15 "))]
        digest = "fe17cd8e56a130a8b8e590f5a25b7e97914753c5e75055415e994ef3243d9a5c"
        require(len(rows) == 206, "従来のワールド登録記録が不足")
    else:
        rows = lines[:1368]
        digest = "b335376402a05fbeb89b24071fd3e189c4270b5fdcbe978d2e5df3ab5a1479d4"
        require(len(rows) == 1368, "従来の運動記録が不足")
    require(sha(b"".join(rows)) == digest, "拡張前のワールドの基準と不一致")


def world(name, raw, reference):
    motion = name == "motion"
    fields = 4 if motion else 3
    old = [row.split() for row in reference.decode("ascii").splitlines()]
    counts = Counter((row[0], *row[1:fields]) for row in old)
    records = lines(raw)
    require(len(records) == len(old) > 0, f"{name} の行数が不一致")
    for number, (line, expected) in enumerate(zip(records, old), 1):
        values = line.split()
        kind = expected[0]
        width = fields + int(kind in ("B", "A", "J", "T"))
        require(values[:width] == expected[:width], f"{name} {number} 行で記録順が不一致")
        if kind == "W":
            n = fields + 4
            require(len(values) > n and values[n - 1] == "N", "登録リストの先頭が不正")
            words(values[fields:n - 1])
            ids = values[n + 1:]
            count = counts[("B", *values[1:fields])]
            integer(values[n], 0, count)
            require(int(values[n]) == len(ids) == len(set(ids)), "登録数または重複が不正")
            for value in ids:
                integer(value, 0, count - 1)
            continue
        require(len(values) == len(expected), f"{name} {number} 行の列数が不一致")
        if kind == "B":
            end = -6 if motion else -5
            words(values[width:end])
            integer(values[end], -1, 127)
            integer(values[end + 1], 0 if values[1] in ("AP", "AM") else 1, 5)
            for value in values[end + 2:end + 4]:
                integer(value, -32768, 32767)
            integer(values[end + 4], 0, counts[("J", *values[1:fields])])
            if motion:
                words(values[-1:])
        elif kind == "A":
            integer(values[5], 0, 3)
            words(values[6:])
        elif kind == "J":
            for i in BOOL_FIELDS:
                require(values[i] in ("0", "1"), "拘束の真偽値が不正")
            words(values[i] for i in range(4, 64) if i not in BOOL_FIELDS)
            if len(values) == 65:
                integer(values[64], -(2**31), 2**31 - 1)
        elif kind in ("T", "O"):
            words(values[width:])
        else:
            require(kind in ("C", "K", "R", "F", "V") and values == expected, "登録結果の形式が不正")
