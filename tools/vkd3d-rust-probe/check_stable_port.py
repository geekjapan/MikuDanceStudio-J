"""配布した24単位のRustソースを安定版でビルドし、ネイティブ版と比較する。"""
import argparse
import hashlib
import os
from pathlib import Path
import shutil
import subprocess

from full_compiler import UNITS
from probe import run
import shader_matrix

HERE = Path(__file__).resolve().parent
SOURCE = HERE.parents[1] / "rust/ports/vkd3d-shader"


def require(ok, message):
    if not ok:
        raise ValueError(message)


def verify(root):
    records = (root / "SOURCE-SHA256SUMS").read_text().splitlines()
    expected = {}
    for line in records:
        digest, path = line.split("  ", 1)
        require(path not in expected and not Path(path).is_absolute()
                and ".." not in Path(path).parts, path)
        expected[path] = digest
    sources = {str(p.relative_to(root)) for p in root.rglob("*.rs")
               if "target" not in p.relative_to(root).parts}
    units = {p for p in sources if p.startswith("src/")}
    wanted = {"src/" + p[5:-2].replace(".", "_").replace("-", "_") + ".rs" for p in UNITS}
    require(len(units) == 24 and units == wanted, "翻訳単位が一致しません")
    require(sources == {p for p in expected if p.endswith(".rs")}, "Rust入力一覧が異なります")
    require({"Cargo.toml", "Cargo.lock", "lib.rs", "include/vkd3d_shader.map"} <= expected.keys(),
            "ビルド入力が不足しています")
    for path, digest in expected.items():
        file = root / path
        require(not file.is_symlink() and hashlib.sha256(file.read_bytes()).hexdigest() == digest, path)
    return expected


def build(root, out):
    env = dict(os.environ, CARGO_TARGET_DIR=str(out), CXX="false", CARGO_INCREMENTAL="0")
    for key in ("RUSTC_BOOTSTRAP", "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTC_WRAPPER",
                "RUSTC_WORKSPACE_WRAPPER", "RUSTC"):
        env.pop(key, None)
    subprocess.run(["cargo", "+1.95.0", "build", "--release", "--locked"],
                   env=env, cwd=root, check=True, timeout=300)
    archive = out / "release/libvkd3d_shader.a"
    driver = out / "driver"
    subprocess.run(["rustc", "+1.95.0", "--edition=2024", HERE / "shader_driver.rs",
                    "-C", "link-arg=" + str(archive), "-o", driver], env=env, check=True, timeout=120)
    deps = subprocess.check_output(["readelf", "-d", driver], text=True)
    require("libvkd3d" not in deps, "ネイティブ版に依存しています")
    library = out / "libvkd3d-shader.so.1"
    subprocess.run(["cc", "-shared", "-o", library, "-Wl,--whole-archive", archive,
                    "-Wl,--no-whole-archive", "-Wl,-z,defs",
                    "-Wl,--version-script=" + str(root / "include/vkd3d_shader.map"),
                    "-lpthread", "-lm", "-ldl"], check=True, timeout=120)
    symbols = subprocess.check_output(["nm", "-D", "--defined-only", library], text=True)
    exports = {line.split()[-1] for line in symbols.splitlines() if " T " in line}
    wanted = {s.strip()[:-1] + "@@VKD3D_1_0" for s in
              (root / "include/vkd3d_shader.map").read_text().splitlines()
              if s.strip().startswith("vkd3d_shader_")}
    require(len(wanted) == 23 and exports == wanted, "公開シンボルが異なります")
    return driver


def verify_compiled_inputs(root, target):
    verifier = target / "verify-port-inputs"
    subprocess.run(["rustc", "+1.95.0", "--edition=2024", "-O", HERE / "verify_port_inputs.rs",
                    "-o", verifier], check=True, timeout=120)
    subprocess.run([verifier, root, target], check=True, timeout=60)


def compare(driver, native, out, reverse):
    result = shader_matrix.compare(driver, native, out, run)
    checks = result["cases"] + result["negative_controls"]
    require(result["status"] == "success" and len(result["cases"]) == 48
            and len(result["negative_controls"]) == 2
            and len({c["name"] for c in checks}) == 50, "比較失敗")
    if reverse:
        directory = out / "matrix"
        for case in reversed(checks):
            key = case["name"]
            source = key.rsplit("-", 2)[0] if "-" in key else key
            for mode, library in (("rust", "-"), ("native", native)):
                original = directory / f"{key}.{mode}"
                replay = directory / f"{key}.{mode}.replay"
                args = [driver, directory / (source + ".hlsl"), case["profile"],
                        str(case["target"]), replay, library]
                if key == "missing_float_controls":
                    args.append("no-float-controls")
                subprocess.run(args, check=True, timeout=30)
                for suffix in ("", ".diagnostics", ".status"):
                    require(Path(str(original) + suffix).read_bytes()
                            == Path(str(replay) + suffix).read_bytes(), key + suffix)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("native", type=Path)
    parser.add_argument("out", type=Path)
    args = parser.parse_args()
    out = args.out.resolve()
    native = args.native.resolve(strict=True)
    require(not out.is_relative_to(SOURCE), "出力はクレート外を指定してください")
    out.mkdir(parents=True)
    inputs = verify(SOURCE)
    copy = out / "copy"
    for name in [*inputs, "SOURCE-SHA256SUMS"]:
        (copy / name).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(SOURCE / name, copy / name)
    for label, root in (("original", SOURCE), ("working", copy)):
        target = out / label
        require(verify(root) == inputs, label)
        driver = build(root, target)
        verify_compiled_inputs(root, target)
        require(verify(root) == inputs, label)
        compare(driver, native, target, label == "working")
        print(f"{label}: 24 units, 23 exports, 48 matches, 2 expected rejections")


if __name__ == "__main__":
    main()
