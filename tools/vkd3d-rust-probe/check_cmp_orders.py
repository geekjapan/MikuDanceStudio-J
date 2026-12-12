"""GCC と Rust で CMP の順序を独立に指定し、双方の実行結果を比較する。"""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess

from check_cmp_sequencing import check_outcome, require_baseline
from check_port_cmp import variant
from check_stable_port import SOURCE, build, require, verify, verify_compiled_inputs
from cmp_input import SITE, reviewed_contract, rewrite, sha
from probe import run
from shader_matrix import compare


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
    fresh = out / "original.so"
    shutil.copyfile(library, fresh)
    spirv = source / SITE
    original = spirv.read_bytes()
    contract = reviewed_contract()
    inputs = verify(SOURCE)
    results = {}
    for order, mode in (("zero-first", "Rzero"), ("type-first", "Rtype")):
        target = out / mode
        root = out / ("src-" + mode)
        variant(root, mode, inputs)
        driver = build(root, target)
        if mode == "Rzero":
            verify_compiled_inputs(root, target)
        normalized = rewrite(original, contract, order)
        spirv.write_bytes(normalized)
        subprocess.run(["make", "libvkd3d-shader.la"], cwd=source, check=True, timeout=600)
        subprocess.run(["make", "install-libLTLIBRARIES", "lib_LTLIBRARIES=libvkd3d-shader.la"],
                       cwd=source, check=True, timeout=120)
        require(spirv.read_bytes() == normalized, "コンパイル後の入力に差分があります")
        paired = compare(driver, library, target, run)
        check_outcome(paired, target / "matrix", "Rzero", target / "matrix")
        baseline = target / "original"
        baseline.mkdir()
        against_original = compare(driver, fresh, baseline, run)
        outcome = check_outcome(against_original, baseline / "matrix", mode, target / "matrix")
        require_baseline(baseline / "matrix", out / "Rzero/original/matrix")
        results[order] = dict(outcome, source_sha256=sha(normalized),
                              library_sha256=sha(library.read_bytes()), paired=paired["status"])
    require(verify(SOURCE) == inputs, "配布ソースの変化")
    (out / "orders.json").write_text(json.dumps(results, indent=2))
    print(results)


if __name__ == "__main__":
    main()
