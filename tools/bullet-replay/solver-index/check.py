#!/usr/bin/env python3
"""剛体の作業番号をグループ間で再利用する場面を旧版と照合する。"""
import argparse
from collections import Counter
from itertools import groupby, zip_longest
import json
from pathlib import Path
import platform
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
import build
import reference
from reference import require


def split_cases(raw):
    groups = {}
    case = None
    for row in raw.decode().splitlines():
        if row.startswith("case "):
            case = row[5:]
            require(case not in groups, f"場面の重複 {case}")
            groups[case] = []
        else:
            require(case is not None, "場面番号がありません")
            groups[case].append(row)
    require(tuple(groups) == reference.SCENES, "登録順が一致しません")
    return groups


def velocities(rows):
    # 比較用に初期化した作業番号だけを取り除く。
    return [row.split()[:4] + row.split()[5:] for row in rows if row.startswith("state ")]


def characterize(outputs):
    original = split_cases(outputs["original"])
    reset = split_cases(outputs["reset"])
    events = split_cases(outputs["observed-events"])
    reset_events = split_cases(outputs["reset-events"])
    results = {}
    for name in reference.SCENES:
        shared = name.startswith("k0-") and name.endswith("-n2")
        retained = []
        stale = []
        outside = 0
        groups = 0
        seen = set()
        for row in events[name]:
            if row.startswith("group "):
                seen.clear()
                groups += 1
            elif row.startswith("lookup "):
                fields = dict(token.split("=") for token in row.split()[1:])
                body = int(fields["body"])
                slot = int(fields["companion"])
                if slot >= 0 and body not in seen:
                    retained.append(body)
                if slot >= int(fields["size"]):
                    stale.append(body)
                seen.add(body)
            elif row.startswith("access "):
                fields = dict(token.split("=") for token in row.split()[2:])
                slot = int(fields["index"])
                require(0 <= slot < int(fields["capacity"]), f"容量の外を参照 {name}")
                if slot >= int(fields["size"]):
                    require(fields["owner"] == "-3", f"未使用スロットに所有者あり {name}")
                    outside += 1
        expected_groups = 4 if name.endswith("-n2") and not name.startswith("k2-") else 2
        require(groups == expected_groups, f"グループ数が異なります {name}")
        require(retained == stale == ([0, 0] if shared else []), f"作業番号の寿命が異なります {name}")
        require(bool(outside) == (shared and not name.startswith("k0-o0")), f"参照範囲が異なります {name}")
        require(not any(line.endswith("owner=-3") for line in reset_events[name]),
                f"初期化後の参照範囲が不正です {name}")
        values = velocities(original[name])
        require(len(values) == (6 if name.endswith("-n2") else 4), f"速度の記録が不完全です {name}")
        changed = values != velocities(reset[name])
        require(changed == shared, f"初期化に伴う速度の違いが異なります {name}")
        results[name] = dict(groups=groups, retained=retained, before_append=stale,
                             outside_live_size=outside, reset_changes_velocity=changed)
    return results


def compare(actual, expected, name):
    if actual == expected:
        return
    for i, (a, b) in enumerate(zip_longest(actual.splitlines(keepends=True),
                                          expected.splitlines(keepends=True)), 1):
        if a != b:
            raise ValueError(f"{name} の {i} 行目に相違があります  観測 {a!r}  基準 {b!r}")


def reversed_events(observed):
    def phase(row):
        if row.startswith(b"access setup_"):
            return "setup"
        if row.startswith(b"access finish "):
            return "finish"
        return None

    groups = Counter()
    changed = {"setup": 0, "finish": 0}
    result = []
    for name, rows in groupby(observed.splitlines(keepends=True), phase):
        block = list(rows)
        if name:
            groups[name, len(block)] += 1
            changed[name] += sum(a != b for a, b in zip(block, reversed(block)))
            block.reverse()
        result.extend(block)
    require(groups == {("setup", 2): 108, ("finish", 2): 48, ("finish", 3): 36, ("finish", 4): 12},
            f"逆順にする参照のまとまりが不正です {groups}")
    require(changed == {"setup": 216, "finish": 216}, f"逆順の観測件数に相違があります {changed}")
    return b"".join(result)


def replay(work, out, expected):
    summaries = {}
    for variant, exe in build.variants(work):
        for policy in ("generic", "sse"):
            name = f"{variant}-{policy}"
            result = subprocess.run([exe, policy], capture_output=True, timeout=60)
            (out / f"{name}.stdout").write_bytes(result.stdout)
            (out / f"{name}.stderr").write_bytes(result.stderr)
            require(result.returncode == 0, f"検証器の実行に失敗しました {name}")
            compare(result.stdout, expected["reset" if variant == "reset" else "original"], name)
            if variant == "reverse":
                events = reversed_events(expected["observed-events"])
            else:
                events = b"" if variant == "original" else expected[variant + "-events"]
            compare(result.stderr, events, name + " の参照記録")
            summaries[name] = dict(states=reference.sha(result.stdout), events=reference.sha(result.stderr))
            print(name, f"{len(reference.SCENES)} scenes", flush=True)
    return summaries


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out-dir", type=Path, required=True)
    parser.add_argument("--archives", type=Path, help="旧 CI の ZIP 4 個を置いたディレクトリ")
    args = parser.parse_args()
    out = args.out_dir.resolve()
    out.mkdir(parents=True, exist_ok=True)
    report = out / "solver-index.json"
    report.unlink(missing_ok=True)
    expected = reference.load(args.archives)
    summary = dict(platform=sys.platform, arch=platform.machine(), archives_checked=bool(args.archives),
                   cases=characterize(expected))
    with tempfile.TemporaryDirectory(dir=out) as directory:
        summary["runs"] = replay(Path(directory), out, expected)
    report.write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
