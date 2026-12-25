//! The effects and what they are assigned to. `ui_dialog` holds them against the mapping dialog.

use super::ac12::{done, edit, refused};
use super::{Case, Elsewhere, Scratch};
use mds_agent::rpc::Verb;
use mds_app::agent::{Grants, Session};
use mds_app::editor::Editor;
use mds_formats::path::Access;
use mds_formats::pmd::Pmd;
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub const ELSEWHERE: &[Elsewhere] = &[
    Elsewhere {
        row: "",
        op: "effect.save_settings",
        why: "writes beside the program: tests/live/effect.rs with a program of its own",
    },
    Elsewhere {
        row: "menu:mme-40022",
        op: "effect.save_settings",
        why: "as above",
    },
    Elsewhere {
        row: "menu:mme-dialog-40028",
        op: "effect.save_settings",
        why: "as above",
    },
];

const FILES: &[&str] = &[
    "swing600.pmm",
    "chain8*",
    "morph4.pmx",
    "accessory/cube.x",
    "mme/effects/*",
    "mmegold/offscreen.emm",
];

const MIRROR: &str =
    r#"{"op":"effect.assign","targets":[{"model":"m1"}],"file":"{dir}/offscreen.fx"}"#;
const MIRRORED: &str = r#"{"op":"effect.assign","targets":[{"model":"m2"}],"file":"{dir}/objects.fx","visible":true,"offscreen":"MirrorRT"}"#;

const READ: Case = Case {
    files: FILES,
    ..Case::READ
};
const EDIT: Case = Case {
    files: FILES,
    ..Case::EDIT
};

/// A model file beside the project that says what its materials draw with.
fn emd(editor: &mut Editor) {
    let text = "[Info]\r\nVersion = 3\r\n\r\n[Effect]\r\nObj = objects.fx\r\nObj[0] = none\r\nObj[0].show = false\r\n";
    std::fs::write(editor.mme.dir().join("one.emd"), text).unwrap();
}

fn off(editor: &mut Editor) {
    editor.mme.switches.enabled = false;
}

fn ends(v: &Value, name: &str) {
    assert!(v.as_str().is_some_and(|v| v.ends_with(name)), "{v}");
}

fn warned(answer: &Value) -> Vec<&str> {
    let all = answer["warnings"].as_array().into_iter().flatten();
    all.map(|w| w["code"].as_str().unwrap()).collect()
}

fn first(result: &Value) -> &Value {
    &result["targets"][0]
}

pub const CASES: &[Case] = &[
    Case {
        rows: &["menu:mme-40005", "dlg:IDD_MME_MAPPING"],
        before: &[MIRROR],
        args: r#"{"op":"effect.list"}"#,
        check: |r| {
            assert_eq!(r["objects"][0]["object"], json!({ "model": "m1" }));
            assert_eq!(r["objects"][0]["name"], "chain8_ik.pmx");
            ends(&r["objects"][0]["file"], "offscreen.fx");
            assert_eq!(r["objects"][0]["file"], r["objects"][0]["draws_with"]);
            assert_eq!(r["objects"][1]["file"], Value::Null);
            assert_eq!(r["offscreen"][0]["name"], "MirrorRT");
            assert_eq!(r["offscreen"][0]["description"], "Mirror");
            let row = json!({ "pattern": "self", "value": "hide" });
            assert_eq!(r["offscreen"][0]["default_rows"][0], row);
            assert_eq!(r["offscreen"][0]["owners"], json!([{ "model": "m1" }]));
        },
        ..READ
    },
    Case {
        rows: &["ctl:mme-dialog-1002", "ctl:mme-dialog-1003"],
        before: &[MIRROR, MIRRORED],
        args: r#"{"op":"effect.list","offscreen":{"name":"MirrorRT","effect":"{dir}/offscreen.fx"},"object":{"model":"m2"}}"#,
        check: |r| {
            assert_eq!(r["objects"].as_array().unwrap().len(), 1);
            assert_eq!(r["objects"][0]["object"], json!({ "model": "m2" }));
            ends(&r["objects"][0]["draws_with"], "objects.fx");
        },
        ..READ
    },
    Case {
        args: r#"{"op":"effect.list"}"#,
        check: |r| {
            assert_eq!(r["inactive_because"], "no_assignment");
            assert_eq!(r["offscreen_unavailable_because"], "no_assignment");
        },
        ..READ
    },
    Case {
        rows: &["menu:mme-40006", "key:Ctrl+Shift+E"],
        args: r#"{"op":"effect.set","enabled":false}"#,
        check: |r| {
            assert_eq!(r["enabled"], false);
            assert_eq!(r["inactive_because"], "off");
        },
        ..EDIT
    },
    Case {
        rows: &["menu:mme-40006"],
        person: Some(off),
        args: r#"{"op":"effect.set","enabled":true}"#,
        check: |r| assert_eq!(r["inactive_because"], "no_assignment"),
        ..EDIT
    },
    Case {
        rows: &["menu:mme-40001"],
        args: r#"{"op":"effect.set","auto_reload":false}"#,
        check: |r| assert_eq!(r["auto_reload"], false),
        ..EDIT
    },
    Case {
        rows: &["menu:mme-40022"],
        args: r#"{"op":"effect.set","auto_save_mapping":false}"#,
        check: |r| assert_eq!(r["auto_save_mapping"], false),
        ..EDIT
    },
    Case {
        rows: &["menu:mme-dialog-40028"],
        args: r#"{"op":"effect.set","skip_validation":true}"#,
        check: |r| assert_eq!(r["skip_validation"], true),
        ..EDIT
    },
    Case {
        rows: &[
            "menu:mme-dialog-40007",
            "ctl:mme-dialog-1007",
            "mouse:mme-dialog-dblclick",
            "drop:mme-dialog",
        ],
        fields: &["IDD_MME_MAPPING:1003"],
        args: r#"{"op":"effect.assign","targets":[{"model":"m1"},{"model":"m2","material":0}],"file":"{dir}/objects.fx"}"#,
        check: |r| {
            ends(&first(r)["file"], "objects.fx");
            let second = json!({ "model": "m2", "material": 0 });
            assert_eq!(r["targets"][1]["target"], second);
        },
        ..EDIT
    },
    // In a target it stays hidden, and the answer says so.
    Case {
        before: &[
            MIRROR,
            r#"{"op":"effect.assign","targets":[{"model":"m2"}],"visible":false,"offscreen":"MirrorRT"}"#,
        ],
        args: r#"{"op":"effect.assign","targets":[{"model":"m2"}],"file":"{dir}/objects.fx","offscreen":"MirrorRT"}"#,
        check: |r| {
            assert_eq!(first(r)["visible"], false);
            assert_eq!(warned(r), ["NOT_EFFECTIVE"]);
        },
        ..EDIT
    },
    // Set Effect shows what was hidden.
    Case {
        before: &[r#"{"op":"effect.assign","targets":[{"model":"m1"}],"visible":false}"#],
        args: MIRROR,
        check: |r| assert_eq!(first(r)["visible"], true),
        ..EDIT
    },
    Case {
        fields: &["IDD_MME_MAPPING:1002"],
        before: &[MIRROR],
        args: MIRRORED,
        check: |r| assert_eq!(first(r)["visible"], true),
        ..EDIT
    },
    Case {
        rows: &["menu:mme-dialog-40012", "ctl:mme-dialog-1008"],
        before: &[MIRROR],
        args: r#"{"op":"effect.assign","targets":[{"model":"m1"}],"file":null}"#,
        check: |r| assert_eq!(first(r)["file"], Value::Null),
        ..EDIT
    },
    Case {
        rows: &["menu:mme-dialog-40013", "ctl:mme-dialog-1011"],
        args: r#"{"op":"effect.assign","targets":[{"model":"m1"}],"visible":false}"#,
        check: |r| assert_eq!(first(r)["visible"], false),
        ..EDIT
    },
    Case {
        rows: &["menu:mme-dialog-40008"],
        before: &[MIRROR],
        args: r#"{"op":"effect.assign","targets":[{"model":"m1"}],"reset":true}"#,
        check: |r| assert_eq!(first(r)["file"], Value::Null),
        ..EDIT
    },
    Case {
        rows: &["ctl:mme-dialog-2"],
        args: r#"{"op":"effect.assign","targets":["default"],"file":"{dir}/objects.fx"}"#,
        check: |r| {
            assert_eq!(first(r)["target"], "default");
            ends(&first(r)["file"], "objects.fx");
        },
        ..EDIT
    },
    Case {
        rows: &["menu:mme-40004"],
        before: &[MIRROR, MIRRORED],
        args: r#"{"op":"effect.reload"}"#,
        check: |r| assert_eq!(r["offscreen_overrides_cleared"], 2),
        ..EDIT
    },
    Case {
        rows: &["drop:mme-dialog", "menu:mme-dialog-40009"],
        args: r#"{"op":"effect.load_mapping","path":"{dir}/offscreen.emm"}"#,
        check: |r| {
            assert_eq!(r["applied"], 1);
            assert_eq!(
                r["unmatched"],
                json!(["chain8_ik.pmx", "morph4.pmx", "chain8.pmd"])
            );
            ends(&r["missing_files"][0], "offscreen.fx");
            assert_eq!(r["default"], Value::Null);
        },
        ..EDIT
    },
    Case {
        rows: &["menu:mme-dialog-40016"],
        person: Some(emd),
        args: r#"{"op":"effect.load_mapping","path":"{dir}/one.emd","targets":[{"model":"m1"}]}"#,
        check: |r| {
            assert_eq!(r["applied"], 1);
            assert_eq!(r["missing_files"], json!([]));
        },
        ..EDIT
    },
    Case {
        rows: &["menu:mme-dialog-40010"],
        verb: Verb::Export,
        before: &[MIRROR, MIRRORED],
        args: r#"{"op":"effect.save_mapping","path":"{dir}/out.emm"}"#,
        check: |r| {
            ends(&r["written"][0], "out.emm");
            let lost = json!({ "offscreen_overrides": 2, "hidden_only": false });
            assert_eq!(r["not_saved"], lost);
        },
        ..EDIT
    },
    Case {
        rows: &["menu:mme-dialog-40017"],
        verb: Verb::Export,
        before: &[r#"{"op":"effect.assign","targets":[{"model":"m1"}],"visible":false}"#],
        args: r#"{"op":"effect.save_mapping","path":"{dir}/out.emd","target":{"model":"m1"}}"#,
        check: |r| {
            let lost = json!({ "offscreen_overrides": 0, "hidden_only": true });
            assert_eq!(r["not_saved"], lost);
        },
        ..EDIT
    },
    Case {
        rows: &["menu:mme-40002", "dlg:IDD_MME_LOG"],
        before: &[r#"{"op":"effect.load_mapping","path":"{dir}/offscreen.emm"}"#],
        args: r#"{"op":"effect.log","limit":1}"#,
        check: |r| {
            assert_eq!(r["entries"][0]["seq"], 1);
            assert_eq!(r["next"], 1);
            assert_eq!(r["more"], true);
            let text = r["entries"][0]["text"].as_str().unwrap();
            assert!(text.contains("morph4.pmx"), "{text}");
        },
        ..READ
    },
    Case {
        rows: &["menu:mme-dialog-40014"],
        before: &[MIRROR],
        args: r#"{"op":"effect.source","target":{"model":"m1"},"limit":200}"#,
        check: |r| {
            ends(&r["file"], "offscreen.fx");
            assert_eq!(r["text"].as_str().unwrap().chars().count(), 200);
            assert!(r["next"].is_string(), "{r}");
        },
        ..READ
    },
    Case {
        args: r#"{"op":"effect.inspect","file":"{dir}/offscreen.fx"}"#,
        check: |r| {
            let named = |list: &str, name: &str| {
                let mut all = r[list].as_array().unwrap().iter();
                all.find(|p| p["name"] == name).unwrap().clone()
            };
            let script = named("parameters", "Script");
            assert_eq!(script["semantic"], "STANDARDSGLOBAL");
            assert_eq!(script["default"], 0.8);
            let color = named("parameters", "MirrorRT")["annotations"][2].clone();
            let expected =
                json!({ "name": "ClearColor", "type": "float4", "value": [1, 0.5, 0, 1] });
            assert_eq!(color, expected);
            assert_eq!(named("techniques", "Main")["passes"][0]["name"], "P0");
        },
        ..READ
    },
];

fn opened(scratch: &Scratch) -> Session {
    let access = Access::within([&scratch.0]).unwrap();
    let grants = Grants {
        read: access.clone(),
        write: access,
        overwrite: false,
    };
    Session::open(Some(&scratch.0.join("swing600.pmm")), grants)
}

fn read(session: &mut Session, step: Value) -> Value {
    super::ac10::read(session, json!([step]))[0].clone()
}

fn assign(scratch: &Scratch, more: Value) -> Value {
    let mut step = json!({
        "op": "effect.assign",
        "targets": [{ "model": "m1" }],
        "file": scratch.0.join("objects.fx"),
    });
    for (name, value) in more.as_object().unwrap() {
        step[name] = value.clone();
    }
    step
}

/// What is refused names its place, and nothing of the edit is left.
#[test]
fn a_wrong_assignment_changes_nothing() {
    let scratch = Scratch::new("effect-refused", FILES);
    let mut session = opened(&scratch);
    let before = read(&mut session, json!({ "op": "effect.list" }));
    let whole = json!({ "file": null });
    for (more, code, at) in [
        (json!({ "file": scratch.0.join("no.fx") }), "FILE", "file"),
        (json!({ "file": "/etc/hosts.fx" }), "PATH_DENIED", "file"),
        (json!({ "reset": true }), "BAD_ARGS", ""),
        (json!({ "targets": [] }), "BAD_ARGS", "targets"),
        (
            json!({ "targets": ["default"], "visible": true }),
            "BAD_ARGS",
            "targets[0]",
        ),
        (
            json!({ "targets": [{ "model": "m1" }, { "model": "m1" }] }),
            "BAD_ARGS",
            "targets[1]",
        ),
        (
            json!({ "targets": [{ "model": "m1", "material": 9 }] }),
            "BAD_ARGS",
            "targets[0].material",
        ),
        (
            json!({ "targets": [{ "model": "m9" }] }),
            "NOT_FOUND",
            "targets[0].model",
        ),
        (json!({ "offscreen": "MirrorRT" }), "NOT_FOUND", "offscreen"),
    ] {
        let steps = json!([
            assign(&scratch, whole.clone()),
            assign(&scratch, more.clone())
        ]);
        assert_eq!(refused(&edit(&mut session, steps)), (code, at));
    }
    assert_eq!(read(&mut session, json!({ "op": "effect.list" })), before);
}

/// One edit loads a model, gives it an effect and changes that of a target of this effect. The
/// history takes all of it back.
#[test]
fn the_steps_of_one_edit_build_on_each_other() {
    let scratch = Scratch::new("effect-steps", FILES);
    let mut session = opened(&scratch);
    let list = json!({ "op": "effect.list" });
    let before = read(&mut session, list.clone());
    let at = read(&mut session, json!({ "op": "history.list" }))["revision"].clone();
    let new = json!([{ "model": "new" }]);
    let results = done(
        &mut session,
        json!([
            { "op": "model.load", "path": scratch.0.join("chain8.pmx"), "as": "new" },
            assign(&scratch, json!({ "targets": new, "file": scratch.0.join("offscreen.fx") })),
            assign(&scratch, json!({ "offscreen": "MirrorRT", "visible": true })),
            assign(&scratch, json!({ "offscreen": "MirrorRT", "visible": true })),
        ]),
    );
    assert_eq!(results[1]["changed"], true);
    assert_eq!(results[2]["changed"], true);
    assert_eq!(results[3]["changed"], false, "the same again");
    let now = read(&mut session, list.clone());
    ends(&now["objects"][4]["file"], "offscreen.fx");
    let there = read(
        &mut session,
        json!({ "op": "effect.list", "offscreen": "MirrorRT" }),
    );
    ends(&there["objects"][0]["draws_with"], "objects.fx");
    assert_eq!(there["objects"][4]["visible"], false, "self=hide");

    done(
        &mut session,
        json!([{ "op": "history.restore", "revision": at }]),
    );
    assert_eq!(read(&mut session, list), before);
}

/// A dry run says what would be, and leaves the switches.
#[test]
fn a_dry_run_leaves_the_switches() {
    let scratch = Scratch::new("effect-dry", FILES);
    let mut session = opened(&scratch);
    let list = json!({ "op": "effect.list" });
    let before = read(&mut session, list.clone());
    let set = json!({ "op": "effect.set", "enabled": false, "auto_reload": false,
        "auto_save_mapping": false, "skip_validation": true });
    let answer = session.call(Verb::Edit, &json!({ "ops": [set], "dry_run": true }));
    assert_eq!(answer["results"][0]["enabled"], false, "{answer}");
    assert_eq!(answer["results"][0]["changed"], true, "{answer}");
    assert_eq!(read(&mut session, list), before);
}

/// The mapping files are in Shift-JIS with comments, and find an object by its file.
#[test]
fn an_effect_that_a_mapping_file_loses_is_told_of() {
    let scratch = Scratch::new("effect-lost", FILES);
    let mut session = opened(&scratch);
    let mut call = |verb: Verb, op: Value| {
        let answer = session.call(verb, &json!({ "ops": [op] }));
        assert_eq!(answer["ok"], true, "{answer}");
        answer["results"][0].clone()
    };
    let files = [
        "\u{d55c}\u{ae00}.fx",
        "semi;x.fx",
        "#h.fx",
        "\u{8868}\u{30bd} a=b.fx",
    ];
    for (i, name) in files.into_iter().enumerate() {
        let file = scratch.0.join(name);
        std::fs::write(&file, "technique T { pass P {} }\n").unwrap();
        let told: &[&str] = if i < 3 { &["PATH_LOST"] } else { &[] };
        let one = json!({ "file": file });
        assert_eq!(
            warned(&call(Verb::Edit, assign(&scratch, one))),
            told,
            "{name}"
        );
        let [emm, emd, pmm] = ["emm", "emd", "pmm"].map(|e| scratch.0.join(format!("{i}-{e}.{e}")));
        for op in [
            json!({ "op": "effect.save_mapping", "path": emm }),
            json!({ "op": "effect.save_mapping", "path": emd, "target": { "model": "m1" } }),
            json!({ "op": "project.save", "path": pmm }),
        ] {
            let answer = call(Verb::Export, op);
            assert_eq!(warned(&answer), told, "{name}: {answer}");
        }
        // As it is told, so it comes back.
        call(Verb::Edit, assign(&scratch, json!({ "file": null })));
        let load = json!({ "op": "effect.load_mapping", "path": emm });
        let missing = call(Verb::Edit, load)["missing_files"].clone();
        assert_eq!(missing == json!([]), told.is_empty(), "{name}: {missing}");
    }
}

/// The list stays readable however many effects have targets with long rows.
#[test]
fn many_targets_fit_into_the_list() {
    let scratch = Scratch::new("effect-many", FILES);
    let rows: String = (0..300).map(|i| format!("object{i}.pmx=hide;")).collect();
    let mut session = opened(&scratch);
    for model in 1..=3 {
        let file = scratch.0.join(format!("many{model}.fx"));
        let text = format!("texture Many : OFFSCREENRENDERTARGET < string DefaultEffect = \"{rows}\"; >;\ntechnique T {{ pass P {{}} }}\n");
        std::fs::write(&file, text).unwrap();
        let targets = match model {
            1 => json!([{ "model": "m1" }, { "model": "m4" }]),
            _ => json!([{ "model": format!("m{model}") }]),
        };
        let file = json!({ "file": file, "targets": targets });
        done(&mut session, json!([assign(&scratch, file)]));
    }
    let params = json!({ "reads": [{ "op": "effect.list" }] });
    let answer = session.call(Verb::Read, &params);
    let list = &answer["results"][0];
    assert_eq!(list["objects"].as_array().unwrap().len(), 4, "{answer}");
    let targets = list["offscreen"].as_array().unwrap();
    assert_eq!(targets.len(), 3, "{answer}");
    let owners = json!([{ "model": "m1" }, { "model": "m4" }]);
    assert_eq!(targets[0]["owners"], owners, "{answer}");
    assert!(targets[2]["default_rows"].is_null(), "{answer}");
    assert_eq!(warned(list), ["TRUNCATED"], "{answer}");
    // The one that is asked for has all of its rows.
    let one = json!({ "name": "Many", "effect": targets[2]["effect"] });
    let one = read(
        &mut session,
        json!({ "op": "effect.list", "offscreen": one }),
    );
    assert_eq!(one["offscreen"].as_array().unwrap().len(), 1, "{one}");
    let rows = one["offscreen"][0]["default_rows"].as_array().unwrap();
    assert_eq!(rows.len(), 300);
}

/// The materials of one model go on in the next page when they fill more than one.
#[test]
fn many_materials_go_on_in_the_next_page() {
    const COUNT: u64 = 300;
    let scratch = Scratch::new("effect-materials", FILES);
    let mut pmd = Pmd::read(&std::fs::read(scratch.0.join("chain8.pmd")).unwrap()).unwrap();
    let mut bare = pmd.materials[0].clone();
    bare.face_vertex_count = 0;
    pmd.materials.resize(COUNT as usize, bare);
    std::fs::write(scratch.0.join("many.pmd"), pmd.write().unwrap()).unwrap();
    // As long as the paths of ray-mmd are.
    let file = scratch.0.join(format!("{}.fx", "long".repeat(20)));
    std::fs::copy(scratch.0.join("objects.fx"), &file).unwrap();
    let mut session = opened(&scratch);
    let targets = (0..COUNT).map(|i| json!({ "model": "many", "material": i }));
    let many = json!({ "file": file, "targets": targets.collect::<Vec<_>>() });
    let mut there = many.clone();
    there["offscreen"] = "MirrorRT".into();
    let last = json!({ "file": file, "targets": [{ "model": "last", "material": 0 }] });
    done(
        &mut session,
        json!([
            assign(&scratch, json!({ "file": scratch.0.join("offscreen.fx") })),
            { "op": "model.load", "path": scratch.0.join("many.pmd"), "as": "many" },
            { "op": "model.load", "path": scratch.0.join("chain8.pmx"), "as": "last" },
            assign(&scratch, many),
            assign(&scratch, there),
            assign(&scratch, last),
        ]),
    );
    for (more, objects) in [
        (json!({}), 6),
        (json!({ "limit": 1 }), 6),
        (json!({ "offscreen": "MirrorRT" }), 6),
        (json!({ "object": { "model": "m5" }, "limit": 1 }), 1),
        (
            json!({ "object": { "model": "m5" }, "offscreen": "MirrorRT" }),
            1,
        ),
    ] {
        let mut step = more.clone();
        step["op"] = "effect.list".into();
        let (mut found, mut parts) = (BTreeMap::<String, Vec<u64>>::new(), 0);
        for page in 0.. {
            assert!(page < 20, "{more}");
            let list = read(&mut session, step.clone());
            let split = list["objects"].as_array().unwrap().iter().filter(|object| {
                let rows = object["materials"].as_array().unwrap();
                let of = found.entry(object["object"].to_string()).or_default();
                of.extend(rows.iter().map(|m| m["material"].as_u64().unwrap()));
                object["name"] == "many.pmd" && rows.len() < COUNT as usize
            });
            let split = split.count();
            parts += split;
            assert_eq!(warned(&list), vec!["TRUNCATED"; split], "{more}");
            match list.get("next") {
                Some(next) => step["cursor"] = next.clone(),
                None => break,
            }
        }
        assert!(parts > 1, "{more}");
        assert_eq!(found.len(), objects, "{more}");
        let of_many = &found[&json!({ "model": "m5" }).to_string()];
        assert_eq!(*of_many, (0..COUNT).collect::<Vec<_>>(), "{more}");
        if objects > 1 {
            assert_eq!(found[&json!({ "model": "m6" }).to_string()], [0], "{more}");
        }
    }
}

/// A picture changes with the effect, and an effect that does not compile is told of.
#[test]
fn an_effect_shows_in_the_picture_and_its_fault_in_the_answer() {
    let scratch = Scratch::new("effect-picture", FILES);
    let red = "float4x4 m : WORLDVIEWPROJECTION;\n\
        float4 VS(float4 p : POSITION) : POSITION { return mul(p, m); }\n\
        float4 PS() : COLOR { return float4(1, 0, 0, 1); }\n\
        technique T { pass P { VertexShader = compile vs_3_0 VS(); PixelShader = compile ps_3_0 PS(); } }\n";
    std::fs::write(scratch.0.join("red.fx"), red).unwrap();
    std::fs::write(
        scratch.0.join("broken.fx"),
        red.replace("mul(p, m)", "none(p)"),
    )
    .unwrap();
    let mut session = opened(&scratch);
    let mut shot = |step: Value| {
        let params = json!({ "ops": [step], "preview": { "size": 64 } });
        let answer = session.call(Verb::Edit, &params);
        assert_eq!(answer["ok"], true, "{answer}");
        answer
    };
    let plain = shot(assign(&scratch, json!({ "file": null, "visible": true })));
    if plain["images"][0]["data"].is_null() {
        println!("SKIP: no wgpu adapter: {plain}");
        return;
    }
    let drawn = shot(assign(
        &scratch,
        json!({ "file": scratch.0.join("red.fx") }),
    ));
    assert_ne!(plain["images"][0]["data"], drawn["images"][0]["data"]);
    // naga calls itself for every term.
    let long = red.replace(
        "float4(1, 0, 0, 1)",
        &format!("m[0]{}", "+m[0]".repeat(3000)),
    );
    std::fs::write(scratch.0.join("long.fx"), long).unwrap();
    let long = shot(assign(
        &scratch,
        json!({ "file": scratch.0.join("long.fx") }),
    ));
    let told = long["preview"].to_string();
    assert!(
        told.contains("long.fx") && told.contains("EFFECT"),
        "{long}"
    );
    let broken = shot(assign(
        &scratch,
        json!({ "file": scratch.0.join("broken.fx") }),
    ));
    let told = broken["preview"].to_string();
    assert!(
        told.contains("broken.fx") && told.contains("EFFECT"),
        "{broken}"
    );
}

/// What a file outside the folders says goes into no answer.
#[test]
fn an_include_from_outside_is_named_and_not_read() {
    let outside = Scratch::new("effect-outside", &[]);
    std::fs::write(outside.0.join("secret.fxsub"), "float Secret = 7;\n").unwrap();
    let scratch = Scratch::new("effect-include", FILES);
    let file = scratch.0.join("asks.fx");
    let secret = outside.0.join("secret.fxsub");
    let beside = outside.0.file_name().unwrap().to_str().unwrap();
    let text = format!("#include \"../{beside}/secret.fxsub\"\nfloat Mine = 2;\n");
    std::fs::write(&file, text).unwrap();
    let mut session = opened(&scratch);
    let answer = read(
        &mut session,
        json!({ "op": "effect.inspect", "file": file }),
    );
    assert_eq!(answer["parameters"][0]["name"], "Mine");
    assert_eq!(answer["blocked"], json!([secret]));
    assert!(!answer.to_string().contains("Secret"), "{answer}");
}
