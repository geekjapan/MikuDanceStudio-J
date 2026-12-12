"""旧版の計測記録から剛体の状態と、参照先の所有者を読み取る。"""
import gzip
import hashlib
from itertools import permutations
import json
from pathlib import Path
import re
from zipfile import ZipFile

DATA = Path(__file__).resolve().parent / "data"
SCENES = tuple(f"k{k}-o{''.join(order)}-n{n}" for k in range(3)
               for order in permutations("012") for n in (1, 2))
ACCESS = re.compile(r"access line=(\d+) (index=(\d+) size=(\d+) capacity=(\d+) owner=(-?\d+))")
PHASES = {
    1012: ("setup_a", [1012], 1),
    1014: ("setup_b", [1014], 1),
    1510: ("normal", [1510, 1511, 1512], 2),
    1527: ("friction", [1527, 1528], 2),
    1695: ("finish", [1695, 1696], 1),
}


def require(value, reason):
    if not value:
        raise ValueError(reason)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def access_row(row):
    m = ACCESS.fullmatch(row)
    require(m, f"アクセス記録の書式が異なります {row}")
    line, text, raw_index, raw_size, raw_capacity, raw_owner = m.groups()
    index, size, capacity, owner = map(int, (raw_index, raw_size, raw_capacity, raw_owner))
    require(index < capacity and size <= capacity, f"容量が不正です {row}")
    require((index >= size) == (owner == -3), f"旧検査の所有者と使用中の範囲が矛盾します {row}")
    return int(line), index, text


def events(log):
    # 同じ行の引数評価順だけをそろえる。行種別、グループ、反復順は保持する。
    rows = iter(log.splitlines())
    for row in rows:
        if not row.startswith("access "):
            yield row
            continue
        first = access_row(row)
        require(first[0] in PHASES, f"不明な参照箇所です {row}")
        phase, locations, width = PHASES[first[0]]
        previous = None
        for line in locations:
            current = []
            for _ in range(width):
                observed = first if first else access_row(next(rows, ""))
                first = None
                require(observed[0] == line, f"参照順が異なります {row}")
                current.append(observed[1:])
            current.sort()
            require(previous is None or previous == current, f"同じ行の参照先が変化しました {row}")
            previous = current
        for _, details in previous:
            yield f"access {phase} {details}"


def archive_data(source, commit):
    outputs = {k: [] for k in ("original", "reset", "observed-events", "reset-events")}
    with ZipFile(source) as z:
        require(json.loads(z.read("provenance.json"))["git"].strip() == commit, "参照コミットが異なります")
        for name in SCENES:
            streams = {}
            for mode in ("original", "observed", "reset"):
                key = f"{name}-{mode}"
                state = json.loads(z.read(key + ".result.json"))
                require(state["returncode"] == 0 and not state["timeout"], f"旧版が失敗しています {key}")
                stdout = z.read(key + ".stdout").decode().splitlines()
                require(stdout[0].count(" placement_new=1 ") == 1, f"旧版のメモリ設定が不明です {key}")
                stdout[0] = stdout[0].replace(" placement_new=1 ", " ")
                streams[mode] = [f"case {name}", *stdout]
                if mode != "original":
                    stderr = z.read(key + ".stderr").decode()
                    outputs[mode + "-events"].extend([f"case {name}", *events(stderr)])
            require(streams["original"] == streams["observed"], f"観測による出力変化があります {name}")
            for mode in ("original", "reset"):
                outputs[mode].extend(streams[mode])
    return {key: ("\n".join(lines) + "\n").encode() for key, lines in outputs.items()}


def load(archives):
    meta = json.loads((DATA / "source.json").read_bytes())
    expected = {}
    for name in ("original", "reset", "observed-events", "reset-events"):
        data = gzip.decompress((DATA / f"{name}.txt.gz").read_bytes())
        require(sha(data) == meta["sha256"][name], f"参照記録が変化しました {name}")
        cases = [line[5:] for line in data.decode().splitlines() if line.startswith("case ")]
        require(tuple(cases) == SCENES, f"場面の欠落や順序違いがあります {name}")
        expected[name] = data
    if archives:
        require(len(meta["hosts"]) == 4, "4 ホストの成果物が必要です")
        for host, info in meta["hosts"].items():
            source = archives / (str(info["artifact"]) + ".zip")
            require(sha(source.read_bytes()) == info["sha256"], f"元の ZIP が違います {host}")
            require(archive_data(source, meta["commit"]) == expected, f"旧 CI と記録が異なります {host}")
    return expected
