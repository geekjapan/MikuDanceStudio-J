"""4 環境の旧計測と同じ入力と基準値を用意する。"""
from contextlib import contextmanager
import gzip
import json
from pathlib import Path
from zipfile import ZipFile

from controls import replace, sha

DATA = Path(__file__).resolve().parent / "hosts"
MANIFEST = "d16b2bbc6bd5411478be756c89c0c6dde53c0ba96efe6412d0c788376585e36e"
QUERIES = ("support", "gjk-epa", "gjk-pair")
JOINT_TESTS = {
    "joint_solver::native_joint_solver_matches_every_setup_iteration_and_writeback_bit",
    "body_kernel::nonunit_factors_affect_existing_body_operations_like_native",
}


def profile(system, machine):
    host = (system, machine.lower())
    if host in (("linux", "x86_64"), ("win32", "amd64"), ("win32", "x86_64")):
        return "x64"
    if host in (("linux", "aarch64"), ("darwin", "arm64")):
        return "arm64"
    raise ValueError(f"旧版の計測がない環境です {host}")


def lf(data):
    return data.replace(b"\r\n", b"\n")


def stage(work, source=DATA):
    manifest = lf((source / "source.json").read_bytes())
    if sha(manifest) != MANIFEST:
        raise ValueError("ホスト別の計測目録が一致しません")
    metadata = json.loads(manifest)
    for name, record in metadata["files"].items():
        data = gzip.decompress((source / (name + ".gz")).read_bytes())
        if record != dict(sha256=sha(data), bytes=len(data), lines=len(data.splitlines())):
            raise ValueError(f"ホスト別の計測内容が一致しません {name}")
        (work / name).write_bytes(data)
    return metadata["captures"]


def query_paths(work, arch):
    suffix = "native" if arch == "x64" else "arm64"
    return {case: (work / f"{case}-inputs.tsv", work / f"{case}-{suffix}.tsv")
            for case in QUERIES}


def verify_archives(directory, work, tests, captures):
    for case, capture in captures.items():
        for item in capture["archives"]:
            path = directory / f"{item['artifact']}.zip"
            if sha(path.read_bytes()) != item["sha256"]:
                raise ValueError(f"旧 CI の ZIP が一致しません {path.name}")
            with ZipFile(path) as archive:
                compare(archive, case, item["host"], work, tests)
            print("旧計測と一致", case, item["host"], flush=True)


def compare(archive, case, host, work, tests):
    def check(expected, *names):
        for name in names:
            saved = archive.read(f"capture/{name}.tsv")
            if lf(saved) != lf(expected):
                raise ValueError(f"旧版の記録と相違があります {case} {host} {name}")

    if case == "joint":
        if host.startswith("msvc-"):
            native = work / "joint-msvc.tsv"
            factors = work / "factors-msvc.tsv"
        else:
            native = tests / "solver_data/native-x86_64.tsv"
            factors = tests / "solver_data/factors.tsv"
        check(native.read_bytes(), "native", "rust")
        check(factors.read_bytes(), "factors")
        return
    arch = "arm64" if host in ("macos-15", "ubuntu-24.04-arm") else "x64"
    inputs, native = query_paths(work, arch)[case]
    check(inputs.read_bytes(), "inputs")
    check(native.read_bytes(), "native", "rust", "observed")
    if case == "gjk-epa":
        raw = tests / "gjk_epa_data"
        expected = "raw-native.tsv" if arch == "arm64" else "raw-native-linux-x64.tsv"
        data = (raw / expected).read_bytes()
        check((raw / "raw-inputs.tsv").read_bytes(), "raw-inputs")
        check(data, "raw-native", "raw-rust", "raw-negative-rust")
        check(data.replace(b"00000000", b"80000000", 1), "raw-negative-native")
    if case == "gjk-pair":
        fallback = tests / "gjk_pair_data"
        check((fallback / "fallback-inputs.tsv").read_bytes(), "fallback-inputs")
        check((fallback / "fallback-native.tsv").read_bytes(), "fallback-native",
              "fallback-rust", "fallback-observed", "fallback-independent-native")
        check((fallback / "inputs.tsv").read_bytes(), "compact-inputs")
        compact = "native.tsv" if arch == "arm64" else "native-x64.tsv"
        check((fallback / compact).read_bytes(), "compact-native",
              "compact-rust", "compact-observed")


def query_env(work, env, arch):
    result = env.copy()
    for case, (inputs, native) in query_paths(work, arch).items():
        name = "MDS_" + case.upper().replace("-", "_")
        result[name + "_INPUTS"] = str(inputs)
        result[name + "_NATIVE"] = str(native)
        result[name + "_ACTUAL"] = str(work / (case + "-actual.tsv"))
    return result


def verify_actual(work, arch):
    result = {}
    for case, (_, native) in query_paths(work, arch).items():
        actual = lf((work / (case + "-actual.tsv")).read_bytes())
        if actual != native.read_bytes():
            raise ValueError(f"Rust が出力した全行が旧計測と一致しません {case}")
        result[case] = dict(sha256=sha(actual), lines=len(actual.splitlines()))
    return result


@contextmanager
def msvc_joint(work, tests):
    # MSVC で生成した入力と期待値を一組として使い、再生後に元に戻す。
    joint = tests / "solver_data/native-x86_64.tsv"
    factors = tests / "solver_data/factors.tsv"
    harness = tests / "pure_bullet/joint_solver.rs"
    original = {path: path.read_bytes() for path in (joint, factors, harness)}
    try:
        joint.write_bytes((work / "joint-msvc.tsv").read_bytes())
        factors.write_bytes((work / "factors-msvc.tsv").read_bytes())
        source = original[harness].decode("utf-8")
        harness.write_bytes(replace(source, "assert_eq!(row_events, 20_580);",
                                    "assert_eq!(row_events, 20_640);").encode("utf-8"))
        yield
    finally:
        for path, data in original.items():
            path.write_bytes(data)
