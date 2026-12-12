"""Rust 側に旧検査と同じ変更を一件ずつ加え、基準との比較で止まることを確認する。"""
import hashlib
import json
from pathlib import Path
import re
import subprocess

HERE = Path(__file__).resolve().parent
TESTS = {
    "box-box": (1, "core::contact::box_box_tests::replay_linux_x64_trace", "candidates at operation"),
    "capsule-capsule": (4, "core::contact::capsule_capsule_tests::native_capsule_capsule_traces_match_production_manifold", "manifold at operation"),
    "simplex": (1, "simplex::replay_linux_x64_trace", "simplex operation"),
    "support": (8, "support::nonvirtual_support_matches_native_words", "MDS_SUPPORT_NATIVE_MISMATCH"),
    "activation": (12, "activation::activation_traces_match_every_native_state_and_word", "operation "),
    "gjk-epa": (9, "gjk_epa::internal_queries_match_native_words", "MDS_GJK_EPA_NATIVE_MISMATCH"),
    "gjk-pair": (13, "gjk_pair::outer_and_persistent_mixed_pairs_match_native_words", "MDS_GJK_PAIR_NATIVE_MISMATCH"),
    "islands": (32, "islands::native_complete_scenarios", "native snapshot"),
}


def diagnostic(log, marker):
    """計算差分だけを取り出す。実行パス、スレッド ID、所要時間は比較しない。"""
    lines = log.splitlines()
    if marker.startswith("MDS_"):
        begin, end = marker + "_BEGIN", marker + "_END"
        if lines.count(begin) != 1 or lines.count(end) != 1:
            return ""
        start, stop = lines.index(begin), lines.index(end)
        return "\n".join(lines[start:stop + 1]) if stop > start + 1 else ""
    for i, line in enumerate(lines):
        if not line.startswith("assertion `left == right` failed: " + marker):
            continue
        if (i + 2 < len(lines) and lines[i + 1].startswith("  left: ") and
                lines[i + 2].startswith(" right: ") and lines[i + 1][8:] != lines[i + 2][8:]):
            return "\n".join(lines[i:i + 3])
    return ""


def mismatch(result, test, marker, digest):
    log = result.stdout
    if (result.returncode != 101 or log.count("panicked at ") != 1
            or f"test {test} ... FAILED" not in log or "0 passed; 1 failed;" not in log):
        return False
    data = diagnostic(log, marker)
    return bool(data) and (not digest or hashlib.sha256(data.encode()).hexdigest() == digest)


def mutate(root, spec):
    updated = {}
    for path, old, new in spec:
        file = (root / path).resolve()
        if file.suffix != ".rs" or not file.is_relative_to(root) or not old or old == new:
            raise ValueError(f"不正な変異先 {path}")
        source = updated.get(file)
        if source is None:
            source = file.read_text(encoding="utf-8")
        if source.count(old) != 1:
            raise ValueError(f"変更箇所を一意に特定できません {path} {old!r}")
        updated[file] = source.replace(old, new, 1)
    if not updated:
        raise ValueError("変更のない試験です")
    return updated


def cases_for(group):
    cases = json.loads((HERE / "changes" / (group + ".json")).read_bytes())
    if len(cases) != TESTS[group][0]:
        raise ValueError(f"{group} の変異数が異なります")
    if not all(re.fullmatch(r"[a-zA-Z0-9_-]+", name) for name in cases):
        raise ValueError(f"{group} に不正な試験名があります")
    return cases


def checksums():
    expected = json.loads((HERE / "changes/expected.json").read_bytes())
    keys = {f"{group}/{name}" for group in TESTS
            if group not in {"box-box", "capsule-capsule", "simplex"} for name in cases_for(group)}
    if set(expected) != keys or not all(re.fullmatch(r"[0-9a-f]{64}", h) for h in expected.values()):
        raise ValueError("旧検査の診断一覧が不正です")
    return expected


def run(area, root, out, env, full_env, build):
    groups = list(TESTS) if area == "all" else [area]
    expected = checksums()
    rejected = []
    for group in groups:
        _, test, marker = TESTS[group]
        cases = cases_for(group)
        directory = out / group
        directory.mkdir(exist_ok=True)
        run_env = full_env if group in {"box-box", "simplex", "gjk-pair"} else env
        for name, changes in cases.items():
            edits = mutate(root, changes)
            originals = {path: path.read_bytes() for path in edits}
            try:
                for path, data in edits.items():
                    path.write_text(data, encoding="utf-8", newline="\n")
                exe = build()
                result = subprocess.run([exe, "--exact", test], env=run_env, timeout=180,
                                        stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                        encoding="utf-8", errors="replace")
            finally:
                for path, data in originals.items():
                    path.write_bytes(data)
            (directory / (name + ".log")).write_text(result.stdout, encoding="utf-8")
            # 旧検査がログ本文も残した 74 件は差分そのものを比較する。
            digest = expected.get(f"{group}/{name}")
            if not mismatch(result, test, marker, digest):
                raise RuntimeError(f"比較で差を検出できませんでした ({group}/{name})")
            rejected.append(f"{group}/{name}")
            print("検出", rejected[-1], flush=True)
    return rejected
