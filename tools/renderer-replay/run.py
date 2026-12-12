#!/usr/bin/env python3
"""現行 Rust の描画と旧版の実測値を一時コピー上で照合する。"""

import argparse
import json
import os
from pathlib import Path
import shutil
import sys
import tempfile

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from common import (ROOT, built, command, compile_test, prepare_inputs, profile_source, receipt,
                    records, require, sample, source_copy, sources, write_json)
import census
import gpu
import measure
import native


def profile(out, tmp, env, opt, wrapper, dll=None):
    prepare_inputs(out / "input")
    for mode in ("control", "observed"):
        directory = out / mode
        directory.mkdir()
        with tempfile.TemporaryDirectory(dir=tmp) as scratch:
            work = Path(scratch)
            source_copy(work)
            profile_source(work, mode == "observed")
            run_env = dict(env, MDS_REPLAY_INPUT="input", MDS_REPLAY_OUTPUT=mode)
            run_env.pop("MDS_REPLAY_OBSERVED", None)
            if mode == "observed":
                run_env["MDS_REPLAY_OBSERVED"] = "1"
            flags = ["--lib", "--release", "--config", f"profile.release.package.mds-accessory.opt-level={opt}"]
            binary = compile_test(work, directory, run_env, "mds-accessory", "mds_accessory", flags)
            if dll:
                shutil.copyfile(binary, directory / "profile.exe")
                binary = directory / "profile.exe"
            command(directory, "profile", [*wrapper, binary, "mesh::replay::", "--nocapture", "--test-threads=1"],
                    run_env, cwd=out)
            if dll:
                native.acquire(directory, work, run_env, opt, wrapper, dll)
                census.acquire(directory, run_env)


def windows(out):
    comparisons = {}
    coverage = {}
    for opt in (2, 0):
        path = out / f"opt{opt}"
        for mode in ("control", "observed"):
            directory = path / mode
            built(directory, "renderer_profile", opt, "native.exe")
            receipt(directory, "native")
            for program in ("profile", "native"):
                receipt(directory, program + "-code")
                coverage[f"opt{opt}/{mode}/{program}"] = census.verify(directory, program)
        rust = measure.verify(path, opt, windows=True)
        before = native.verify(path / "control", False)
        after = native.verify(path / "observed", True)
        require(before == after, "D3DX の計測によって結果が変化した")
        comparisons[opt] = {"rust": rust, "native": after}
    require(comparisons[2] == comparisons[0], "最適化の有無で結果が変化した")
    return {**comparisons[2], "census": coverage}


def evaluate(mode, out):
    if mode == "gpu":
        result = gpu.verify(out)
        print(f'全 {result["calls"]} 描画・{result["samples"]} サンプルと床の変更 2 条件を照合')
        print("既知の差は selfshadow_30 と skin_0 / skin_30 の画像、床 A0 の影描画と XZ 座標です。")
        return result
    result = windows(out) if mode == "windows" else measure.verify(out)
    rust = result["rust"] if mode == "windows" else result
    differences = {k: len(v) for k, v in rust["dump_differences"].items()}
    print(f"影 18 条件・5 メッシュ・直接変換 15 件・実行時の演算 5 件を照合。旧版との成分差 {differences}")
    if mode == "windows":
        print(f'D3DX9 実行デバイス {result["native"]["device"]}、逆数のビット列 {result["native"]["reciprocals"]}')
    return result


def verify(out):
    manifest = sample.load_json((out / "sha256.json").read_bytes())
    require(records(out) == manifest["files"], "証跡の欠落・追加・改変")
    require(manifest["sources"] == sources(), "ソースツリーまたは比較元が計測時と異なる")
    mode = manifest["mode"]
    require(mode in ("cpu", "gpu", "windows"), "計測の種別が不明")
    expected = sample.load_json((out / "result.json").read_bytes())
    require(json.loads(json.dumps(evaluate(mode, out))) == expected, "再検証の結果が違う")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=["cpu", "gpu", "windows", "verify"])
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--wine", type=Path, help="Windows x64 用にクロスコンパイルして Wine で実行")
    parser.add_argument("--dll", type=Path, help="DirectX June 2010 の x64 d3dx9_43.dll")
    args = parser.parse_args()
    out = args.out.resolve()
    require(args.mode == "windows" or not (args.wine or args.dll), "Windows だけで使えるオプションです")
    if args.mode == "verify":
        verify(out)
        return
    require(not out.is_relative_to(ROOT), "出力はソースツリーの外に指定してください")
    out.mkdir(parents=True)
    before = sources()
    with tempfile.TemporaryDirectory(prefix="mds-renderer-") as scratch:
        env = dict(os.environ, CARGO_INCREMENTAL="0")
        env.setdefault("CARGO_TARGET_DIR", str(Path(scratch) / "target"))
        if args.mode == "gpu":
            gpu.acquire(out, Path(scratch), env)
        elif args.mode == "cpu":
            require(sys.platform == "linux", "Windows での計測には windows を指定してください")
            profile(out, scratch, env, 2, [])
        else:
            if args.wine:
                require(args.dll is not None, "Wine には --dll が必要です")
                env["CARGO_BUILD_TARGET"] = "x86_64-pc-windows-gnu"
            else:
                require(sys.platform == "win32", "Windows x64 または Wine で実行してください")
            dll = args.dll or Path(env["SYSTEMROOT"]) / "System32" / native.DLL
            for opt in (2, 0):
                path = out / f"opt{opt}"
                path.mkdir()
                profile(path, scratch, env, opt, [args.wine] if args.wine else [], dll)
    write_json(out / "result.json", evaluate(args.mode, out))
    require(before == sources(), "計測中にソースツリーまたは比較元が変化した")
    write_json(out / "sha256.json", {"mode": args.mode, "sources": before, "files": records(out)})


if __name__ == "__main__":
    main()
