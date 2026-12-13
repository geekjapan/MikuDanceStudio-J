"""配布する Rust ソースと順序を変えた対照群で CMP の ID 割り当てを検査する。"""
import argparse
import json
import os
import shutil
import subprocess
from pathlib import Path

from check_cmp_sequencing import (CALL, RUST_PATH, check_outcome, instrument,
                                  require_baseline, verify_trace)
from check_stable_port import SOURCE, build, require, verify
from probe import run
from shader_matrix import compare

ZERO = "            let zero = spirv_compiler_get_constant_float_vector(compiler, 0.0, component_count);\n"
TYPE = "            let bool_type = spirv_get_type_id(compiler, vsir_data_type::VSIR_DATA_BOOL, component_count);\n"
SITE = ZERO + TYPE + """            condition_id = vkd3d_spirv_build_op_tr2(
                builder,
                &raw mut (*builder).function_stream,
                SpvOp_::SpvOpFOrdGreaterThanEqual,
                bool_type,
                condition_id,
                zero,
            );"""


def variant(root, mode, inputs):
    require(verify(SOURCE) == inputs, "入力一覧の変化")
    for name in [*inputs, "SOURCE-SHA256SUMS"]:
        (root / name).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(SOURCE / name, root / name)
    require(verify(root) == inputs, "コピーの不一致")
    path = root / RUST_PATH
    text = path.read_text()
    require(text.count(SITE) == 1, "CMP の変更箇所を一意に特定できません")
    replacement = {"Rzero": SITE, "R0": CALL, "Rtype": TYPE + ZERO + SITE[len(ZERO + TYPE):]}[mode]
    path.write_text(text.replace(SITE, replacement))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out", type=Path)
    args = parser.parse_args()
    out = args.out.resolve()
    out.mkdir(parents=True)
    native = out / "native"
    env = dict(os.environ, MDS_VKD3D_OUT=str(native), CC="gcc-13")
    subprocess.run(["bash", Path(__file__).resolve().parents[1] / "vkd3d/build.sh", "linux-native"],
                   env=env, check=True, timeout=900)
    source = native / "work-linux-native/vkd3d-2.1"
    library = native / "linux-native/lib/libvkd3d-shader.so.1"
    fresh = out / "fresh.so"
    shutil.copyfile(library, fresh)
    spirv = source / "libs/vkd3d-shader/spirv.c"
    spirv.write_bytes(instrument(spirv.read_bytes()))
    subprocess.run(["make", "libvkd3d-shader.la"], cwd=source, check=True, timeout=600)
    subprocess.run(["make", "install-libLTLIBRARIES", "lib_LTLIBRARIES=libvkd3d-shader.la"],
                   cwd=source, check=True, timeout=120)
    require(fresh.read_bytes() != library.read_bytes(), "観測用ライブラリが更新されていません")
    inputs = verify(SOURCE)
    baseline = out / "R0/matrix"
    outcomes = {}
    for mode in ("R0", "Rtype", "Rzero"):
        target = out / mode
        root = out / ("src-" + mode)
        variant(root, mode, inputs)
        driver = build(root, target)
        result = compare(driver, fresh, target, run)
        outcomes[mode] = check_outcome(result, target / "matrix", mode, baseline)
        require_baseline(target / "matrix", baseline)
        if mode == "R0":
            observer = out / "observer"
            observer.mkdir()

            def trace(command, log, **kwargs):
                if command[5] == str(library):
                    kwargs["env"] = dict(os.environ, MDS_CMP_TRACE=str(log.with_suffix(".trace")))
                return run(command, log, **kwargs)

            observed = compare(driver, library, observer, trace)
            check_outcome(observed, observer / "matrix", mode, baseline)
            require_baseline(observer / "matrix", baseline)
            traces = verify_trace(sorted((observer / "matrix").glob("*.trace")))
            (out / "observed.json").write_text(json.dumps(traces, indent=2))
    require(verify(SOURCE) == inputs, "配布ソースの変化")
    (out / "outcomes.json").write_text(json.dumps(outcomes, indent=2))
    print(outcomes)


if __name__ == "__main__":
    main()
