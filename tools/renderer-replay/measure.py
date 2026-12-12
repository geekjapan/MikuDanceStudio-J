"""座標と幾何、入力から書き戻しまでの記録を比較する。"""

import struct

from common import CASES, FIXTURES, IDENTITY, MATRICES, ORACLE, POINTS, built, inputs, receipt, require, sample

bits = sample.fbits


def f32(word):
    return struct.unpack("<f", struct.pack("<I", word))[0]


def refine(w, seed):
    e = f32(seed)
    return bits(f32(bits(e + e)) - f32(bits(w * f32(bits(e * e)))))


# 既存の Windows 参照機の逆数表。今回の二つの分母だけを扱う。
SEEDS = {1.: 0x3F7FF000, 3.: 0x3EAAA000}


def check_mxcsr(samples):
    require(len(samples) == 2 and all(type(v) is int and 0 <= v < 65536 for v in samples) and
            samples[0] & 0xffc0 == samples[1] & 0xffc0, "MXCSR の設定が変化した")


def direct_reference():
    lines = iter((ORACLE / "direct.txt").read_text(encoding="ascii").splitlines())
    results = []
    for mi in range(3):
        for pi in range(5):
            pair = []
            for op, width in (("TransformCoord", 3), ("Transform", 4)):
                words = next(lines, "").split()
                require(words[:3] == [op, str(mi), str(pi)] and len(words) == 3 + width, "旧版の変換記録が不完全")
                pair.append(list(map(int, words[3:])))
            results.append(pair)
    require(next(lines, None) is None, "余分な変換記録")
    return results


def check_dump(directory, name):
    file = name + ".x.txt"
    original = (ORACLE if name.startswith("floor-") else FIXTURES / "accessory/dump") / file
    before = original.read_text(encoding="ascii").splitlines()
    after = (directory / file).read_text(encoding="ascii").splitlines()
    require(len(before) == len(after), f"メッシュの行数が違う {name}")
    stage = "raw"
    changes = []
    for old, new in zip(before, after):
        if old.startswith("record "):
            stage = "record"
        if not (name.startswith("floor-") and old.startswith("v ")):
            require(old == new, f"{name} {old} / {new}")
            continue
        left, right = old.split(), new.split()
        require(left[:2] == right[:2] and len(left) == len(right), f"頂点番号・宣言が違う {name}")
        vertex = int(left[1])
        for i, (a, b) in enumerate(zip(left[2:], right[2:])):
            actual = bits(float(b))
            expected = native = bits(float(a))
            if i < 3 or stage == "raw":
                expected = bits(f32(native) * f32(refine(1., SEEDS[1.])))
            elif name == "floor-affine" and i == 4 and vertex in (0, 2):
                # 2 枚の三角形が共有する頂点で、法線の再計算後に観測した値。
                expected = 0x3F800001
            require(actual == expected, f"{name} {stage} 頂点 {vertex} 成分 {i} の値が変化した")
            if actual != native:
                changes.append([stage, vertex, i, native, actual])
    return changes


def operation(row, kind, owner, observed):
    first = owner[0] == 1
    matrix = MATRICES[2 * owner[1]] if first else IDENTITY
    point = POINTS[-1] if first else POINTS[0]
    require(row["owner"] == owner and len(row["sites"]) == 5, "演算の入力元が違う")
    check_mxcsr(row["samples"])
    hardware = kind == 1
    expected = "HardwareSeedWithFrozenRefinement" if hardware else "RustTable" if observed else "RustEndpoint"
    require(row["kind"] == expected, "演算種別が違う")
    if first or observed:
        require(row["input"] == list(map(bits, point + matrix)), "実際に計算した入力が違う")
    w = matrix[-1]
    seed = row["values"][1] if hardware else SEEDS[w]
    require(abs(f32(seed) * w - 1.) <= 1.5 / 4096, "逆数近似値が範囲外")
    inv = refine(w, seed)
    require(row["values"] == ([bits(w), seed, inv] if hardware or observed else [0] * 3),
            "分母・初期値・精密化の照合に失敗")
    require(row["output"] == [bits(x * f32(inv)) for x in point], "演算の返却値が違う")
    require(row["destination"] == ([0] * 3 if first else row["output"]), "結合処理の書き込み先が違う")
    return row["output"]


def validate_witness(row, data, kind, pointer):
    roles = ("RawCorpusThroughTableReturn", "RawCorpusThroughHardwareReturn", "RawFixtureThroughSelectedMeshReturn")
    facts = [2664, 8, 8, 8, 176, 8, 0, 176, 1200, 1208, 1216, 1224, 1232, 1256, 1280,
             1296, 1304, 1312, 2592, 2600, 2648]
    require(row["schema"] == 2 and row["role"] == roles[kind] and
            row["layout"] == {"target": "x86_64-repr-c-v1", "facts": facts}, "入力の受け渡し構造が違う")
    require(len(row["sites"]) == 3 and len(row["handoff_sites"]) == 2, "受け渡し計測点の不足")
    actual, size, sink = row["received"]
    require(0 < size <= 1024 and row["handoff"] == row["received"] and [actual, size] ==
            [pointer, len(data)] and bytes(row["bytes"]) == data, "引き渡した入力が違う")
    require(0 < actual < 2**64 - size and 0 < sink < 2**64 - facts[0] and sink % facts[1] == 0 and
            (actual + size <= sink or sink + facts[0] <= actual), "入力と書き込み先が重複または範囲外")


def trace(directory, observed):
    text = (directory / "profile.stdout").read_text(encoding="utf-8")
    require("test result: ok. 3 passed; 0 failed; 0 ignored;" in text and "SKIP" not in text, "試験の未実行")
    rows = iter(sample.load_json(line[3:]) for line in text.splitlines() if line.startswith("FP "))
    current = next(rows)

    def take(stage):
        nonlocal current
        require(current is not None and current["stage"] == stage, f"計測点の欠落または順序違い {stage}")
        row, current = current, next(rows, None)
        return row

    require(take("begin")["language"] == "rust", "Rust の記録が見つからない")
    result = {"meshes": {}, "direct": [], "operations": []}
    original = sample.load_json((ORACLE / "native.json").read_bytes())
    for i, name in enumerate(CASES):
        start = take("case")
        require(start["id"] == name, "メッシュの順序が違う")
        if observed:
            meshes = 0
            while current and current["stage"] == "parsed":
                if take("parsed")["kind"] == "Mesh":
                    meshes += 1
            require(meshes == (4 if name == "frames" else 1), f"パースしたメッシュ数が違う {name}")
            take("parsed-end")
            for ordinal in range(meshes):
                source = take("premerge")
                require(source["ordinal"] == ordinal and source["positions"], "結合前の頂点が不明")
                if i < 3:
                    matrix = MATRICES[1] if i == 2 else IDENTITY
                    require(source["matrix"] == list(map(bits, matrix)) and
                            source["positions"] == [list(map(bits, p)) for p in POINTS[:4]], "床の変換前の値が違う")
            take("premerge-end")
            merged = take("merged-raw")
        final = take("final-adjusted")
        require(final["id"] == name, "変換済みメッシュの番号が違う")
        check_mxcsr([start["mxcsr"], final["mxcsr"]])
        expected = original[name]
        ratio = f32(refine(1., SEEDS[1.]))
        positions = [[bits(f32(x) * ratio) for x in p] for p in expected["positions"]]
        require({key: final[key] for key in expected} == {**expected, "positions": positions},
                f"旧版のメッシュと位置・面・属性・材質数が異なる {name}")
        if observed:
            for field in ("positions", "indices", "attributes", "table", "material_count"):
                require(merged[field] == final[field], f"結合後と FVF 変換後で {field} が違う")
        result["meshes"][name] = {k: v for k, v in final.items() if k != "mxcsr"}
    for i, (reference, vector) in enumerate(direct_reference()):
        row = take("direct")
        require(row["operation"] == "TransformCoord" and (row["matrix"], row["point"]) == divmod(i, 5),
                "直接変換の呼び出しが違う")
        check_mxcsr([row["sample_a"], row["sample_b"]])
        w = f32(vector[3])
        reciprocal = f32(refine(w, SEEDS[w]))
        require(row["words"] == [bits(f32(v) * reciprocal) for v in vector[:3]], "直接変換の再計算が一致しない")
        result["direct"].append([reference, row["words"]])

    imports = take("runtime-imports") if current["stage"] == "runtime-imports" else None
    corpus = inputs()
    runtime = take("runtime-read")
    require(runtime["words"] == list(struct.unpack("<38I", corpus["operations.bin"])), "実行時入力が違う")
    for kind, ordinal in [(0, 0), (1, 0), (0, 1), (1, 1), (2, 0)]:
        if kind == 2:
            runtime = take("merge-read")
            require(bytes(runtime["bytes"]) == corpus["floor-identity.x"], "結合処理の元ファイルが違う")
            if observed:
                chain = take("merge-lineage")
                require(len(chain["rows"]) == 4, "結合に使った頂点数が違う")
                for j, row in enumerate(chain["rows"]):
                    require(row[1] == j and row[6] == j + 1 and row[8] == 32 and
                            (not j or row[:3] == chain["rows"][j - 1][5:8]), "結合先の配列が不連続")
                    require(len(row) == 10 and row[2] >= row[1] and row[7] >= row[6] and
                            min(row[3], row[4], row[5], row[9]) > 0, "結合先の範囲が不正")
                returned = chain["returned"]
                require(returned[:3] == chain["rows"][-1][5:8] and returned[3] == returned[0] + returned[5]
                        and 0 <= returned[5] <= 20 and returned[4] > 0, "返された配列が違う")
        data = corpus["floor-identity.x" if kind == 2 else "operations.bin"]
        owner = [2 if kind == 2 else 1, ordinal, 0, 0]
        witness = take("witness")
        require(witness["owner"] == owner and witness["ordinal"] == ordinal == witness["handoff_ordinal"]
                == witness["received_ordinal"] and witness["handoff_kind"] == kind, "演算の引き渡し元が違う")
        validate_witness(witness, data, kind, runtime["pointer"])
        op = take("operation")
        require(op["base"] == witness["base"] and all(p > op["base"] for p in witness["sites"]
                + witness["handoff_sites"] + [op["sites"][0], op["sites"][2]]), "計測位置が不明")
        result["operations"].append(operation(op, kind, owner, observed))
    if imports is not None:
        last = take("runtime-imports")
        require(imports["phase"] == "pre" and last["phase"] == "post" and imports["slots"] == last["slots"]
                and imports["process_id"] == last["process_id"], "計測前後で DLL の参照先が違う")
    require(take("end")["status"] == 0 and current is None, "不完全な記録")
    return result


def verify(out, opt=2, windows=False):
    for mode in ("control", "observed"):
        directory = out / mode
        binary = built(directory, "mds_accessory", opt, "profile.exe" if windows else None)
        args = receipt(directory, "profile")
        require(args[-3:] == ["mesh::replay::", "--nocapture", "--test-threads=1"], "計測対象の指定が違う")
        if windows:
            require(args[-4].replace("\\", "/").endswith("/" + mode + "/profile.exe"), "PE 実行ファイルが違う")
        else:
            require(len(args) == 4 and args[0] == binary, "試験用の実行ファイルが違う")
    for name, data in inputs().items():
        require((out / "input" / name).read_bytes() == data, f"入力が変化した {name}")
    before = trace(out / "control", False)
    after = trace(out / "observed", True)
    require(before == after, "計測によって結果が変化した")
    changes = {}
    for name in CASES:
        file = name + ".x.txt"
        require((out / "control" / file).read_bytes() == (out / "observed" / file).read_bytes(), f"ダンプが違う {name}")
        changes[name] = check_dump(out / "observed", name)
    return {"dump_differences": changes, "direct": after["direct"], "operations": after["operations"]}
