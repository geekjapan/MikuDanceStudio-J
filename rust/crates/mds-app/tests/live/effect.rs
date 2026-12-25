//! The effects of a scene that a person and an agent both change.

use super::*;
use mds_app::ui::mme::{dialog, select, select_tab, Row};
use std::fs;
use std::process::Command;

const PLAIN: &str = "technique T { pass P {} }\n";
const TARGET: &str = "texture Mirror : OFFSCREENRENDERTARGET \
    < string DefaultEffect = \"self=hide; *=none;\"; >;\ntechnique T { pass P {} }\n";

fn rig(name: &str) -> (Rig, [PathBuf; 2]) {
    let mut rig = Rig::new(name);
    let files = ["plain.fx", "target.fx"].map(|name| rig.scratch.0.join(name));
    fs::write(&files[0], PLAIN).unwrap();
    fs::write(&files[1], TARGET).unwrap();
    rig.pass(&[]);
    (rig, files)
}

fn assign(file: &Path) -> Value {
    json!({ "op": "effect.assign", "targets": [{ "model": "m1" }], "file": file })
}

/// The person sets the effect of the object `row` in the mapping dialog.
fn person_assigns(rig: &mut Rig, row: usize, file: &Path) {
    select_tab(None);
    select(&[Row::Object(row)]);
    rig.with(|_, ctx| dialog::drop_files(ctx, &[file.into()]))
        .unwrap();
}

fn effect(rig: &Rig, row: usize) -> &str {
    &rig.editor.mme.assignments[row].effect
}

#[test]
fn an_open_mapping_dialog_keeps_the_effects() {
    let (mut rig, [plain, target]) = rig("mapping");
    let mut agent = rig.agent();
    rig.read(&mut agent);
    assert_eq!(code(&rig.edit(&mut agent, assign(&target))), "ok");
    let mut there = assign(&plain);
    there["offscreen"] = "Mirror".into();
    assert_eq!(code(&rig.edit(&mut agent, there.clone())), "ok");
    rig.person("menu:mme-40005");
    rig.pass(&[]);
    let mapping = rig.scratch.0.join("given.emm");
    fs::write(&mapping, rig.editor.mme.save_emm(&rig.editor.doc)).unwrap();
    let load = json!({ "op": "effect.load_mapping", "path": mapping });
    for op in [assign(&plain), json!({ "op": "effect.reload" })] {
        let answer = rig.edit(&mut agent, op);
        assert_eq!(code(&answer), "UI_BUSY", "{answer}");
        assert!(message(&answer).contains("エフェクトファイル割り当て"));
    }
    // One that changes nothing, and the switches, are nothing of the dialog.
    for op in [load, json!({ "op": "effect.set", "auto_reload": false })] {
        let answer = rig.edit(&mut agent, op);
        assert_eq!(code(&answer), "ok", "{answer}");
    }
    assert!(!rig.editor.mme.switches.auto_reload);
    rig.person("ctl:mme-dialog-1");
    rig.pass(&[]);
    let answer = rig.edit(&mut agent, json!({ "op": "effect.reload" }));
    assert_eq!(code(&answer), "ok", "{answer}");
    assert_eq!(answer["results"][0]["offscreen_overrides_cleared"], 1);
    assert!(rig.editor.mme.offscreen.is_empty());
}

#[test]
fn an_assignment_of_the_person_is_not_overwritten() {
    let (mut rig, [plain, target]) = rig("assigned");
    let mut agent = rig.agent();
    rig.read(&mut agent);
    person_assigns(&mut rig, 0, &target);
    rig.pass(&[]);
    let answer = rig.edit(&mut agent, assign(&plain));
    assert_eq!(code(&answer), "CONFLICT", "{answer}");
    assert_eq!(effect(&rig, 0), target.to_str().unwrap());
    let list = json!({ "reads": [{ "op": "effect.list" }] });
    assert_eq!(code(&rig.call(&mut agent, "read", list)), "ok");
    let answer = rig.edit(&mut agent, assign(&plain));
    assert_eq!(code(&answer), "ok", "{answer}");
    assert_eq!(effect(&rig, 0), plain.to_str().unwrap());
    // The way back is refused, too, when the person came later.
    let back = json!({ "op": "history.restore",
        "revision": answer["revision"].as_u64().unwrap() - 1 });
    person_assigns(&mut rig, 1, &plain);
    rig.pass(&[]);
    let answer = rig.edit(&mut agent, back);
    assert_eq!(code(&answer), "CONFLICT", "{answer}");
    assert_eq!(effect(&rig, 1), plain.to_str().unwrap());
}

/// As the menu and the dialog, which stay enabled then.
#[test]
fn the_effects_change_while_the_scene_plays() {
    let (mut rig, [plain, target]) = rig("plays");
    let mut agent = rig.agent();
    rig.read(&mut agent);
    rig.person("ctl:408");
    let mapping = rig.scratch.0.join("out.emm");
    let mut there = assign(&plain);
    there["offscreen"] = "Mirror".into();
    for op in [
        json!({ "op": "effect.set", "enabled": false }),
        assign(&target),
        there,
        json!({ "op": "effect.reload" }),
    ] {
        let answer = rig.edit(&mut agent, op.clone());
        assert_eq!(code(&answer), "ok", "{op}: {answer}");
    }
    let save = json!({ "ops": [{ "op": "effect.save_mapping", "path": mapping }] });
    let answer = rig.call(&mut agent, "export", save);
    assert_eq!(code(&answer), "ok", "{answer}");
    assert_eq!(effect(&rig, 0), target.to_str().unwrap());
    let answer = rig.edit(&mut agent, red(0.25));
    assert_eq!(code(&answer), "PLAYING", "it still plays: {answer}");
}

/// The person opened an effect from outside the folders of the agent.
#[test]
fn an_effect_from_outside_is_named_and_not_told() {
    let (mut rig, [plain, _]) = rig("outside");
    let outside = Scratch::new("outside-effect");
    let secret = outside.0.join("secret.fx");
    let text = TARGET.replace("Mirror", "Secret");
    fs::write(&secret, format!("float Secret = 7;\n{text}")).unwrap();
    person_assigns(&mut rig, 0, &secret);
    person_assigns(&mut rig, 1, &plain);
    let mut agent = rig.agent();
    rig.read(&mut agent);
    let list = json!({ "reads": [{ "op": "effect.list" }] });
    let answer = rig.call(&mut agent, "read", list);
    let list = &answer["results"][0];
    assert_eq!(list["objects"][0]["file"], json!(secret));
    assert_eq!(list["offscreen_unavailable_because"], "unreadable");
    assert_eq!(list["offscreen"], json!([]));
    assert!(!answer.to_string().contains("Secret"), "{answer}");
    let source = json!({ "reads": [{ "op": "effect.source", "target": { "model": "m1" } }] });
    let answer = rig.call(&mut agent, "read", source);
    assert_eq!(code(&answer), "PATH_DENIED", "{answer}");
    let answer = rig.edit(&mut agent, assign(&secret));
    assert_eq!(code(&answer), "PATH_DENIED", "{answer}");
    // It stays what the person gave to the model.
    let mut show = assign(&plain);
    show.as_object_mut().unwrap().remove("file");
    show["visible"] = false.into();
    assert_eq!(code(&rig.edit(&mut agent, show)), "ok");
    // Nor does a mapping that names it again take it from the person.
    let mapping = rig.scratch.0.join("same.emm");
    fs::write(&mapping, rig.editor.mme.save_emm(&rig.editor.doc)).unwrap();
    let load = json!({ "op": "effect.load_mapping", "path": mapping });
    let answer = rig.edit(&mut agent, load);
    assert_eq!(code(&answer), "ok", "{answer}");
    let own = &rig.editor.mme.assignments[0];
    assert_eq!(own.effect, secret.to_str().unwrap());
    assert_eq!(own.access.get(-1), Access::default());
}

/// The settings go beside the program, so this one has a program of its own.
#[test]
fn the_settings_go_beside_the_program() {
    let scratch = Scratch::new("settings");
    let folder = scratch.0.join("program");
    fs::create_dir(&folder).unwrap();
    let program = folder.join(format!("mds-app{}", std::env::consts::EXE_SUFFIX));
    fs::copy(env!("CARGO_BIN_EXE_mds-app"), &program).unwrap();
    let ini = folder.join("MMEffect.ini");
    let run = |root: &Path, overwrite: bool, more: &[&str]| -> Value {
        let steps = json!({ "steps": [
            { "edit": { "ops": [{ "op": "effect.set", "auto_save_mapping": false }] } },
            { "export": { "ops": [{ "op": "effect.save_settings", "overwrite": overwrite }] } },
        ] });
        let steps_file = scratch.0.join("steps.json");
        fs::write(&steps_file, steps.to_string()).unwrap();
        let output = Command::new(&program)
            .args(["--agent", "run"])
            .arg(&steps_file)
            .arg("--write-root")
            .arg(root)
            .args(more)
            .output()
            .unwrap();
        let lines = String::from_utf8(output.stdout).unwrap();
        serde_json::from_str(lines.lines().nth(1).unwrap()).unwrap()
    };
    let elsewhere = scratch.0.join("elsewhere");
    fs::create_dir(&elsewhere).unwrap();
    let answer = run(&elsewhere, false, &[]);
    assert_eq!(code(&answer), "PATH_DENIED", "{answer}");
    assert!(!ini.exists());
    let answer = run(&folder, false, &[]);
    assert_eq!(code(&answer), "ok", "{answer}");
    let result = &answer["results"][0];
    assert_eq!(result["written"], json!([ini]));
    assert_eq!(result["auto_save_mapping"], false);
    let made = fs::read_to_string(&ini).unwrap();
    assert!(made.contains("EMMAutoSave=false") && made.contains("SkipValidation=false"));

    let own = "; mine\n[System]\nEMMAutoSave = true\nOther=1\n[Else]\nEMMAutoSave=true\n";
    fs::write(&ini, own).unwrap();
    for (overwrite, more) in [(false, &["--allow-overwrite"][..]), (true, &[])] {
        let answer = run(&folder, overwrite, more);
        assert_eq!(answer["ok"], false, "{answer}");
        assert_eq!(fs::read_to_string(&ini).unwrap(), own);
    }
    let answer = run(&folder, true, &["--allow-overwrite"]);
    assert_eq!(code(&answer), "ok", "{answer}");
    let made = fs::read_to_string(&ini).unwrap();
    let kept = own.replacen("EMMAutoSave = true", "EMMAutoSave = false", 1);
    let kept = kept.replacen("[System]\n", "[System]\nSkipValidation=false\n", 1);
    assert_eq!(made, kept);

    // The next window begins with them.
    let mut editor = Editor::empty();
    mds_app::ui::mme::load_settings(&folder, &mut editor);
    assert!(!editor.mme.switches.auto_save);
}
