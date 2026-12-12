"""休止解除の呼び出しを全件比較し、符号付きゼロの相違を検出する。"""
import gzip
import hashlib
from itertools import zip_longest
from pathlib import Path
import subprocess

import mutations

HERE = Path(__file__).resolve().parent
WAKE = ("observer", "wake-focused-inputs", "wake-focused-native", "wake-focused-observer")


def sha(data):
    return hashlib.sha256(data).hexdigest()


def wake_rows(data):
    return b"".join(line for line in data.splitlines(keepends=True)
                    if line.startswith((b"I ", b"O wake_")))


def stage(work, records):
    if set(records) != {f"islands/{name}.tsv" for name in WAKE}:
        raise ValueError("休止解除の記録が揃っていません")
    for name in WAKE:
        data = gzip.decompress((HERE / f"linux-x64/islands-{name}.tsv.gz").read_bytes())
        record = records[f"islands/{name}.tsv"]
        if (sha(data) != record["sha256"] or len(data) != record["bytes"]
                or len(data.splitlines()) != record["lines"]):
            raise ValueError(f"休止解除の記録が変化しています ({name})")
        (work / f"islands-{name}.tsv").write_bytes(data)


def verify_sources(saved, records):
    for name, metadata in records["wake"].items():
        data = saved.read(name)
        if sha(data) != metadata["source_sha256"]:
            raise ValueError(f"元の記録のハッシュが違います ({name})")
        if name.endswith("observer.tsv"):
            data = wake_rows(data)
        if sha(data) != metadata["sha256"]:
            raise ValueError(f"休止解除の抽出結果が違います ({name})")
    log = saved.read("gjk-epa/raw-override-negative.log").decode()
    expected = mutations.diagnostic(log, "MDS_GJK_EPA_NATIVE_MISMATCH")
    if (sha(expected.encode()) != records["signed_zero"]["diagnostic"]
            or sha(saved.read("gjk-epa/raw-negative-native.tsv")) != records["signed_zero"]["native"]):
        raise ValueError("符号付きゼロの旧版との差が一致しません")


def check_zero(exe, work, tests, env, expected, out):
    raw = tests / "gjk_epa_data/raw-native-linux-x64.tsv"
    changed = raw.read_bytes().replace(b"00000000", b"80000000", 1)
    if sha(changed) != expected["native"]:
        raise ValueError("符号付きゼロを変更した入力が旧版と一致しません")
    bad = work / "signed-zero.tsv"
    bad.write_bytes(changed)
    test = "gjk_epa::directed_raw_inputs_match_native_words"
    result = subprocess.run([exe, "--exact", test], env=dict(env, MDS_GJK_EPA_RAW_NATIVE=str(bad)),
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, encoding="utf-8",
                            timeout=180)
    (out / "signed-zero.log").write_text(result.stdout, encoding="utf-8")
    if not mutations.mismatch(result, test, "MDS_GJK_EPA_NATIVE_MISMATCH", expected["diagnostic"]):
        raise ValueError("符号付きゼロの差を旧版と同じ箇所で検出できませんでした")
    print("符号付きゼロの差を検出", flush=True)


def replace(source, old, new):
    if source.count(old) != 1:
        raise ValueError(f"観測箇所が一意ではありません {old}")
    return source.replace(old, new)


def instrument(src, test):
    for branch, a, b in (("A", "a", "b"), ("B", "b", "a")):
        call = f"objects[{b}]\n                        .activation\n                        .activate(false, objects[{b}].classification);"
        before = f'crate::wake("{branch}_before", index, {a}, {b}, objects);'
        after = f'crate::wake("{branch}_after", index, {a}, {b}, objects);'
        src = replace(src, call, before + "\n" + call + "\n" + after)
    test = replace(test, "let id = input.n();", "let id = input.n(); crate::start(id);")
    test = replace(test, "let actual = replay(&input);", "let actual = replay(&input); crate::save();")
    return src, test


def build_observer(rustc, work, bullet, crt, env):
    paths = [bullet / "src/core/islands.rs", bullet / "tests/pure_bullet/islands.rs"]
    originals = [p.read_bytes() for p in paths]
    sources = instrument(*(p.read_text(encoding="utf-8") for p in paths))
    driver = work / "wake.rs"
    driver.write_bytes((HERE / "wake.rs").read_bytes())
    exe = work / "wake"
    try:
        for path, text in zip(paths, sources, strict=True):
            path.write_bytes(text.encode())
        subprocess.run([*rustc, "--test", "-D", "warnings", "--extern", f"mds_crtmath={crt}",
                        driver, "-o", exe], env=env, check=True)
    finally:
        for path, data in zip(paths, originals, strict=True):
            path.write_bytes(data)
    return exe


def compare_wake(expected, actual, subset):
    if actual == expected:
        return
    case = "?"
    rows = zip_longest(expected.splitlines(keepends=True), actual.splitlines(keepends=True))
    for i, (old, new) in enumerate(rows, start=1):
        if old and old.startswith(b"I "):
            case = old[2:].strip().decode()
        if old != new:
            raise ValueError(f"休止解除の観測結果が異なります ({subset}, ケース {case}, {i} 行目)")


def check_wake(exe, work, env, out):
    results = {}
    for subset, prefix in (("all", "islands-"), ("focused", "islands-wake-focused-")):
        output = work / f"actual-{subset}.tsv"
        expected = (work / (prefix + "observer.tsv")).read_bytes()
        paths = dict(MDS_ISLANDS_INPUTS=str(work / (prefix + "inputs.tsv")),
                     MDS_ISLANDS_NATIVE=str(work / (prefix + "native.tsv")),
                     MDS_WAKE_ACTUAL=str(output))
        result = subprocess.run([exe, "--exact", "islands::native_complete_scenarios"],
                                env=dict(env, **paths), timeout=180, stdout=subprocess.PIPE,
                                stderr=subprocess.STDOUT)
        log = out / f"wake-{subset}.log"
        log.write_bytes(result.stdout)
        if result.returncode or b"test result: ok. 1 passed;" not in result.stdout:
            raise RuntimeError(f"休止解除の状態が異なります ({log})")
        actual = output.read_bytes()
        compare_wake(expected, actual, subset)
        results[subset] = {branch: actual.count(f"O wake_{branch}_before ".encode()) for branch in "AB"}
        print("休止解除", subset, results[subset], flush=True)
    return results
