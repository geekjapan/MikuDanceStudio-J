"""実行環境を分け、元のソースから計測用コピーを作る。"""

import hashlib
import importlib.util
import json
import re
from pathlib import Path
import shutil
import struct
import subprocess
import sys

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
FIXTURES = ROOT / "tests/fixtures/rust"
ORACLE = HERE / "oracle"
SAMPLES = HERE.with_name("renderer-sample-readback")
MESH = Path("rust/crates/mds-accessory/src/mesh.rs")
CASES = ("floor-top", "floor-identity", "floor-affine", "cube", "frames")
IDENTITY = [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.]
AFFINE = [2., 0., 0., 0., 0., 3., 0., 0., 0., 0., 4., 0., .5, 2., -.25, 1.]
MATRICES = [IDENTITY, AFFINE, IDENTITY[:-1] + [3.]]
POINTS = [[-1., 0., -1.], [-1., 0., 1.], [1., 0., 1.], [1., 0., -1.], [1., 1., -1.]]
VERSION = "+1.95.0"

spec = importlib.util.spec_from_file_location("readback", SAMPLES / "run.py")
sample = importlib.util.module_from_spec(spec)
spec.loader.exec_module(sample)
require = sample.require


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def write_json(path, value):
    path.write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def records(directory):
    result = {}
    total = 0
    for p in sorted(directory.rglob("*")):
        require(not p.is_symlink(), f"証跡にリンクがある {p.name}")
        if p.is_dir() or p == directory / "sha256.json":
            continue
        require(p.is_file(), f"通常のファイルではない {p.name}")
        size = p.stat().st_size
        total += size
        require(size < 64 * 1024**2 and total < 512 * 1024**2, "証跡が大きすぎる")
        result[p.relative_to(directory).as_posix()] = sha(p)
    return result


def sources():
    paths = [ROOT / "rust", ROOT / "tools/oracle/fx", HERE, SAMPLES, FIXTURES]
    toon = ROOT / "res/assets/toon01.png"
    result = {toon.relative_to(ROOT).as_posix(): sha(toon)}
    for root in paths:
        for file in sorted(root.rglob("*")):
            if "target" in file.parts or "__pycache__" in file.parts or not file.is_file():
                continue
            if root == FIXTURES and file.parent not in (FIXTURES, FIXTURES / "golden2",
                                                         FIXTURES / "accessory", FIXTURES / "accessory/dump"):
                continue
            if root == HERE and (file.name.startswith("test_") or file.suffix == ".md"):
                continue
            if root == SAMPLES and file.name not in ("replay.rs", "observer.rs", "run.py"):
                continue
            result[file.relative_to(ROOT).as_posix()] = sha(file)
    return result


def source_copy(root):
    shutil.copytree(ROOT / "rust", root / "rust", ignore=shutil.ignore_patterns("target"))
    toon = Path("res/assets/toon01.png")
    (root / toon.parent).mkdir(parents=True)
    shutil.copyfile(ROOT / toon, root / toon)


def patch(root, path, edits):
    src = ROOT / path
    target = root / path
    require(src.read_bytes() == target.read_bytes(), f"コピーが原本と異なる {path}")
    text, _ = sample.insertions(src.read_text(encoding="utf-8"), edits)
    target.write_text(text, encoding="utf-8", newline="\n")


def command(out, name, args, env, expected=(0,), cwd=None):
    print(name, *args, flush=True)
    with (out / f"{name}.stdout").open("xb") as stdout, (out / f"{name}.stderr").open("xb") as stderr:
        result = subprocess.run(args, env=env, stdout=stdout, stderr=stderr, cwd=cwd, timeout=1800)
    write_json(out / f"{name}.json", {"argv": list(map(str, args)), "exit": result.returncode})
    if result.returncode not in expected:
        for suffix in ("stdout", "stderr"):
            print((out / f"{name}.{suffix}").read_bytes()[-2500:].decode("utf-8", errors="replace"))
        raise ValueError(f"{name} が終了コード {result.returncode} で停止")


def compile_test(root, out, env, package, target, flags):
    command(out, "build", ["cargo", VERSION, "test", "--manifest-path", root / "rust/Cargo.toml",
            "--locked", "--no-run", "--message-format=json", "-p", package, *flags], env)
    return executable(out, "build", target, True)


def executable(out, name, target, test):
    artifact = cargo_artifact(out, name, target, test)
    binary = Path(artifact["executable"])
    require(binary.is_file(), "実行ファイルが見つからない")
    write_json(out / (name + "-binary.json"), {"sha256": sha(binary), "opt_level": artifact["profile"]["opt_level"]})
    return binary


def cargo_artifact(out, name, target, test):
    rows = [sample.load_json(line) for line in (out / f"{name}.stdout").read_bytes().splitlines()]
    ends = [r for r in rows if r["reason"] == "build-finished"]
    require(len(ends) == 1 and rows[-1] is ends[0] and ends[0]["success"] is True, "Cargo が完了していない")
    binaries = [r for r in rows if r["reason"] == "compiler-artifact"
                and r["target"]["name"] == target and r["profile"]["test"] is test and r["executable"]]
    require(len(binaries) == 1 and binaries[0]["executable"] in binaries[0]["filenames"],
            "試験用の実行ファイルを特定できない")
    return binaries[0]


def receipt(directory, name, expected=0):
    record = sample.load_json((directory / f"{name}.json").read_bytes())
    require(type(record["exit"]) is int and record["exit"] == expected and record["argv"], f"{name} 終了コードが違う")
    return record["argv"]


def built(directory, target, opt, executable_name=None):
    test = target != "renderer_profile"
    name = "build" if test else "build-native"
    args = receipt(directory, name)
    require(args[:3] == ["cargo", VERSION, "test" if test else "build"] and "--locked" in args and
            "--release" in args and "--message-format=json" in args, "ビルド条件が違う")
    config = sample.load_json((directory / (name + "-binary.json")).read_bytes())
    artifact = cargo_artifact(directory, name, target, test)
    require(artifact["profile"]["opt_level"] == config["opt_level"] == str(opt), "最適化設定が違う")
    package, kind, src = {
        "mds_accessory": ("mds-accessory", "lib", "src/lib.rs"),
        "renderer_profile": ("fx", "bin", "src/bin/renderer_profile.rs"),
        "golden2": ("mds-render", "test", "tests/golden2.rs"),
    }[target]
    manifest = artifact["manifest_path"].replace("\\", "/")
    root, filename = manifest.rsplit("/", 1)
    require(filename == "Cargo.toml" and root.endswith("/" + package) and
            artifact["target"]["src_path"].replace("\\", "/") == root + "/" + src and
            artifact["target"]["kind"] == [kind], "ビルド対象のソースが違う")
    require(re.fullmatch("[0-9a-f]{64}", config["sha256"]), "実行ファイルの SHA-256 が不正")
    if executable_name:
        require(config["sha256"] == sha(directory / executable_name), "実行ファイルがビルド時と違う")
    return artifact["executable"]


def inputs():
    floor = (FIXTURES / "golden2/shadow_floor.x").read_bytes()
    data = {"floor-top.x": floor}
    for name, matrix in zip(CASES[1:3], MATRICES):
        values = ",".join(map(str, matrix))
        prefix = f"\nFrame Diagnostic {{\nFrameTransformMatrix {{\n{values};;\n}}\n".encode()
        data[name + ".x"] = floor[:16] + prefix + floor[16:] + b"\n}\n"
    for name in CASES[3:]:
        data[name + ".x"] = (FIXTURES / "accessory" / (name + ".x")).read_bytes()
    for name in ("shadow.txt", "mutant.txt"):
        data[name] = (ORACLE / name).read_bytes()
    data["transforms.bin"] = b"".join(struct.pack("<19f", *p, *m) for m in MATRICES for p in POINTS)
    data["operations.bin"] = b"".join(struct.pack("<19f", *POINTS[-1], *m) for m in MATRICES[::2])
    return data


def prepare_inputs(out):
    out.mkdir()
    for name, data in inputs().items():
        (out / name).write_bytes(data)


def profile_source(root, observed):
    attr = "" if observed else '#[expect(dead_code, reason = "対照側は途中の計測関数を呼ばない")]\n'
    edits = [("pub mod dump;\n", f"\n#[cfg(test)]\n{attr}mod replay;\n")]
    if observed:
        edits.extend([
            ("    let nodes = xfile::parse(data)?;", "\n    #[cfg(test)] replay::parsed(&nodes);"),
            ("        return Err(Error::NoMesh);\n    }\n", "    #[cfg(test)] replay::premerge(&containers);\n"),
            ("        mesh.attribute_table = attribute_table(&mesh.indices, &mesh.face_material);\n    }\n",
             "    #[cfg(test)] replay::merged(&mesh);\n"),
            ("fn transform_coord(p: [f32; 3], m: &Mat4) -> [f32; 3] {", "\n    #[cfg(test)] replay::begin_operation(p, m);"),
            ("    let r = (e + e) - w * (e * e);", "\n    #[cfg(test)] replay::intermediates(w, e, r);\n    let output ="),
            ("        (((x * m[2] + y * m[6]) + z * m[10]) + m[14]) * r,\n    ]",
             ";\n    #[cfg(test)] replay::finish_operation(output);\n    output"),
            ("    for c in containers {", "\n        #[cfg(test)] replay::merge_container();"),
            ("        for v in &c.vertices {", "\n            #[cfg(test)] replay::merge_source(&mesh.vertices, v, &c.transform);"),
            ("                texcoord: v.texcoord,\n            });",
             "\n            #[cfg(test)] replay::merge_destination(&mesh.vertices);"),
        ])
    patch(root, MESH, edits)
    dest = (root / MESH).with_suffix("") / "replay"
    dest.mkdir()
    shutil.copyfile(HERE / "profile.rs", dest / "mod.rs")
    for name in ("shadow.rs", "imports.rs"):
        shutil.copyfile(HERE / name, dest / name)
