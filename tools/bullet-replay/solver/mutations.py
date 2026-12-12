"""旧版と同じ誤実装を別の Rust 実行ファイルに入れ、意味のある出力差を要求する。"""

import json
import re

from build import EXE, RUST, observe_simplex
from common import CORE, HERE, require, save, sha
import mixed
import schema

COUNTS = {"mixed": 19, "persistent": 14, "dispatcher": 11, "objects": 11, "motion": 24}
REGISTRATION = ("register-after-point-acceptance", "register-masszero-kinematic")
JOINT_RESET = ("joint-delta-reset", "joint-linear-reset", "joint-angular-reset")


def changes_for(suite, edits):
    changes = {}
    for name, before, after in edits:
        require(re.fullmatch(r"[a-z_]+\.rs", name), f"不正な置換対象 {name}")
        path = RUST / f"{suite}.rs" if name == "runner.rs" else CORE / name
        current = changes[name] if name in changes else path.read_text(encoding="utf-8")
        require(before != after and current.count(before) == 1, f"置換位置が一意でありません {name}")
        changes[name] = current.replace(before, after)
    require(changes, f"変更を伴わない変異 {suite}")
    if suite == "dispatcher":
        path = CORE / "dispatcher.rs"
        changes[path.name] = observe_simplex(changes.get(path.name, path.read_text(encoding="utf-8")))
    return changes


def run_mixed(build, binary, folder, trace, mode=None):
    cases = mixed.SUBSET if mode is None else mixed.DIRECTED[mode]
    source = build.out / "mixed"
    label = "main" if mode is None else f"mode-{mode}"
    inputs = folder / f"{label}.input"
    inputs.write_bytes(mixed.subset((source / "inputs.tsv").read_bytes(), cases))
    final = folder / f"{label}.tsv"
    reference = mixed.subset((source / "final.tsv").read_bytes(), cases)
    expected = trace if mode is None else mixed.subset(trace, cases)
    difference = build.execute(folder / label, [binary, inputs, final],
                               consume=lambda stream: mixed.mutant_trace(stream, expected, cases))
    actual = final.read_bytes()
    mixed.final_rows(actual, reference)
    return {"stdout_equal": actual == reference, "first_trace_difference": difference}


def mixed_result(build, binary, folder, name, trace):
    result = run_mixed(build, binary, folder, trace)
    require(not result["stdout_equal"] or result["first_trace_difference"], f"変異を検出できません {name}")
    if name in REGISTRATION:
        for mode, ids in mixed.DIRECTED.items():
            directed = run_mixed(build, binary, folder, trace, mode)
            event = (min(ids) + REGISTRATION.index(name), 0, 0, -1, -1)
            diff = directed["first_trace_difference"]
            require(diff and diff["event"] == diff["actual"] == event, f"登録時点で検出できません {name} {mode}")
            result[str(mode)] = directed
    return result


def persistent_result(build, binary, folder, name, cases):
    inputs = build.out / "persistent"
    if name in JOINT_RESET:
        rejected, checked = [], []
        for label, case in cases.items():
            if label[1] not in "3456":
                continue
            mode = "scalar" if label.endswith("-scalar") else "simd"
            command = [binary, inputs / (label + ".input"), mode, "--first-step"]
            actual = build.execute(folder / label, command)
            expected = [line.split() for line in case["stdout"].splitlines() if line.startswith("V 0 ")]
            rows = [line.split() for line in actual.decode("ascii").splitlines() if line.startswith("V ")]
            require(len(rows) == len(expected) == 3, f"初回速度の件数が不正 {label}")
            for row, old in zip(rows, expected):
                require(len(row) == 9 and row[:3] == old[:3], f"初回速度の形式が不正 {label}")
                schema.words(row[3:])
            if rows != expected:
                rejected.append(label)
            checked.append(label)
        defined = [label for label in checked if "-o102-" in label or "-o120-" in label]
        require(len(checked) == 48 and len(rejected) == 16 and rejected == defined,
                f"{name} の初回速度で検出したケースが不一致 {rejected}")
        return {"scenes": len(checked), "native_comparison_rejected": rejected}
    if name == "step-workspace-clearing":
        label = "k0-o012-n2"
        actual = build.execute(folder / label, [binary, inputs / (label + ".input"), "simd"])
        rows = actual.decode("ascii").splitlines()
        old = cases[label]["stdout"].splitlines()
        differences = [(a, b) for a, b in zip(old, rows) if a != b]
        require(len(rows) == len(old) and differences == [("BPOOL 0 4", "BPOOL 0 0")],
                f"作業領域を毎回消去した際の容量差が不一致 {differences}")
        return {"scene": label, "differences": differences}
    actual = build.execute(folder / "test", [binary, "persistent_solver::"], failing_test=True)
    failures = re.findall(rb"^test persistent_solver::(\w+) \.\.\. FAILED$", actual, re.MULTILINE)
    require(failures, f"永続ソルバーの検査に失敗がありません {name}")
    return {"failed_tests": sorted(s.decode() for s in failures)}


def dispatcher_result(build, binary, folder, name, data):
    label = "swap" if name in ("omit-moved-owner-update", "delayed-release") else "dispatcher"
    case = data[label]
    inputs = case["input"].encode()
    actual = build.execute(folder / label, [binary], stdin=inputs)
    schema.dispatcher(actual, inputs)
    simplex = schema.simplex((folder / (label + ".stderr")).read_bytes())
    expected = [row for row in case["observer"].splitlines() if row.startswith("SIMPLEX ")]
    rows_equal = actual == case["stdout"].encode()
    require(not rows_equal or simplex != expected, f"衝突の変異を検出できません {name}")
    if name == "per-pair-simplex":
        require(rows_equal and simplex == ["SIMPLEX 0"] * len(expected), "単体法の共有解除が観測できません")
    if name == "contact-clone-copyback":
        changed = [(a, b) for a, b in zip(case["stdout"].splitlines(), actual.decode().splitlines()) if a != b]
        require(changed and all(a.startswith("L ") and a[:-1] + "0" == b for a, b in changed),
                "接触点の複製が共有判定に反映されません")
    return {"scene": label, "stdout_equal": rows_equal, "simplex_equal": simplex == expected}


def run_one(build, folder, suite, name, edits, data, trace):
    driver = suite
    if suite == "persistent" and name not in (*JOINT_RESET, "step-workspace-clearing"):
        driver = "tests"
    binary = build.compile(folder, driver, changes=changes_for(suite, edits))
    if suite == "mixed":
        result = mixed_result(build, binary, folder, name, trace)
    elif suite == "persistent":
        result = persistent_result(build, binary, folder, name, data[suite])
    elif suite == "dispatcher":
        result = dispatcher_result(build, binary, folder, name, data)
    else:
        actual = build.execute(folder / "result", [binary])
        expected = data[suite]["stdout"].encode()
        schema.world(suite, actual, expected)
        require(actual != expected, f"ワールドの変異を検出できません {name}")
        result = {"rows": len(actual.splitlines()), "sha256": sha(actual)}
    binary.unlink()
    return result


def run_mutations(build, data, trace):
    variants = json.loads((HERE / "recipes.json").read_bytes())
    require({k: len(v) for k, v in variants.items()} == COUNTS, "変異の内訳が不一致")
    parent = build.out / "mutations"
    parent.mkdir()
    control = parent / "mixed-control"
    control.mkdir()
    clean = run_mixed(build, build.out / "mixed" / ("runner" + EXE), control, trace)
    require(clean["stdout_equal"] and not clean["first_trace_difference"], "変異用の抜粋を単独実行すると結果が不一致")
    results = {}
    for suite in COUNTS:
        for name, edits in variants[suite].items():
            require(re.fullmatch(r"[a-z0-9][a-z0-9.-]+", name), f"不正な変異名 {name}")
            label = f"{suite}-{name}"
            results[label] = {"status": "RUNNING"}
            save(parent / "results.json", results)
            try:
                result = run_one(build, parent / label, suite, name, edits, data, trace)
                results[label] = {"status": "CAUGHT", **result}
            except BaseException as error:
                results[label] = {"status": "FAIL", "error": str(error)}
                raise
            finally:
                save(parent / "results.json", results)
            print(f"変異 {len(results)}/{sum(COUNTS.values())} {label} を検出", flush=True)
    return COUNTS
