//! The conversion to and from glTF, VRM and BVH.

use super::ac10::program;
use super::{extras, one_model, Case, Elsewhere, Scratch};
use mds_agent::rpc::Verb;
use mds_app::agent::Session;
use mds_formats::path::Access;
use mds_formats::pmx::Pmx;
use mds_formats::text::PmxText;
use mds_formats::vmd::Vmd;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, Instant};

pub const ELSEWHERE: &[Elsewhere] = &[];

pub const CASES: &[Case] = &[Case {
    verb: Verb::Export,
    args: r#"{"op":"interop.convert","input":"{dir}/morph4.pmx","output":"{dir}/m.glb"}"#,
    check: |out| {
        assert_eq!(
            (&out["state"], &out["total"]),
            (&json!("done"), &json!(100))
        );
        assert!(Path::new(out["written"][0].as_str().unwrap()).exists());
        assert_eq!(out["stats"]["frames"], 0, "{out}");
        let codes = codes(out);
        assert!(codes.contains(&"SDEF") && codes.contains(&"MODEL_SIMPLIFIED"));
    },
    ..Case::EDIT
}];

fn codes(out: &Value) -> Vec<&str> {
    let warnings = out["warnings"].as_array().unwrap().iter();
    warnings.map(|w| w["code"].as_str().unwrap()).collect()
}

fn png(path: &Path, depth: png::BitDepth, sample: &[u8]) {
    let mut encoder = png::Encoder::new(std::fs::File::create(path).unwrap(), 2, 2);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(depth);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&sample.repeat(4 * 3)).unwrap();
}

fn text(text: &str) -> PmxText {
    PmxText {
        raw: text.encode_utf16().flat_map(u16::to_le_bytes).collect(),
        text: text.into(),
    }
}

/// A model with its picture and a morph, and a motion for it. One camera of the motion is
/// orthographic, which glTF does not take, so it has none.
fn assets(name: &str) -> Scratch {
    let scratch = Scratch::new(name, &["chain8.pmx", "morph4.pmx", "swing600.vmd"]);
    png(&scratch.0.join("chain.png"), png::BitDepth::Eight, &[90]);
    let motion = scratch.0.join("swing600.vmd");
    let mut vmd = Vmd::read(&std::fs::read(&motion).unwrap()).unwrap();
    vmd.cameras = Some(Vec::new());
    std::fs::write(motion, vmd.write().unwrap()).unwrap();
    // The bones that a VRM needs, with the place of the parent of each.
    let mut person = Pmx::read(&std::fs::read(scratch.0.join("morph4.pmx")).unwrap()).unwrap();
    let first = person.bones.len();
    for (i, bone) in person.bones.iter_mut().enumerate() {
        bone.name = text(&format!("rest{i}"));
    }
    #[rustfmt::skip]
    let bones = [
        ("hips", 0), ("spine", 0), ("head", 1), ("leftUpperLeg", 0), ("leftLowerLeg", 3),
        ("leftFoot", 4), ("rightUpperLeg", 0), ("rightLowerLeg", 6), ("rightFoot", 7),
        ("leftUpperArm", 1), ("leftLowerArm", 9), ("leftHand", 10), ("rightUpperArm", 1),
        ("rightLowerArm", 12), ("rightHand", 13),
    ];
    for (i, (name, parent)) in bones.into_iter().enumerate() {
        let mut bone = person.bones[0].clone();
        bone.name = text(name);
        bone.parent = if i == 0 { -1 } else { (first + parent) as i32 };
        person.bones.push(bone);
    }
    std::fs::write(scratch.0.join("person.pmx"), person.write().unwrap()).unwrap();
    one_model(&scratch);
    scratch
}

fn session(scratch: &Scratch, project: Option<&str>) -> Session {
    let project = project.map(|name| scratch.0.join(name));
    Session::open(project.as_deref(), Access::within([&scratch.0]).unwrap())
}

/// `args`, where a name that starts with `@` is of a file of `scratch`.
fn placed(scratch: &Scratch, args: &Value) -> Value {
    match args {
        Value::String(name) => match name.strip_prefix('@') {
            Some(name) => json!(scratch.0.join(name)),
            None => args.clone(),
        },
        Value::Object(fields) => {
            let fields = fields.iter();
            fields
                .map(|(key, v)| (key.clone(), placed(scratch, v)))
                .collect()
        }
        _ => args.clone(),
    }
}

fn begin(session: &mut Session, scratch: &Scratch, args: &Value) -> Value {
    let mut op = placed(scratch, args);
    op["op"] = json!("interop.convert");
    session.call(Verb::Export, &json!({ "ops": [op] }))
}

/// The result of a conversion, at the end of its job.
fn convert(session: &mut Session, scratch: &Scratch, args: &Value) -> Result<Value, Value> {
    let answer = begin(session, scratch, args);
    if answer["ok"] != true {
        return Err(answer["errors"][0].clone());
    }
    let mut result = answer["results"][0].clone();
    while result["state"] == "running" {
        let job = session.call(Verb::Job, &json!({ "wait_s": 25 }));
        if job.get("error").is_some() {
            return Err(job["error"].clone());
        }
        if job["state"] != "running" {
            result = job["result"].clone();
        }
    }
    Ok(result)
}

/// The names in the folder.
fn names(scratch: &Scratch) -> BTreeSet<String> {
    let files = std::fs::read_dir(&scratch.0).unwrap();
    files
        .map(|file| file.unwrap().file_name().into_string().unwrap())
        .collect()
}

#[test]
fn a_model_comes_back_from_glb_as_it_was() {
    let scratch = assets("round-trip");
    let mut session = session(&scratch, None);
    for name in ["chain8", "morph4"] {
        let (pmx, glb, back) = (
            format!("@{name}.pmx"),
            format!("@{name}.glb"),
            format!("@{name}-back.pmx"),
        );
        let there = json!({ "input": pmx, "output": glb });
        convert(&mut session, &scratch, &there).unwrap();
        let args = json!({ "input": glb, "output": back, "original": pmx });
        let out = convert(&mut session, &scratch, &args).unwrap();
        let read = |name: &str| std::fs::read(scratch.0.join(&name[1..])).unwrap();
        assert_eq!(read(&back), read(&pmx), "{out}");
        assert_eq!(out["written"], json!([scratch.0.join(&back[1..])]));
    }
}

/// Every option of `--interop` has an argument, and the files are the same to the byte.
#[test]
fn it_writes_what_the_command_line_writes() {
    let scratch = assets("options");
    let project = Pmx::read(&std::fs::read(scratch.0.join("chain8.pmx")).unwrap()).unwrap();
    // Three frames that stand still, as the recorder writes them.
    let (mut names, mut timed) = (String::new(), Vec::<f32>::new());
    for (i, bone) in project.bones.iter().enumerate() {
        names += &format!("B\t{i}\t{}\r\n", bone.name.text);
    }
    for (i, morph) in project.morphs.iter().enumerate() {
        names += &format!("M\t{i}\t{}\r\n", morph.name.text);
    }
    for frame in 0..3 {
        let time = frame as f32 / 30.0;
        timed.extend([time, time, frame as f32, 4.0]);
        for bone in &project.bones {
            timed.extend([1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0.]);
            timed.extend(bone.position);
            timed.push(1.);
        }
        timed.extend(project.morphs.iter().map(|_| 0f32));
    }
    let names = encoding_rs::SHIFT_JIS.encode(&names).0.into_owned();
    std::fs::write(scratch.0.join("r.names"), names).unwrap();
    let timed: Vec<u8> = timed.iter().flat_map(|v| v.to_le_bytes()).collect();
    std::fs::write(scratch.0.join("r.timed"), timed).unwrap();

    let mut session = session(&scratch, None);
    // The second animation of this one has less than the first.
    let args = json!({ "input": "@chain8.pmx", "output": "@two.gltf", "motion": "@swing600.vmd" });
    convert(&mut session, &scratch, &args).unwrap();
    let two = scratch.0.join("two.gltf");
    let mut gltf: Value = serde_json::from_slice(&std::fs::read(&two).unwrap()).unwrap();
    let mut second = gltf["animations"][0].clone();
    second["channels"].as_array_mut().unwrap().truncate(2);
    gltf["animations"].as_array_mut().unwrap().push(second);
    std::fs::write(two, gltf.to_string()).unwrap();

    let mut used = BTreeSet::new();
    // The options, the arguments, and what they write, which the later lines read.
    let table = [
        (
            "chain8.pmx %.glb --motion swing600.vmd --scale 0.1",
            json!({ "input": "@chain8.pmx", "motion": "@swing600.vmd", "scale": 0.1 }),
            "motion.glb",
        ),
        (
            "swing600.vmd %.bvh --model chain8.pmx",
            json!({ "input": "@swing600.vmd", "model": "@chain8.pmx" }),
            "motion.bvh",
        ),
        (
            "chain8.pmx %.glb --bake one.pmm --end 60 --settle-steps 30",
            json!({ "input": "@chain8.pmx",
                "bake": { "project": "@one.pmm", "end": 60, "settle_steps": 30 } }),
            "baked.glb",
        ),
        (
            "chain8.pmx %.glb --bake one.pmm --end 2 --recording r.timed",
            json!({ "input": "@chain8.pmx",
                "bake": { "project": "@one.pmm", "end": 2, "recording": "@r.timed" } }),
            "recorded.glb",
        ),
        (
            "person.pmx %.vrm --author me",
            json!({ "input": "@person.pmx", "author": "me" }),
            "model.vrm",
        ),
        (
            "motion.glb %.pmx --original chain8.pmx --rig fk --scale 0.1",
            json!({ "input": "@motion.glb", "original": "@chain8.pmx", "rig": "fk", "scale": 0.1 }),
            "fk.pmx",
        ),
        (
            "motion.glb %.pmx --scale 0.1 --png-depth 8",
            json!({ "input": "@motion.glb", "scale": 0.1, "png_depth": 8 }),
            "new.pmx",
        ),
        (
            "motion.glb %.vmd --original swing600.vmd --scale 0.1",
            json!({ "input": "@motion.glb", "original": "@swing600.vmd", "scale": 0.1 }),
            "same.vmd",
        ),
        (
            "two.gltf %.vmd --clip 1",
            json!({ "input": "@two.gltf", "clip": 1 }),
            "second.vmd",
        ),
        (
            "motion.glb %.vmd --scale 0.1 --frames 5-200 --tracks model --position-mm 5 --rotation-deg 5",
            json!({ "input": "@motion.glb", "scale": 0.1, "frames": { "from": 5, "to": 200 },
                "tracks": "model", "reduce": { "tolerance": { "position_mm": 5, "rotation_deg": 5 } } }),
            "part.vmd",
        ),
        (
            "baked.glb %.vmd --tracks camera",
            json!({ "input": "@baked.glb", "tracks": "camera" }),
            "camera.vmd",
        ),
        (
            "motion.glb %.vmd --scale 0.1 --bone-keys 600 --position-mm 5 --rotation-deg 5 --keep-frames 9-12 --joint-mm 5 --joint-weight 1.5 --interpolation bezier",
            json!({ "input": "@motion.glb", "scale": 0.1, "reduce": {
                "max_bone_keys": 600, "tolerance": { "position_mm": 5, "rotation_deg": 5 },
                "keep_frames": { "from": 9, "to": 12 },
                "joint_mm": 5, "joint_weight": 1.5, "interpolation": "bezier" } }),
            "few.vmd",
        ),
    ];
    for (options, mut args, output) in table {
        let (stem, kind) = output.split_once('.').unwrap();
        let mut line = vec!["--interop".to_owned()];
        for word in options.replace('%', stem).split(' ') {
            used.extend(word.starts_with("--").then(|| format!("--interop {word}")));
            let is_file = word.contains('.') && word.parse::<f64>().is_err();
            line.push(match is_file {
                true => scratch.0.join(word).to_str().unwrap().into(),
                false => word.into(),
            });
        }
        assert_eq!(program(&line, ""), (Vec::new(), 0), "{options}");
        args["output"] = json!(format!("@agent.{kind}"));
        let out = convert(&mut session, &scratch, &args).expect(options);
        let [cli, agent] = [output.into(), format!("agent.{kind}")].map(|n| scratch.0.join(n));
        let same = std::fs::read(&cli).unwrap() == std::fs::read(&agent).unwrap();
        assert!(same, "{options}: {out}");
        std::fs::remove_file(agent).unwrap();
    }
    let options = extras::TABLE.iter().map(|extra| extra.what.to_owned());
    let options: BTreeSet<_> = options.filter(|o| o.starts_with("--interop --")).collect();
    assert_eq!(options.len(), 21);
    assert_eq!(used, options);
}

/// The scene that is open, with what is not saved yet, bakes as its file would.
#[test]
fn it_bakes_the_open_scene() {
    let scratch = assets("current");
    let mut session = session(&scratch, Some("one.pmm"));
    let key = json!({ "op": "keys.set", "track": "bone:#0", "keys": [
        { "frame": 0, "position": [0, 0, 0] }, { "frame": 20, "position": [3, 0, 0] }] });
    let answer = session.call(Verb::Edit, &json!({ "ops": [key] }));
    assert_eq!(answer["ok"], true, "{answer}");
    let mut bake = |project: &str, output: &str| {
        let args = json!({ "input": "@chain8.pmx", "output": format!("@{output}"),
            "bake": { "project": project, "end": 20 } });
        convert(&mut session, &scratch, &args).unwrap();
        std::fs::read(scratch.0.join(output)).unwrap()
    };
    let (open, file) = (bake("current", "open.glb"), bake("@one.pmm", "file.glb"));
    assert!(open != file);
    let save = json!({ "op": "project.save", "path": scratch.0.join("saved.pmm") });
    let answer = session.call(Verb::Export, &json!({ "ops": [save] }));
    assert_eq!(answer["ok"], true, "{answer}");
    let line = "--interop chain8.pmx cli.glb --bake saved.pmm --end 20";
    let line = line.split(' ').map(|word| match word.contains('.') {
        true => scratch.0.join(word).to_str().unwrap().into(),
        false => word.to_owned(),
    });
    assert_eq!(program(&line.collect::<Vec<_>>(), "").1, 0);
    assert!(open == std::fs::read(scratch.0.join("cli.glb")).unwrap());
}

/// What the file does not take is told, and every file that is written has its name.
#[test]
fn it_tells_what_is_lost_and_what_is_written() {
    let scratch = assets("told");
    let mut session = session(&scratch, None);
    let args = json!({ "input": "@morph4.pmx", "output": "@lost.bvh", "motion": "@swing600.vmd" });
    let out = convert(&mut session, &scratch, &args).unwrap();
    let codes = codes(&out);
    for code in ["UNKNOWN_BONES", "TRACKS_LOST", "BVH"] {
        assert!(codes.contains(&code), "{code}: {out}");
    }
    let bones = out["warnings"].as_array().unwrap().iter();
    let bones: Vec<_> = bones.filter(|w| w["code"] == "UNKNOWN_BONES").collect();
    assert_eq!(bones.len(), 1);
    let names_of = bones[0]["detail"].as_str().unwrap();
    assert!(names_of.contains("髪"), "{out}");

    png(
        &scratch.0.join("chain.png"),
        png::BitDepth::Sixteen,
        &[90, 1],
    );
    let args = json!({ "input": "@chain8.pmx", "output": "@eight.pmx", "png_depth": 8 });
    let before = names(&scratch);
    let out = convert(&mut session, &scratch, &args).unwrap();
    let after = names(&scratch);
    let new: BTreeSet<_> = after.difference(&before).collect();
    let written = out["written"].as_array().unwrap().iter();
    let written = written.map(|p| Path::new(p.as_str().unwrap()).file_name().unwrap());
    let written: BTreeSet<_> = written.map(|n| n.to_str().unwrap().to_owned()).collect();
    assert_eq!(written.iter().collect::<BTreeSet<_>>(), new);
    assert_eq!(new.len(), 2, "{out}");
    assert!(out.get("reused").is_none(), "{out}");

    // The picture is there now. It is not written again, but the model needs it.
    let args = json!({ "input": "@chain8.pmx", "output": "@again.pmx", "png_depth": 8 });
    let out = convert(&mut session, &scratch, &args).unwrap();
    let again = scratch.0.join("again.pmx");
    assert_eq!(out["written"], json!([again]));
    let model = Pmx::read(&std::fs::read(again).unwrap()).unwrap();
    let picture = &model.textures[0].text;
    assert!(new.contains(picture), "{picture}");
    let folder = scratch.0.canonicalize().unwrap();
    assert_eq!(out["reused"], json!([folder.join(picture)]), "{out}");
}

#[test]
fn arguments_that_do_not_go_together_are_refused() {
    let scratch = assets("refused");
    std::fs::write(scratch.0.join("old.pmd"), "Pmd").unwrap();
    std::fs::write(scratch.0.join("taken.glb"), "mine").unwrap();
    let elsewhere = Scratch::new("outside", &["morph4.pmx"]);
    let outside = elsewhere.0.join("morph4.pmx");
    let mut session = session(&scratch, None);
    for args in [
        json!({ "input": "@chain8.pmx", "output": "@m.glb", "motion": "@swing600.vmd" }),
        json!({ "input": "@swing600.vmd", "output": "@m.bvh", "model": "@chain8.pmx" }),
    ] {
        convert(&mut session, &scratch, &args).unwrap();
    }
    let before = names(&scratch);
    let bake = json!({ "project": "@one.pmm", "end": 3 });
    let tolerance = json!({ "position_mm": 1, "rotation_deg": 1 });
    let frames = json!({ "from": 0, "to": 3 });
    let (pmx, vmd) = ("@chain8.pmx", "@swing600.vmd");
    for (input, output, more, code, at) in [
        (
            pmx,
            "@x.glb",
            json!({ "motion": vmd, "bake": bake }),
            "BAD_ARGS",
            "bake",
        ),
        (pmx, "@x.glb", json!({ "model": pmx }), "BAD_ARGS", "model"),
        (
            pmx,
            "@x.glb",
            json!({ "original": pmx }),
            "BAD_ARGS",
            "original",
        ),
        (
            pmx,
            "@x.glb",
            json!({ "author": "me" }),
            "BAD_ARGS",
            "author",
        ),
        (pmx, "@x.glb", json!({ "clip": 1 }), "BAD_ARGS", "clip"),
        (
            pmx,
            "@x.glb",
            json!({ "png_depth": 8 }),
            "BAD_ARGS",
            "png_depth",
        ),
        (pmx, "@x.vrm", json!({}), "BAD_ARGS", "author"),
        (
            pmx,
            "@x.vrm",
            json!({ "author": " " }),
            "BAD_ARGS",
            "author",
        ),
        (
            pmx,
            "@x.vrm",
            json!({ "author": "me", "motion": vmd }),
            "BAD_ARGS",
            "motion",
        ),
        (
            pmx,
            "@x.vrm",
            json!({ "author": "me", "bake": bake }),
            "BAD_ARGS",
            "bake",
        ),
        (pmx, "@x.pmx", json!({}), "BAD_ARGS", "png_depth"),
        (
            pmx,
            "@x.pmx",
            json!({ "png_depth": 8, "scale": 1 }),
            "BAD_ARGS",
            "scale",
        ),
        (pmx, "@x.vmd", json!({}), "BAD_ARGS", "output"),
        (pmx, "@taken.glb", json!({}), "BAD_ARGS", "output"),
        (pmx, "@none/x.glb", json!({}), "FILE", "output"),
        ("@none.pmx", "@x.glb", json!({}), "FILE", "input"),
        ("@old.pmd", "@x.glb", json!({}), "UNSUPPORTED_FILE", "input"),
        ("@chain.png", "@x.glb", json!({}), "BAD_ARGS", "input"),
        (vmd, "@x.glb", json!({}), "BAD_ARGS", "model"),
        (
            vmd,
            "@x.vrm",
            json!({ "model": pmx, "author": "me" }),
            "BAD_ARGS",
            "output",
        ),
        (
            vmd,
            "@x.glb",
            json!({ "model": pmx, "bake": bake }),
            "BAD_ARGS",
            "bake",
        ),
        (
            "@m.glb",
            "@x.pmx",
            json!({ "rig": "fk" }),
            "BAD_ARGS",
            "rig",
        ),
        (
            "@m.glb",
            "@x.pmx",
            json!({ "frames": frames }),
            "BAD_ARGS",
            "frames",
        ),
        (
            "@m.glb",
            "@x.vmd",
            json!({ "original": vmd, "frames": frames }),
            "BAD_ARGS",
            "frames",
        ),
        (
            "@m.glb",
            "@x.vmd",
            json!({ "original": vmd, "tracks": "model" }),
            "BAD_ARGS",
            "tracks",
        ),
        (
            "@m.glb",
            "@x.vmd",
            json!({ "original": vmd, "reduce": { "max_bone_keys": 9 } }),
            "BAD_ARGS",
            "reduce.max_bone_keys",
        ),
        (
            "@m.glb",
            "@x.vmd",
            json!({ "tracks": "camera", "reduce": { "tolerance": tolerance } }),
            "BAD_ARGS",
            "reduce",
        ),
        (
            "@m.glb",
            "@x.vmd",
            json!({ "reduce": { "tolerance": tolerance, "joint_mm": 1 } }),
            "BAD_ARGS",
            "reduce.max_bone_keys",
        ),
        (
            "@m.glb",
            "@x.vmd",
            json!({ "reduce": {} }),
            "BAD_ARGS",
            "reduce",
        ),
        (
            "@m.glb",
            "@x.vmd",
            json!({ "reduce": { "max_bone_keys": 3 } }),
            "UNSUPPORTED_FILE",
            "",
        ),
        (
            "@m.glb",
            "@x.vmd",
            json!({ "clip": 7 }),
            "UNSUPPORTED_FILE",
            "",
        ),
        (
            pmx,
            "@x.glb",
            json!({ "bake": { "project": "@one.pmm", "end": 3_999_999 } }),
            "LIMIT",
            "",
        ),
        ("@m.bvh", "@x.vmd", json!({ "clip": 1 }), "BAD_ARGS", "clip"),
        (
            "@m.bvh",
            "@x.vmd",
            json!({ "reduce": { "max_bone_keys": 9 } }),
            "BAD_ARGS",
            "reduce.max_bone_keys",
        ),
    ] {
        let mut args = more;
        args["input"] = json!(input);
        args["output"] = json!(output);
        let error = convert(&mut session, &scratch, &args).expect_err(&args.to_string());
        let place = error["at"]
            .as_str()
            .unwrap_or("")
            .trim_start_matches("ops[0]");
        let place = place.trim_start_matches('.');
        assert_eq!(
            (&error["code"], place),
            (&json!(code), at),
            "{args}: {error}"
        );
        assert!(!error.to_string().contains("--"), "{args}: {error}");
        assert_eq!(names(&scratch), before, "{args}");
    }
    // The pictures of a PMX are found from its folder. One without them goes anywhere.
    std::fs::create_dir(scratch.0.join("sub")).unwrap();
    for args in [
        json!({ "input": "@chain8.pmx", "output": "@sub/x.pmx", "png_depth": 8 }),
        json!({ "input": "@m.glb", "output": "@sub/x.pmx", "original": "@chain8.pmx" }),
    ] {
        let error = convert(&mut session, &scratch, &args).unwrap_err();
        assert_eq!(
            (&error["code"], &error["at"]),
            (&json!("BAD_ARGS"), &json!("ops[0].output")),
            "{error}"
        );
    }
    let args = json!({ "input": "@morph4.pmx", "output": "@morph4.glb" });
    convert(&mut session, &scratch, &args).unwrap();
    let args = json!({ "input": "@morph4.glb", "output": "@sub/x.pmx", "original": "@morph4.pmx" });
    convert(&mut session, &scratch, &args).unwrap();
    // Nothing outside the granted folders is read or written.
    let there = |name: &str| json!(elsewhere.0.join(name));
    for (at, args) in [
        (
            "ops[0].input",
            json!({ "input": outside, "output": "@x.glb" }),
        ),
        (
            "ops[0].output",
            json!({ "input": pmx, "output": there("x.glb") }),
        ),
        (
            "ops[0].motion",
            json!({ "input": pmx, "output": "@x.glb", "motion": there("a.vmd") }),
        ),
    ] {
        let error = convert(&mut session, &scratch, &args).unwrap_err();
        assert_eq!(
            (&error["code"], &error["at"]),
            (&json!("PATH_DENIED"), &json!(at)),
            "{error}"
        );
    }
    let mut model = Pmx::read(&std::fs::read(scratch.0.join("chain8.pmx")).unwrap()).unwrap();
    png(&elsewhere.0.join("far.png"), png::BitDepth::Eight, &[1]);
    let folder = elsewhere.0.file_name().unwrap().to_str().unwrap();
    model.textures[0] = text(&format!("../{folder}/far.png"));
    std::fs::write(scratch.0.join("far.pmx"), model.write().unwrap()).unwrap();
    let args = json!({ "input": "@far.pmx", "output": "@x.glb" });
    let error = convert(&mut session, &scratch, &args).unwrap_err();
    assert_eq!(error["code"], "PATH_DENIED", "{error}");
    assert!(!scratch.0.join("x.glb").exists());
}

/// It ends within a second and leaves nothing, wherever it is, and the scene goes on meanwhile.
#[test]
fn a_conversion_that_is_stopped_leaves_nothing() {
    let scratch = assets("stopped");
    // A picture that takes long. Nothing reads more of it than its head.
    let mut large = b"\x89PNG\r\n\x1a\n\0\0\0\0IDAT".to_vec();
    large.resize(64 << 20, 0);
    std::fs::write(scratch.0.join("chain.png"), large).unwrap();

    let mut session = session(&scratch, Some("one.pmm"));
    let before = names(&scratch);
    // How far it is, at least, when it is stopped: in the frames of a bake, and in the text of a
    // glTF file.
    for (args, far) in [
        (
            json!({ "input": "@chain8.pmx", "output": "@long.glb",
                "bake": { "project": "current", "end": 200_000 } }),
            1,
        ),
        (
            json!({ "input": "@chain8.pmx", "output": "@large.gltf" }),
            96,
        ),
    ] {
        let answer = begin(&mut session, &scratch, &args);
        assert_eq!(answer["results"][0]["state"], "running", "{answer}");
        let read = json!({ "reads": [{ "op": "project.get" }] });
        assert_eq!(session.call(Verb::Read, &read)["ok"], true);
        let done = loop {
            let job = session.call(Verb::Job, &json!({ "wait_s": 0 }));
            assert_eq!(job["state"], "running", "{job}");
            if job["done"].as_u64().unwrap() >= far {
                break job["done"].as_u64().unwrap();
            }
        };
        assert!(done < 100);
        let start = Instant::now();
        let job = session.call(Verb::Job, &json!({ "cancel": true }));
        let took = start.elapsed();
        assert!(took < Duration::from_secs(1), "{args}: {took:?}");
        assert_eq!(job["state"], "cancelled", "{job}");
        assert_eq!(names(&scratch), before);
    }
}
