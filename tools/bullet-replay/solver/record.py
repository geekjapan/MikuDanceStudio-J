"""旧版の Linux x64 実測と過去の混合ソルバー記録から固定基準を作成する。"""

import argparse
import hashlib
from itertools import permutations
import json
import lzma
from pathlib import Path
import shutil
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from common import HERE, LOCAL, ROOT, TARGETS, file_sha, mixed_sources, require, save, sha
import schema

BASE = "83aa3e151c43129ee880976419a4492cdac4a73f"


CAPTURE_SOURCES = {
    "mixed-solver": "f42f937af19656b912504d6023410af373c7728a957ae4231262a39dd8d74e24",
    "persistent-solver": "b2da7796743882e542cf9465aee1b6fd2f4fdb87a726caaeb1df6558ea7ca382",
    "dispatcher": "36bf5da8761911c79b8723bb4158a487b2fb90306b3f1e6d40b30fa983b359fc",
    "world-objects": "7abf2bb5fdb1de7aa12dd029c8c4e492f443790807914fed0310f9c45c17d7c7",
    "world-motion": "ab037737858535781ade9807fd3ab632e5c35bc7d59c4d94e3c2c83a75b14845",
}


def verify_captures(captures, old_root):
    sources = {}
    for suite, digest in CAPTURE_SOURCES.items():
        folder = captures / suite
        report = json.loads((folder / "status.json").read_bytes())
        if suite == "mixed-solver":
            integrity = json.loads((folder / "integrity.json").read_bytes())
            require(report["status"] == "PASS_SOURCE_DEFINED_ARITHMETIC_OBSERVATION"
                    and integrity["status"] == "PASS", "混合ソルバーの実測が未完了")
        elif suite == "persistent-solver":
            require(report["status"] == "PASS_RAW_BIT_COMPARISON", "永続ソルバーの実測が未完了")
        else:
            require(report["status"] in ("PASS_FOCUSED_ONLY", "PASS_SAME_HOST_RAW_AND_MUTATIONS")
                    and report["integrity"] == "PASS", f"{suite} の実測が未完了")
        name = "source-sha256.json" if suite.endswith("-solver") else "source-start.json"
        before = json.loads((folder / name).read_bytes())
        actual = sha(json.dumps(before, separators=(",", ":"), sort_keys=True).encode())
        require(actual == digest, f"基点のソース記録と不一致 {suite}")
        for filename, expected in before.items():
            require(sources.setdefault(filename, expected) == expected, f"採取間でソースが不一致 {filename}")
    for name, digest in sources.items():
        require(file_sha(old_root / name) == digest, f"実測した旧ソースが不一致 {name}")


def read(path):
    return path.read_bytes().decode("ascii")


def capture(path):
    if path.is_file():
        return path.open("rb")
    return lzma.open(str(path) + ".xz", "rb")


def equal_files(folder, *names):
    data = read(folder / names[0])
    for name in names[1:]:
        require(data == read(folder / name), f"{folder.name} の観測前後が不一致 {name}")
    return data


def persistent_case(folder, label):
    incoming = equal_files(folder, f"{label}.input", f"{label}.original.input")
    state = equal_files(folder, f"{label}-original.stdout", f"{label}-observed.stdout")
    velocities = {}
    for row in state.splitlines():
        if row.startswith("state "):
            fields = row.split()
            key = fields[1], fields[2]
            require(key not in velocities and len(fields) == 11, f"{label} の速度 {row}")
            velocities[key] = "V " + " ".join(fields[1:3] + fields[5:])

    # C++ は物体 ID 順、Rust は入力順に出す。照合の前に旧版の行だけを入力順に並べる。
    steps = [[], []]
    group = None
    step = None
    observed = read(folder / f"{label}-observed.stderr")
    for row in observed.splitlines():
        if row.startswith("G "):
            require(group is None, f"{label} のグループ重複")
            group = row
        elif row.startswith("group step="):
            step = int(row.split()[1].split("=")[1])
            require(group and step in (0, 1), f"{label} のグループ順")
            steps[step].append(group)
            group = None
        elif row.startswith(("S ", "BPOOL ", "JROWS ")):
            steps[step].append(row)
    require(group is None and incoming.count("STEP ") == 2, f"{label} のステップ数")
    for step, chunk in enumerate(incoming.split("STEP ")[1:]):
        for row in chunk.splitlines():
            if row.startswith("B "):
                steps[step].append(velocities.pop((str(step), row.split()[1])))
    expected = "\n".join(steps[0] + steps[1]) + "\n"
    require(not velocities and expected == read(folder / f"{label}-rust.stdout"), f"{label} の再生不一致")
    return {"input": incoming, "stdout": expected}


def persistent(folder):
    orders = ["".join(order) for order in permutations("012")]
    labels = [f"k{kind}-o{order}-n{count}" for order in orders for count in (2, 1) for kind in range(3)]
    labels += [f"k{kind}-o{order}-n2{suffix}" for suffix in ("", "-scalar")
               for order in orders for kind in range(3, 7)]
    scenes = json.loads((folder / "status.json").read_bytes())["scenes"]
    require([s["scene"] for s in scenes if s["status"] == "BIT_EXACT"] == labels,
            "旧版の永続ソルバーの順序または照合結果が不一致")
    actual = {p.stem for p in folder.glob("k*.input") if not p.name.endswith(".original.input")}
    require(actual == set(labels), f"永続ソルバーのケース不足または重複 {actual ^ set(labels)}")
    return {name: persistent_case(folder, name) for name in labels}


def dispatcher(folder, directed):
    if directed:
        folder = folder / "mutations/omit-moved-owner-update"
        output = read(folder / "native.stdout")
        observer = read(folder / "native-observed.stderr")
    else:
        output = equal_files(folder, "native.stdout", "observed.stdout", "rust.stdout", "rust-observed.stdout")
        observer = read(folder / "observed.stderr")
    _, shared = schema.native_dispatch(observer)
    if not directed:
        require(shared and shared == read(folder / "rust-observed.stderr").splitlines(), "単体法の共有観測が不一致")
    return {"input": read(folder / "inputs.tsv"), "stdout": output, "observer": observer}


def world(folder):
    output = equal_files(folder, "native.stdout", "native-observed.stdout", "rust.stdout", "rust-observed.stdout")
    observer = equal_files(folder, "native-observed.stderr", "rust-observed.stderr")
    return {"stdout": output, "observer": observer}


def mixed_profiles(directory):
    drivers = {name: value for name, value in mixed_sources().items() if name.startswith("tools/")}
    profiles = {}
    for target, (host, count) in TARGETS.items():
        source = directory / f"{host}-run40426173732-current219.json"
        data = json.loads(source.read_bytes())
        old = data["measurement"]
        require(len(data["differences"]) == count and old["actual_run"] == 40426173732, f"旧記録が不明 {host}")
        require(f"host: {target}\n" in data["identity"]["rust-target.txt"], f"実行対象が不一致 {host}")
        codes = {k: v for k, v in data["producer_sources"].items() if k.startswith("rust/") and k.endswith(".rs")}
        for name, digest in drivers.items():
            if host == "windows":
                digest = sha((ROOT / name).read_bytes().replace(b"\n", b"\r\n"))
            codes[name] = digest
        profiles[target] = {
            "name": data["name"], "profile_sha256": file_sha(source),
            "recorded_commit": old["actual_checkout"], "artifact": old["actual_artifact"],
            "rust_sources": codes, "compiler": data["identity_raw"], "rustc": data["identity"]["rust-target.txt"],
            "captures": data["captures"], "pairs": data["differences"],
        }
    require(profiles[LOCAL]["rust_sources"] == mixed_sources(), "Linux の Rust 計算元が不一致")
    return profiles


def record(captures, old_root, output):
    output.mkdir(parents=True, exist_ok=True)
    require(not any(output.iterdir()), "作成先には空のフォルダーを指定してください")
    verify_captures(captures, old_root)
    folder = captures / "mixed-solver"
    profiles = mixed_profiles(old_root / "tools/bullet-rust-mixed-solver-check/profiles")
    for name, digest in profiles[LOCAL]["captures"].items():
        with capture(folder / name) as stream:
            actual = hashlib.file_digest(stream, "sha256").hexdigest()
        require(actual == digest, f"Linux x64 の混合記録が不一致 {name}")
    files = {"mixed": {
        "input": read(folder / "inputs.tsv"), "stdout": read(folder / "native.tsv"),
        "profiles": profiles, "coverage": json.loads((folder / "coverage.json").read_bytes()),
    }}
    files["persistent"] = persistent(captures / "persistent-solver")
    files["dispatcher"] = dispatcher(captures / "dispatcher", False)
    files["swap"] = dispatcher(captures / "dispatcher", True)
    for name in ("objects", "motion"):
        files[name] = world(captures / f"world-{name}")
    records = output / "cases.json.xz"
    trace = output / "mixed.trace.xz"
    with lzma.open(records, "wb", preset=1) as stream:
        stream.write(json.dumps(files, separators=(",", ":")).encode())
    with lzma.open(trace, "wb", preset=1) as dst, capture(folder / "native.trace") as src:
        shutil.copyfileobj(src, dst, 1 << 20)
    save(output / "index.json", {
        "commit": BASE, "host": LOCAL, "compiler": read(folder / "compiler.txt"),
        "source_manifests": CAPTURE_SOURCES,
        "mutations_sha256": file_sha(HERE / "recipes.json"),
        "mixed_source_updates": {},
        "rustc": read(folder / "rust-target.txt"), "macros": read(folder / "effective-profile.txt"),
        "files": {path.name: file_sha(path) for path in (records, trace)},
        "traces": {key: {"sha256": sha(value["stdout"].encode()), "lines": len(value["stdout"].splitlines())}
                   for key, value in files.items() if key != "persistent"},
        "persistent": {"cases": len(files["persistent"]),
                       "groups": sum(r["stdout"].count("G ") for r in files["persistent"].values())},
    })


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--captures", type=Path, required=True)
    parser.add_argument("--old-root", type=Path, required=True)
    parser.add_argument("--out-dir", type=Path, required=True)
    args = parser.parse_args()
    record(args.captures, args.old_root, args.out_dir)
