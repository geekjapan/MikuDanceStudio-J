#!/usr/bin/env python3
"""保存済みの Bullet 観測を Rust 1.95.0 で再生する。"""

import argparse
import io
from pathlib import Path
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from build import Build, diagnostic_solver, observe_simplex
from common import CORE, CRT, HERE, LOCAL, read_archive, require, save, sha, snapshot, sources
import mixed
import schema


def compare(name, actual, expected):
    if actual == expected:
        return
    for row, (left, right) in enumerate(zip(expected.splitlines(True), actual.splitlines(True)), 1):
        if left != right:
            words = zip(left.split(), right.split())
            field = next((i for i, (a, b) in enumerate(words) if a != b), "長さまたは区切り")
            raise ValueError(f"{name} の {row} 行目が不一致、列 {field}（0 始まり）")
    raise ValueError(f"{name} の長さが不一致、旧 {len(expected)}、実測 {len(actual)}")


def replay_mixed(build, case, compiler, selected):
    host, profile, inputs = mixed.select_profile(case, compiler)
    folder = build.out / "mixed"
    exe = build.compile(folder, "mixed")
    incoming = folder / "inputs.tsv"
    incoming.write_bytes(inputs)
    output = folder / "final.tsv"
    result = build.execute(folder / "events", [exe, incoming, output],
                           consume=lambda stream: mixed.compare_trace(
                               stream, host, profile, case["coverage"], selected))
    final = output.read_bytes()
    reference = case["stdout"].encode()
    mixed.final_rows(final, reference, exact=host == LOCAL)
    for name in ("original.tsv", "native.tsv", "rust.tsv"):
        require(sha(final) == profile["captures"][name], f"混合ソルバーの最終出力が不一致 {name}")
    build.compile(build.out / "clippy", "mixed", clippy=True)
    result.update(host=host, profile=profile["name"], final_sha256=sha(final),
                  reference="linux-x64-recapture" if host == LOCAL else "historical-digests",
                  coverage=case["coverage"], solves=len(final.splitlines()))
    return result


def replay_persistent(build, cases):
    folder = build.out / "persistent"
    exe = build.compile(folder, "persistent")
    groups = 0
    for label, case in cases.items():
        incoming = folder / (label + ".input")
        incoming.write_bytes(case["input"].encode())
        mode = "scalar" if label.endswith("-scalar") else "simd"
        actual = build.execute(folder / label, [exe, incoming, mode])
        compare(label, actual, case["stdout"].encode())
        groups += actual.count(b"G ")
    require(len(cases) == 84 and groups == 288, "永続ソルバーの検査数が不正")
    return {"scenes": len(cases), "groups": groups}


def replay_dispatcher(build, data):
    folder = build.out / "dispatcher"
    exe = build.compile(folder, "dispatcher")
    observed = build.compile(build.out / "simplex", "dispatcher", changes={
        "dispatcher.rs": observe_simplex((CORE / "dispatcher.rs").read_text(encoding="utf-8")),
    })
    results = {}
    for label in ("dispatcher", "swap"):
        case = data[label]
        inputs = case["input"].encode()
        actual = build.execute(folder / label, [exe], stdin=inputs)
        probe = build.execute(folder / (label + "-observer"), [observed], stdin=inputs)
        schema.dispatcher(actual, inputs)
        compare(label, actual, case["stdout"].encode())
        compare("衝突処理の観測前後", probe, actual)
        allocated, expected = schema.native_dispatch(case["observer"])
        events = schema.simplex((folder / (label + "-observer.stderr")).read_bytes())
        require(events == expected and (events or label == "swap"), "単体法の共有観測が不一致")
        results[label] = {"commands": len(inputs.splitlines()), "rows": len(actual.splitlines()),
                          "native_allocations": allocated, "simplex": len(events)}
    return results


def replay_world(build, name, case):
    folder = build.out / name
    exe = build.compile(folder, name)
    observed = build.compile(build.out / (name + "-observer"), name, observe=True)
    expected = case["stdout"].encode()
    actual = build.execute(folder / "original", [exe])
    probe = build.execute(folder / "observer", [observed])
    schema.world(name, actual, expected)
    schema.preserved(name, actual)
    compare(name, actual, expected)
    compare(name + " の観測前後", probe, actual)
    counts = (folder / "observer.stderr").read_bytes()
    compare(name + " の登録数", counts, case["observer"].encode())
    return {"rows": len(actual.splitlines()), "snapshots": len(counts.splitlines())}


def replay_diagnostics(build):
    folder = build.out / "diagnostics"
    source = (CORE / "solver.rs").read_text(encoding="utf-8")
    binary = build.compile(folder, "diagnostics", changes={"solver.rs": diagnostic_solver(source)})
    name = "bullet_diagnostics::tracing_preserves_motors_and_all_32_frames"
    actual = build.execute(folder / "run", [binary, "--exact", name])
    require(f"test {name} ... ok".encode() in actual.splitlines(), "Bullet 診断試験が未実行")


def verify(build, report, mutations):
    index, data = read_archive()
    compiler = build.setup()
    report["reference_host"] = index["host"]
    report["reference_commit"] = index["commit"]
    tests = build.out / "tests"
    binary = build.compile(tests, "tests")
    actual = build.execute(tests / "run", [binary])
    for name in ("persistent_solver", "core::dispatcher::tests", "world_motion", "world_objects"):
        require(f"test {name}::".encode() in actual, f"Rust 試験が未実行 {name}")
    report["tests"] = actual.count(b" ... ok")
    require(report["tests"] >= 49, "Rust テストの件数が不足")
    print(f"Rust テスト {report['tests']} 件合格", flush=True)
    replay_diagnostics(build)
    report["diagnostics"] = "PASS"
    print("Bullet 診断 4 条件のモーター値と 32 フレームが一致", flush=True)
    selected = io.BytesIO() if mutations else None
    report["mixed"] = replay_mixed(build, data["mixed"], compiler, selected)
    print(f"混合ソルバー {report['mixed']['solves']} 回、記録どおりの NaN 差 {report['mixed']['different_words']} 語", flush=True)
    report["persistent"] = replay_persistent(build, data["persistent"])
    print("永続ソルバー 84 ケース一致", flush=True)
    report["dispatcher"] = replay_dispatcher(build, data)
    print("ディスパッチャーと共有状態が一致", flush=True)
    for name in ("objects", "motion"):
        report[name] = replay_world(build, name, data[name])
        print(f"{name} {report[name]['rows']} 行一致", flush=True)
    if mutations:
        from mutations import run_mutations
        report["mutations"] = "RUNNING"
        report["mutations"] = run_mutations(build, data, selected.getvalue())


def check(out, mutations):
    require(not out.is_symlink() and not out.is_junction(), "出力先にリンクを使用できません")
    out = out.resolve()
    for folder in (HERE, CORE, CRT, CORE.parents[1] / "tests"):
        require(not out.is_relative_to(folder), "ソース外の空の出力先を指定してください")
    out.mkdir(parents=True, exist_ok=True)
    require(not any(out.iterdir()), f"空の出力先が必要です {out}")
    status = out / "status.json"
    report = {"status": "RUNNING", "integrity": "NOT_RUN",
              "mutations": "NOT_RUN"}
    save(status, report)
    build = None
    try:
        build = Build(out)
        verify(build, report, mutations)
        report["status"] = "PASS_WITH_MUTATIONS" if mutations else "PASS_REPLAY"
    except BaseException as error:
        report.update(status="FAIL", error=str(error))
        if report["mutations"] == "RUNNING":
            report["mutations"] = "FAIL"
        raise
    finally:
        try:
            if build is None:
                report["integrity"] = "FAIL"
            else:
                save(out / "sources-end.json", sources())
                save(out / "generated-start.json", build.frozen)
                save(out / "generated-end.json", snapshot(build.generated, [build.generated]))
                build.verify()
                report["integrity"] = "PASS"
        except BaseException as error:
            report.update(status="FAIL", integrity="FAIL", integrity_error=str(error))
            raise
        finally:
            save(status, report)
    print(report["status"], status)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out-dir", required=True, type=Path, help="検査結果を保存する空のディレクトリ")
    parser.add_argument("--mutations", action="store_true", help="誤った実装をコンパイルして検出を確認する")
    arguments = parser.parse_args()
    check(arguments.out_dir, arguments.mutations)
