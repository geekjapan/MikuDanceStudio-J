"""golden2 の全呼び出しを計測用コピーで再生する。"""

from pathlib import PurePath
import re
import shutil
import struct
import sys

from common import (FIXTURES, HERE, ORACLE, ROOT, SAMPLES, VERSION, built, command, compile_test,
                    patch, receipt, require, sample, source_copy)

# Fixed-size capture excludes the separate variable-size outline controls, which
# still run in the regular golden2 suite.
FLAGS = [*sample.FLAGS, "--skip", "outline_coverage_controls"]
FILTERED = 1
GATES = ["selfshadow-0", "selfshadow-30", "selfshadow4096-0", "selfshadow4096-30",
         "groundshadow-0", "groundshadow-30", "accessory-0", "accessory-30",
         "skin-0", "skin-30", "background-0", "perspective-0", "perspective-30"]
OFFSETS = [(1, -3), (-1, 3), (5, 1), (-3, -5), (-5, 5), (-7, -1), (3, 7), (7, -7)]
CONTRACT = {
    "dimensions": (640, 360),
    "gates": {stem.replace("-", "_"): stem for stem in GATES},
    "calls": {**{stem.replace("-", "_"): 1 for stem in GATES},
              "grid_lines": 11, "selfshadow_0_map_4096": 2, "shadow_map_display_draws_the_map_in_gray": 4,
              "the_cube_adds_to_the_background_only_while_enabled": 4},
    "pixel": [sample.fbits(.5)] * 2,
    "offsets": [[sample.fbits(x / 16) for x in pair] for pair in OFFSETS],
}

OUTPUT = '''
    thread_local! { static NEXT: std::cell::Cell<u32> = const { std::cell::Cell::new(0) }; }
    let ordinal = NEXT.with(|i| { let next = i.get(); i.set(next + 1); next });
    let name = std::thread::current().name().unwrap().to_owned();
    let root = PathBuf::from(std::env::var_os("MDS_REPLAY_FRAMES").unwrap());
    std::fs::write(root.join(format!("{name}-{ordinal}.rgba")), &px).unwrap();
'''

SCENE = '''
    if std::thread::current().name() == Some("selfshadow_30") {
        eprintln!("RR scene [{}, {}, {}, {}]", frame, pmm.models.len(), pmm.accessories.len(), SAMPLES_8X.len());
        for m in &pmm.models {
            eprintln!("RR model_slot [{}, {}, {}, {:?}]", m.slot, m.selection.load_complete, m.toon, m.path.text);
        }
        for a in &pmm.accessories {
            eprintln!("RR accessory_slot [{}, {}, {}, {}, {:?}]", a.slot, a.state.opacity_visible, a.state.shadow, a.state.additive, a.path.text);
        }
    }
'''


SCALE = """
    let mut states = states;
    if std::env::var("MDS_REPLAY_VARIANT").as_deref() == Ok("scale") {
        let (state, world) = &mut states[0];
        state.scale *= 2.;
        *world = mds_accessory::transform::world_matrix(state, None).0;
    }
"""

WINDING = """
            let mut acc = acc;
            if std::env::var("MDS_REPLAY_VARIANT").as_deref() == Ok("winding") {
                acc.indices.swap(0, 1);
            }
"""


def observer(root, observed):
    source_copy(root)
    dest = root / "tests/fixtures/rust"
    for name in ("golden2", "accessory"):
        shutil.copytree(FIXTURES / name, dest / name)
    for source in FIXTURES.glob("*"):
        if source.is_file():
            shutil.copyfile(source, dest / source.name)
    patch(root, sample.COMMON, sample.COMMON_CHANGES)
    edits = [("        &stage,\n    )\n    .unwrap();\n", OUTPUT)]
    if observed:
        edits.extend([
            ("        physics.step().unwrap();\n",
             '        if std::thread::current().name() == Some("selfshadow_30") { eprintln!("RR step 1"); }\n'),
            ("    let physics = stepped(pmm, frame);\n", SCENE),
            ("            let acc = mds_accessory::load_x(&scene_file(&a.path.text).unwrap()).unwrap();\n", WINDING),
            ("        .map(|a| scene::accessory_at(a, frame, &physics.scene.models).unwrap())\n        .collect();\n", SCALE),
        ])
    patch(root, sample.GOLDEN, edits)
    if not observed:
        return
    text = (ROOT / sample.RENDERER).read_text(encoding="utf-8")
    guard = "        if projected.is_none() && self_shadow_map(stage).is_some() {\n"
    require(text.count(guard) == 1, "標準シャドウマップを生成する分岐を確認してください")
    shadow = text.index(guard)
    scope = text[shadow:text.index("        {\n            let mut pass = encoder.begin_render_pass", shadow)]
    require(scope.count("pass.draw") == 1 and "pass.set_pipeline(&pipelines.shadow);" in scope,
            "シャドウマップの描画箇所が変化した")
    pipeline = text[text.index('label: Some("vs_shadow")'):text.index("format: SHADOW_FORMAT,", text.index('label: Some("vs_shadow")'))]
    require("primitive: Default::default()," in pipeline, "カリング設定を再確認してください")
    draw = scope.index("                        pass.draw_indexed(")
    additions = [
        (anchor, code + (
            "        assert!(linear, \"renderer replay expects linear-light accumulation\");\n"
            "        capture.enable_accumulation()?;\n" if "Capture::begin" in code else ""
        ))
        for anchor, code in sample.RENDERER_CHANGES
    ]
    additions.extend([
        ("                let mut body_sample = Vec::new();\n",
         "                if outline.is_none() { capture.accumulation(None)?; }\n"),
        ("            for sample in body_samples {\n",
         "                capture.accumulation(Some(&sample))?;\n"),
    ])
    additions.extend([
        ("use std::collections::HashMap;\n", "mod draws;\n"),
        ("            p.alpha = skin.materials.iter().map(|m| diffuse(m)[3]).collect();\n",
         "            draws::posed(frame, mesh, &skin.materials);\n"),
        ("            self.queue.write_buffer(&p.vertices, 0, &bytes(&body));\n            p.alpha.clear();\n",
         "            draws::upload(a, &body);\n"),
        ("        self.queue.write_buffer(&index_buf, 0, &index_data);\n        let mut uploaded = HashMap::new();\n",
         "        let prepared: &Vec<(u32, u32)> = &ranges;\n        draws::prepare(&index_data, prepared);\n"),
        (scope[:draw], "                        draws::draw(index, mesh, m);\n"),
        (guard, "            draws::begin(self, frame, stage, shift, samples);\n"),
    ])
    patch(root, sample.RENDERER, additions)
    module = root / sample.MODULE
    module.parent.mkdir(exist_ok=True)
    shutil.copyfile(SAMPLES / "observer.rs", module)
    shutil.copyfile(HERE / "draws.rs", module.with_name("draws.rs"))


def acquire(out, tmp, env):
    require(sys.platform == "linux", "GPU 計測には Linux の flock と Vulkan が必要です")
    (out / "points.txt").write_text(sample.point_text(), encoding="ascii")
    (out / "samples").mkdir()
    for mode in ("control", "observed"):
        work = tmp / mode
        directory = out / mode
        (directory / "frames").mkdir(parents=True)
        (directory / "png").mkdir()
        observer(work, mode == "observed")
        run_env = dict(env, MDS_RENDER_PNG_DIR=str(directory / "png"), MDS_REPLAY_FRAMES=str(directory / "frames"),
                       MDS_SAMPLE_READBACK_DIR=str(out / "samples"), MDS_SAMPLE_POINTS=str(out / "points.txt"),
                       WGPU_BACKEND="vulkan")
        run_env.pop("MDS_REPLAY_VARIANT", None)
        binary = compile_test(work, directory, run_env, "mds-render", "golden2", ["--test", "golden2", "--release"])
        command(directory, "golden2", [binary, *FLAGS], run_env)
    for variant in ("scale", "winding"):
        directory = out / variant
        for folder in ("frames", "png", "samples"):
            (directory / folder).mkdir(parents=True)
        variant_env = dict(run_env, MDS_REPLAY_VARIANT=variant, MDS_RENDER_PNG_DIR=str(directory / "png"),
                           MDS_REPLAY_FRAMES=str(directory / "frames"), MDS_SAMPLE_READBACK_DIR=str(directory / "samples"))
        command(directory, "golden2", [binary, *FLAGS, "--exact", "selfshadow_30"], variant_env,
                expected=(0, 101))
    binary = tmp / "replay"
    command(out, "compile-replay", ["rustc", VERSION, "--edition=2021", "-O", SAMPLES / "replay.rs", "-o", binary], env)
    command(out, "self-check", [binary, "--self-check"], env)
    for variant in ("scale", "winding"):
        directory = out / variant
        command(directory, "replay", [binary, "--accumulation", directory / "samples/selfshadow_30-0", directory / "replay.rgba"], env)
    replay = out / "replay"
    replay.mkdir()
    for case, count in CONTRACT["calls"].items():
        for i in range(count):
            name = f"{case}-{i}"
            dest = CONTRACT["gates"].get(case, name) + ".rgba"
            command(replay, name, [binary, "--accumulation", out / "samples" / name, replay / dest], env)


def read_trace(log):
    return [(tag, sample.load_json(value)) for line in log.splitlines() if line.startswith("RR ")
            for _, tag, value in [line.split(" ", 2)]]


def shadow_device_calls(candidates, trace):
    # 旧版の候補記録は MME に渡す前。床の状態を保存した後の実描画を別に検査する。
    require(len(candidates) == 3 and candidates[0] == ["A", "0", "0", "0", "0", "0"],
            "床の描画候補が変化した")
    expected = ["SetIndices", "Capture"]
    for slot, row in enumerate(candidates[1:]):
        require(row[:3] == ["M", str(slot), "0"] and len(row) == 6, "モデルの順序が違う")
        start, count, cull = map(int, row[3:])
        require(count % 3 == 0, "インデックス数が三角形に対応しない")
        expected.extend([f"CullMode {cull}", "SetIndices",
                         f"DrawIndexedPrimitive 4 0 0 16 {start} {count // 3}"])
    require(trace == expected, "旧版の実描画と候補が対応しない")
    return candidates[1:]


def draw_report(log, variant="canonical"):
    expected = sample.load_json((ORACLE / "geometry.json").read_text(encoding="utf-8"))
    state = expected["state"]
    if variant == "scale":
        state[9] = sample.fbits(0.8)
    geometry = expected[variant]
    indices = geometry["indices"]
    prepared = list(struct.pack("<6I", *indices))
    rows = iter(read_trace(log))

    def take(name):
        tag, data = next(rows, (None, None))
        require(tag == name, f"記録の順序または件数が違う {name}, {tag}")
        return data

    def check(name, value):
        actual = take(name)
        require(actual == value, f"{name} が違う {actual} / {value}")

    for _ in range(30):
        check("step", 1)
    check("scene", [30, 2, 1, 8])
    check("model_slot", [0, 1, 1, "chain8.pmx"])
    check("model_slot", [1, 1, 1, "chain8.pmd"])
    check("accessory_slot", [0, 1, 1, 0, ".\\shadow_floor.x"])
    one = sample.fbits(1.)
    check("posed", [0, 0, one, one])
    check("posed", [1, 0, one, 0])
    check("prepared", prepared)
    check("range", [0, 6])
    check("state", state)
    check("world", geometry["world"])
    upload = take("upload")
    require(len(upload) == len(geometry["upload"]) == 32, "床の頂点数が違う")
    differences = []
    for i, (native, rust) in enumerate(zip(geometry["upload"], upload)):
        if i % 8 >= 6:
            continue
        if native != rust:
            differences.append([i // 8, i % 8, native, rust])
    for old in expected["vertices"]:
        actual = take("vertex")
        require(actual == [old[0] - 1, *old[1:2], old[2] - 1, *old[3:]], "床の座標・法線が変化した")
    check("indices", indices)
    check("attributes", expected["attributes"])
    for row in expected["table"]:
        check("table", row)
    check("material", expected["material"])

    lines = (ORACLE / "shadow.txt").read_text(encoding="ascii").split("\n\n")[0].splitlines()
    old_calls = [line.split()[2:] for line in lines if line.startswith("CALL ")]
    device_trace = (ORACLE / "shadow-device.txt").read_text(encoding="ascii").splitlines()
    submitted = shadow_device_calls(old_calls, device_trace)
    calls = []
    for x, y in OFFSETS:
        check("encode", [sample.fbits(.5 - x / 16), sample.fbits(.5 - y / 16), 1])
        check("model", [0, 0, 0, 42, 30, one])
        check("model", [1, 0, 0, 42, 30, one])
        check("accessory", [0, 0, one, one])
        draws = [["M", *map(str, take("draw"))] for _ in range(2)]
        require(submitted == draws, "描画順・範囲・カリングが変化した")
        calls.append(draws)
    require(next(rows, None) is None, "余分な描画記録")
    require(differences == [[i // 8, i % 8, bits, bits - 1] for i, bits in enumerate(geometry["upload"])
                            if i % 8 in (0, 2)], "床のアップロードの差が従来と異なる")
    return {"old_calls": old_calls, "device_draws": submitted, "observed_calls": calls,
            "captured": old_calls[0],
            "upload_differences": differences, "uninitialized": "UV"}


def golden_results(stdout, stderr):
    require(not re.search("SKIP|validation error|wgpu error", stderr + stdout, re.I), "GPU が実行されていない")
    outcomes = re.findall(r"^test (\w+) \.\.\. (ok|FAILED)$", stdout, re.M)
    expected = dict.fromkeys(CONTRACT["calls"], "ok")
    require(len(outcomes) == len(expected) and dict(outcomes) == expected, "golden2 の結果が変化した")
    summary = re.findall(r"^test result: (.+)$", stdout, re.M)
    require(len(summary) == 1 and re.fullmatch(
        rf"ok\. {len(expected)} passed; 0 failed; 0 ignored; 0 measured; "
        rf"{FILTERED} filtered out; finished in [0-9]+\.[0-9]{{2}}s", summary[0]), "golden2 が未完了")
    return expected


def golden_log(directory):
    binary = built(directory, "golden2", 3)
    require(receipt(directory, "golden2") == [binary, *FLAGS], "golden2 の実行条件が違う")
    stdout = (directory / "golden2.stdout").read_text(encoding="utf-8")
    stderr = (directory / "golden2.stderr").read_text(encoding="utf-8")
    expected = golden_results(stdout, stderr)
    adapters = re.findall(r"^SAMPLE_ADAPTER (.+)\|(\w+)$", stderr, re.M)
    require(len(adapters) == len(expected) and {test for _, test in adapters} == expected.keys(),
            "実行に使った GPU が不明")
    devices = {name for name, _ in adapters}
    require(len(devices) == 1 and next(iter(devices)).endswith("|Vulkan"), "Vulkan の同一 GPU で実行してください")
    return devices.pop(), stderr


def variant_report(directory, device):
    stdout = (directory / "golden2.stdout").read_text(encoding="utf-8")
    stderr = (directory / "golden2.stderr").read_text(encoding="utf-8")
    require(re.findall(r"^SAMPLE_ADAPTER (.+)\|selfshadow_30$", stderr, re.M) == [device],
            "床の変形時の GPU が違う")
    require(len(re.findall(r"^test selfshadow_30 \.\.\. (ok|FAILED)$", stdout, re.M)) == 1 and
            re.findall(r"(\d+) filtered out;", stdout) == [str(len(CONTRACT["calls"]) - 1 + FILTERED)] and
            "SKIP" not in stdout + stderr, "床の変形が未実行")
    expected = 101 if "... FAILED" in stdout else 0
    args = receipt(directory, "golden2", expected)
    binary = receipt(directory.parent / "observed", "golden2")[0]
    require(args == [binary, *FLAGS, "--exact", "selfshadow_30"], "床の検査対象が違う")
    call = directory / "samples/selfshadow_30-0"
    check_replay_receipt(directory, "replay", call, directory / "replay.rgba")
    row = sample.capture_call(call, CONTRACT, accumulation=True)
    result = (directory / "replay.stdout").read_text(encoding="ascii").strip()
    require(result == f'REPLAY_OK selfshadow_30 0 640 360 {len(row["points"])}', "床の再計算が未完了")
    frame = (directory / "frames/selfshadow_30-0.rgba").read_bytes()
    png = sample.read_png(directory / "png/selfshadow-30.png")
    require(frame == bytes(v for pixel in png for v in pixel), "床の PNG と描画結果が違う")
    require(row["test"] == "selfshadow_30" and row["ordinal"] == 0 and
            len(frame) == 640 * 360 * 4 and frame == (directory / "replay.rgba").read_bytes(),
            f"床の変形の再計算が違う {directory.name}")
    return draw_report(stderr, directory.name)


def check_replay_receipt(directory, name, call, output):
    args = receipt(directory, name)
    # Paths name the original capture directory even when evidence is moved.
    require(len(args) == 4 and args[1] == "--accumulation" and
            PurePath(args[2]).parts[-3:] == call.parts[-3:] and
            PurePath(args[3]).parts[-2:] == output.parts[-2:],
            "積算入力の再生条件が違う")


def verify(out):
    receipt(out, "compile-replay")
    receipt(out, "self-check")
    require((out / "points.txt").read_text(encoding="ascii") == sample.point_text(), "指定した計測点が違う")
    control = out / "control"
    observed = out / "observed"
    device, before = golden_log(control)
    other, after = golden_log(observed)
    require(device == other and not read_trace(before), "対照実験の GPU または計測条件が違う")
    expected = {f"{test}-{i}" for test, count in CONTRACT["calls"].items() for i in range(count)}
    for path in (control / "frames", observed / "frames"):
        require({p.name for p in path.iterdir()} == {x + ".rgba" for x in expected}, "全フレームを取得できない")
    require({p.name for p in (out / "samples").iterdir()} == expected, "呼び出しの不足または重複")
    require((out / "self-check.stdout").read_text().strip() == "REPLAY_SELF_CHECK_OK", "再計算器の自己検査")
    rows = {}
    for name in sorted(expected):
        call = out / "samples" / name
        row = sample.capture_call(call, CONTRACT, accumulation=True)
        suffix = CONTRACT["gates"].get(row["test"], name) + ".rgba"
        check_replay_receipt(out / "replay", name, call, out / "replay" / suffix)
        rows[name] = row
        test, ordinal = row["test"], row["ordinal"]
        result = (out / "replay" / (name + ".stdout")).read_text(encoding="ascii").strip()
        require(result == f'REPLAY_OK {test} {ordinal} 640 360 {len(row["points"])}', "再計算の完了記録")
        a, b = [(p / "frames" / (name + ".rgba")).read_bytes() for p in (control, observed)]
        replay = (out / "replay" / (CONTRACT["gates"].get(test, name) + ".rgba")).read_bytes()
        require(len(a) == 640 * 360 * 4 and a == b == replay, f"計測または再計算で RGBA が変化した {name}")
    require(len({tuple(row["lut"]) for row in rows.values()}) == 1, "色変換テーブルが呼び出しごとに変化した")
    variants = {v: variant_report(out / v, device) for v in ("scale", "winding")}
    images = sample.image_analysis(control / "png", observed / "png", FIXTURES / "golden2", CONTRACT,
                                   [before, after], out / "samples", rows, out / "replay", failures=set())
    return {"device": device, "calls": len(rows), "samples": sum(len(r["samples"]) for r in rows.values()),
            "images": images, "shadow": draw_report(after), "variants": variants}
