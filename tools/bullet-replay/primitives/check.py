#!/usr/bin/env python3
"""Bullet の固定試験と旧版の Linux x64 全件記録を Rust だけで再生する。"""
import argparse
import gzip
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tempfile
from zipfile import ZipFile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE))
import controls
import hosts
import mutations

BULLET = Path("rust/crates/mds-bullet")
TESTS = BULLET / "tests"
DBVT = Path("tools/bullet-rust-dbvt-check")
RUSTC = ["rustup", "run", "1.95.0", "rustc", "--edition=2021"]
EXTENDED = ("box-box", "capsule-capsule", "simplex")
PROFILES = ("activation", "gjk-epa", "gjk-pair", "islands", "support")


def trace_paths():
    for case in (*EXTENDED, *PROFILES):
        prefix = "finite-" if case == "simplex" else ""
        for kind in ("inputs", "native"):
            yield f"{case}/{prefix}{kind}.tsv", f"{case}-{kind}.tsv"


def stage_traces(work, source=HERE / "linux-x64"):
    metadata = json.loads((source / "source.json").read_bytes())
    records = metadata["files"]
    if set(records) != {name for name, _ in trace_paths()}:
        raise ValueError("旧版の記録に不足または余分なファイルがあります")
    for name, filename in trace_paths():
        data = gzip.decompress((source / (filename + ".gz")).read_bytes())
        actual = {"sha256": hashlib.sha256(data).hexdigest(), "bytes": len(data),
                  "lines": len(data.splitlines())}
        if actual != records[name]:
            raise ValueError(f"旧版の入力・出力記録が一致しません ({name})")
        (work / filename).write_bytes(data)
    for path, record in fixed_paths(metadata):
        data = path.read_bytes().replace(b"\r\n", b"\n")
        if (hashlib.sha256(data).hexdigest() != record["sha256"]
                or len(data) != record["bytes"] or len(data.splitlines()) != record["lines"]):
            raise ValueError(f"既存の固定データが一致しません ({path.name})")
    controls.stage(work, metadata["wake"])
    return metadata


def fixed_paths(metadata):
    fixed = metadata["fixed"]
    paths = {record["path"] for record in fixed.values()}
    if len(paths) != 25 or len(fixed) != 25:
        raise ValueError("固定データの対応表が不正です")
    for record in fixed.values():
        path = (ROOT / TESTS / record["path"]).resolve()
        if not path.is_relative_to(ROOT / TESTS) or path.suffix != ".tsv":
            raise ValueError(f"不正なパス {path}")
        yield path, record


def verify_archive(archive, work, metadata):
    """発行時の ZIP を展開せず、保存したデータと旧版の診断を照合する。"""
    digest = hashlib.sha256()
    with archive.open("rb") as file:
        for block in iter(lambda: file.read(1024 * 1024), b""):
            digest.update(block)
    if digest.hexdigest() != metadata["sha256"]:
        raise ValueError("旧版の ZIP の SHA-256 が一致しません")
    with ZipFile(archive) as saved:
        for name, filename in trace_paths():
            if saved.read(name) != (work / filename).read_bytes():
                raise ValueError(f"元の ZIP と一致しません ({name})")
        for name, record in metadata["fixed"].items():
            if hashlib.sha256(saved.read(name)).hexdigest() != record["sha256"]:
                raise ValueError(f"元の固定データと一致しません ({name})")
        controls.verify_sources(saved, metadata)
        for case, expected in mutations.checksums().items():
            group, name = case.split("/")
            log = saved.read(f"{group}/mutations/{name}/test.log").decode("utf-8")
            data = mutations.diagnostic(log, mutations.TESTS[group][2])
            if not data or hashlib.sha256(data.encode()).hexdigest() != expected:
                raise ValueError(f"元の差分と一致しません ({case})")


def stage_sources(work, full):
    # テスト用のコピーだけを拡張して既存の非公開関数を使う。製品のソースは変更しない。
    for directory in (BULLET / "src/core", TESTS):
        shutil.copytree(ROOT / directory, work / directory)
    (work / DBVT).mkdir(parents=True, exist_ok=True)
    for name in ("fixtures.rs", "native-topdown-nontermination.tsv"):
        shutil.copyfile(ROOT / DBVT / name, work / DBVT / name)
    if full:
        extra = (HERE / "full_trace.rs").read_bytes()
        for case in EXTENDED:
            source = work / TESTS / "pure_bullet" / (case.replace("-", "_") + ".rs")
            with source.open("ab") as out:
                out.write(b"\n" + extra)


def compile_tests(work, env, crt, *, mutation=False):
    exe = work / ("pure_bullet.exe" if os.name == "nt" else "pure_bullet")
    flags = ["-D", "warnings"]
    if mutation:
        flags = ["--cap-lints", "allow", "-C", f"incremental={work / 'incremental'}"]
    subprocess.run([*RUSTC, "--test", *flags, "-C", "opt-level=2",
                    "--extern", f"mds_crtmath={crt}", work / TESTS / "pure_bullet.rs",
                    "-o", exe], env=env, check=True)
    return exe


def required_tests(full):
    names = (HERE / "fixtures.txt").read_text(encoding="utf-8").splitlines()
    if len(set(names)) != 97 or len(names) != 97:
        raise ValueError("旧版で実行した試験の一覧が不正です")
    if not full:
        return set(names)
    prefixes = tuple(name.replace("-", "_") + "::" for name in PROFILES)
    return {name for name in names if name.startswith(prefixes)} | {
        "core::contact::box_box_tests::replay_linux_x64_trace",
        "core::contact::capsule_capsule_tests::replay_linux_x64_trace",
        "simplex::replay_linux_x64_trace",
    }


def check_results(stdout, required):
    passed = [
        line[5:-7].removesuffix(b" - should panic").decode("utf-8")
        for line in stdout.splitlines() if line.startswith(b"test ") and line.endswith(b" ... ok")
    ]
    summary = f"test result: ok. {len(passed)} passed; 0 failed; 0 ignored;".encode()
    if len(set(passed)) != len(passed) or summary not in stdout:
        raise RuntimeError("試験結果の集計が一致しません")
    missing = required.difference(passed)
    if missing:
        raise RuntimeError(f"実行されていない試験 {sorted(missing)}")
    return sorted(passed)


def run_tests(exe, env, args, logfile, *, full=False, required=None):
    result = subprocess.run([exe, "--format=pretty", "--color=never", *args], env=env,
                            timeout=180, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    logfile.write_bytes(result.stdout)
    if result.returncode or b"test result: ok." not in result.stdout:
        sys.stderr.buffer.write(result.stdout[-4096:])
        raise RuntimeError(f"試験失敗 ({logfile})")
    passed = check_results(result.stdout, required if required is not None else required_tests(full))
    print(logfile.name, len(passed), flush=True)
    return passed


def trace_env(work, env):
    result = dict(env, MDS_BULLET_TRACES=str(work))
    for case in PROFILES:
        for kind in ("inputs", "native"):
            key = f"MDS_{case}_{kind}".upper().replace("-", "_")
            result[key] = str(work / f"{case}-{kind}.tsv")
    return result


def host_tests(work, env, arch, exe, out, crt):
    prefixes = tuple(name.replace("-", "_") + "::" for name in hosts.QUERIES)
    names = {name for name in required_tests(False) if name.startswith(prefixes)}
    passed = run_tests(exe, hosts.query_env(work, env, arch), ["--exact", *sorted(names)],
                       out / "queries.log", required=names)
    result = {"profile": arch, "tests": passed, "queries": hosts.verify_actual(work, arch)}
    if arch == "x64":
        with hosts.msvc_joint(work, work / TESTS):
            msvc = compile_tests(work, env, crt)
            result["msvc_joint"] = run_tests(msvc, env, ["--exact", *sorted(hosts.JOINT_TESTS)],
                                             out / "msvc-joint.log", required=hosts.JOINT_TESTS)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out-dir", type=Path, required=True)
    parser.add_argument("--reference-zip", type=Path,
                        help="試験前に元の GitHub Actions の ZIP と比較する")
    parser.add_argument("--host-archives", type=Path,
                        help="4 系統の旧計測 ZIP 15 個を置いたディレクトリと照合する")
    parser.add_argument("--mutations", nargs="?", const="all", choices=["all", *mutations.TESTS],
                        help="Linux x64 で意図した変更を比較試験が検出するか確認する")
    args = parser.parse_args()
    out = args.out_dir.resolve()
    out.mkdir(parents=True, exist_ok=True)
    report = out / "primitives.json"
    report.unlink(missing_ok=True)
    arch = hosts.profile(sys.platform, platform.machine())
    full = sys.platform == "linux" and platform.machine() == "x86_64"
    if args.mutations and not full:
        parser.error("--mutations は Linux x64 の記録を使用します")
    with tempfile.TemporaryDirectory(dir=out, prefix="replay-") as directory:
        work = Path(directory)
        env = {key: val for key, val in os.environ.items() if not key.startswith("MDS_")}
        env.update(TMPDIR=directory, TEMP=directory, TMP=directory)
        records = stage_traces(work)
        if args.reference_zip:
            verify_archive(args.reference_zip, work, records)
        captures = hosts.stage(work)
        if args.host_archives:
            hosts.verify_archives(args.host_archives, work, ROOT / TESTS, captures)
        stage_sources(work, full)
        crt = work / "libmds_crtmath.rlib"
        subprocess.run([*RUSTC, "--crate-name", "mds_crtmath", "--crate-type", "rlib",
                        "-C", "opt-level=2", ROOT / "rust/crates/mds-crtmath/src/lib.rs",
                        "-o", crt], env=env, check=True)
        exe = compile_tests(work, env, crt)
        passed = run_tests(exe, env, ["--skip", "replay_linux_x64_trace"], out / "fixtures.log")
        summary = {"platform": sys.platform, "arch": platform.machine(), "fixtures": passed,
                   "reference": records["commit"], "archive_checked": bool(args.reference_zip),
                   "full": []}
        if full:
            filters = ["replay_linux_x64_trace", *(name.replace("-", "_") + "::" for name in PROFILES)]
            summary["full"] = run_tests(exe, trace_env(work, env), filters, out / "full.log", full=True)
            controls.check_zero(exe, work, work / TESTS, env, records["signed_zero"], out)
            summary["signed_zero"] = records["signed_zero"]["diagnostic"]
            observer = controls.build_observer(RUSTC, work, work / BULLET, crt, env)
            summary["wake"] = controls.check_wake(observer, work, env, out)
        if args.mutations:
            def build():
                return compile_tests(work, env, crt, mutation=True)
            summary["mutations"] = mutations.run(
                args.mutations, work / BULLET, out, env, trace_env(work, env), build
            )
            exe = compile_tests(work, env, crt)
            run_tests(exe, env, ["--skip", "replay_linux_x64_trace"], out / "restored-fixtures.log")
            run_tests(exe, trace_env(work, env), filters, out / "restored-full.log", full=True)
        summary["host_archives_checked"] = bool(args.host_archives)
        summary["host_measurements"] = host_tests(work, env, arch, exe, out, crt)
        report.write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
