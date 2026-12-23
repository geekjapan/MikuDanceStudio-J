//! メニュー・ドロップから確認画面を開き、実際のボタンを押して次の pass に渡す。
use super::{fixtures, Rig};
use egui::{
    accesskit::{Action, ActionRequest, Node, NodeId, TreeId},
    Event,
};
use mds_app::editor::Editor;
use mds_app::ui::{dialog, file, help};
use mds_doc::{Command, Document};
use mds_formats::{
    pmm::{BoneKey, Pmm},
    text::Sjis,
};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub const MISSING: &str = "IDD_PMM_MISSING_MODEL";
pub const MISMATCH: &str = "IDD_PMM_MODEL_MISMATCH";
pub const LOCATE: &str = "Specify the place of model file and load";
pub const ANOTHER: &str = "Specify the place of another model file";
pub const FIT: &str = "Fit pmm model data to this model and continue";
pub const SKIP: &str = "Skip this model and continue";
const ABORT: &str = "Cancel to load this project";

pub struct Project(pub PathBuf);

impl Drop for Project {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

impl Project {
    pub fn new() -> Self {
        Self::named("project")
    }

    pub fn named(name: &str) -> Self {
        let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "{name}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    pub fn write(&self, models: &[(&str, bool)], change: impl FnOnce(&mut Pmm)) -> PathBuf {
        let mut doc = Document::startup();
        for &(name, present) in models {
            let data = fs::read(fixtures().join(name)).unwrap();
            if present {
                fs::write(self.0.join(name), &data).unwrap();
            }
            doc.apply(Command::LoadModel {
                path: name.into(),
                data,
            })
            .unwrap();
        }
        doc.pmm.models[0].name = Sjis::from_raw(b"Saved".to_vec());
        doc.pmm.models[0].name_en = Sjis::from_raw(b"Source".to_vec());
        change(&mut doc.pmm);
        let path = self.0.join("scene.Pmm");
        fs::write(&path, doc.save().unwrap()).unwrap();
        path
    }

    fn missing(&self) -> PathBuf {
        self.write(&[("chain8.pmx", false)], |_| {})
    }
}

fn menu(path: &Path) -> Rig {
    let mut rig = Rig::new(Editor::empty());
    menu_in(&mut rig, path);
    rig
}

pub fn menu_in(rig: &mut Rig, path: &Path) {
    help::set_english(&rig.egui, true);
    file::answer(Some(path.to_owned()));
    rig.run("menu:205").unwrap();
}

fn draw(rig: &mut Rig, events: Vec<Event>) -> Vec<(NodeId, Node)> {
    let egui = rig.egui.clone();
    egui.enable_accesskit();
    let mut input = egui::RawInput {
        events,
        ..Default::default()
    };
    input.viewports.get_mut(&input.viewport_id).unwrap().focused = Some(true);
    let mut out = egui.run_ui(input, |ui| {
        rig.with(|ctx| {
            file::pass(ui, ctx);
            dialog::show(ui, ctx);
        })
    });
    out.textures_delta.clear();
    out.platform_output.accesskit_update.unwrap().nodes
}

pub fn choose(rig: &mut Rig, label: &str) {
    draw(rig, vec![]);
    let nodes = draw(rig, vec![]);
    let target_node = nodes
        .iter()
        .find(|(_, n)| n.label() == Some(label))
        .unwrap_or_else(|| panic!("{} {:?} {}", label, rig.shown(), rig.status))
        .0;
    draw(
        rig,
        vec![Event::AccessKitActionRequest(ActionRequest {
            action: Action::Click,
            target_tree: TreeId::ROOT,
            target_node,
            data: None,
        })],
    );
    draw(rig, vec![]);
}

#[test]
fn menu_locates_missing_model_then_reopens_saved_path() {
    let project = Project::new();
    let path = project.missing();
    let mut rig = menu(&path);
    assert_eq!(rig.shown(), Some(MISSING));
    assert_eq!(
        dialog::prompt_message(&rig.egui).unwrap(),
        "Cannot open the model file:Source"
    );
    assert!(rig.editor.path.is_none());
    file::answer(Some(fixtures().join("chain8.pmx")));
    choose(&mut rig, LOCATE);
    assert_eq!(rig.shown(), None);
    assert_eq!(rig.editor.path, Some(path.clone()), "{}", rig.status);
    assert!(rig.editor.save().unwrap());
    let loaded = Editor::open(&path).unwrap();
    assert_eq!(loaded.doc.pmm.models.len(), 1);
    assert!(loaded.doc.pmm.models[0].path.text.ends_with("chain8.pmx"));
}

#[test]
fn drop_defers_the_following_files_until_skip() {
    let project = Project::new();
    let path = project.missing();
    let mut rig = Rig::new(Editor::empty());
    rig.with(|ctx| file::drop_files(ctx, &[path.clone(), fixtures().join("camera3.pmm")]));
    assert_eq!(rig.shown(), Some(MISSING));
    assert_eq!(dialog::prompt_message(&rig.egui).unwrap(), "\"Saved\"");
    assert!(rig.editor.path.is_none());
    choose(&mut rig, "このモデルを飛ばして次のデータを読み込む");
    assert_eq!(
        rig.editor.path,
        Some(fixtures().join("camera3.pmm")),
        "{}",
        rig.status
    );
}

#[test]
fn abort_close_and_cancel_picker_leave_the_previous_scene() {
    for mismatch in [false, true] {
        for action in [ABORT, "close", "picker", "broken"] {
            let project = Project::new();
            let path = project.write(&[("chain8.pmx", mismatch)], |p| {
                p.models[0].bone_names.swap(0, 1)
            });
            let mut rig = Rig::open("camera3.pmm");
            let before = rig.saved();
            help::set_english(&rig.egui, true);
            rig.with(|ctx| file::drop_files(ctx, std::slice::from_ref(&path)));
            assert_eq!(rig.shown(), Some(if mismatch { MISMATCH } else { MISSING }));
            match action {
                "close" => {
                    rig.cancel();
                    draw(&mut rig, vec![]);
                }
                ABORT => choose(&mut rig, ABORT),
                _ => {
                    file::answer((action == "broken").then_some(path));
                    choose(&mut rig, if mismatch { ANOTHER } else { LOCATE });
                    if action == "broken" {
                        assert_eq!(rig.status, "open file: Cannot open the model file")
                    }
                }
            }
            assert_eq!(rig.shown(), None);
            assert_eq!(rig.saved(), before);
            assert_eq!(rig.editor.path, Some(fixtures().join("camera3.pmm")));
        }
    }
}

#[test]
fn locate_then_another_file_rechecks_against_original_record() {
    let project = Project::new();
    let path = project.missing();
    let mut rig = menu(&path);
    for (button, again) in [(LOCATE, false), (ANOTHER, true)] {
        file::answer(Some(fixtures().join("morph4.pmx")));
        choose(&mut rig, button);
        assert_eq!(rig.shown(), Some(MISMATCH));
        let message = dialog::prompt_message(&rig.egui).unwrap();
        assert!(message.ends_with("file:Source"));
        assert_eq!(message.contains("too."), again);
        assert!(rig.editor.path.is_none());
    }
    file::answer(Some(fixtures().join("chain8.pmx")));
    choose(&mut rig, ANOTHER);
    assert_eq!(rig.shown(), None);
    assert_eq!(rig.editor.path, Some(path), "{}", rig.status);
    assert_eq!(rig.editor.doc.pmm.models[0].bone_names.len(), 8);
}

#[test]
fn skip_keeps_the_other_model_selected_and_detaches_the_camera() {
    for present in [false, true] {
        let project = Project::new();
        let path = project.write(&[("chain8.pmx", present), ("morph4.pmx", true)], |p| {
            let m = &mut p.models[0];
            m.bone_names.swap(0, 1);
            let key = &mut p.camera.heads_mut()[0];
            key.parent_model = m.slot.into();
            key.parent_bone = 1;
        });
        let mut rig = menu(&path);
        assert_eq!(rig.shown(), Some(if present { MISMATCH } else { MISSING }));
        choose(&mut rig, SKIP);
        assert_eq!(rig.editor.path, Some(path.clone()), "{}", rig.status);
        let doc = &rig.editor.doc;
        assert_eq!(doc.models.len(), 1);
        let model = doc.selected_model().unwrap();
        assert_eq!(model.selection.combo_index, 1);
        assert_eq!(model.path.text, "morph4.pmx");
        let key = &doc.pmm.camera.heads()[0];
        assert_eq!((key.parent_model, key.parent_bone), (-1, 0));
        rig.editor.save().unwrap();
        assert_eq!(Editor::open(&path).unwrap().doc.models.len(), 1);
    }
}

#[test]
fn fit_moves_pose_selection_sparse_key_and_camera_parent_by_bone_name() {
    let project = Project::new();
    let path = project.write(&[("chain8.pmx", true)], |p| {
        let m = &mut p.models[0];
        m.bone_names.swap(0, 1);
        m.bone_names[2] = Sjis::from_raw(b"gone".to_vec());
        m.bone_pose[0].translation = [1., 2., 3.];
        m.selection.selected_bone = 0;
        m.bone_keys.heads_mut()[0].next = 32;
        m.bone_keys
            .insert(
                32,
                BoneKey {
                    frame: 5,
                    position: [1., 0., 0.],
                    ..m.bone_keys.heads()[1].clone()
                },
            )
            .unwrap();
        m.bone_keys.heads_mut()[2].next = 35;
        m.bone_keys
            .insert(
                35,
                BoneKey {
                    previous: 2,
                    frame: 8,
                    ..m.bone_keys.heads()[1].clone()
                },
            )
            .unwrap();
        let key = &mut p.camera.heads_mut()[0];
        key.parent_model = m.slot.into();
        key.parent_bone = 0;
    });
    let mut rig = menu(&path);
    assert_eq!(rig.shown(), Some(MISMATCH));
    choose(&mut rig, FIT);
    assert_eq!(rig.editor.path, Some(path.clone()), "{}", rig.status);
    rig.editor.save().unwrap();
    let saved = Editor::open(&path).unwrap();
    let m = &saved.doc.pmm.models[0];
    assert_eq!(m.selection.selected_bone, 1);
    assert_eq!(m.bone_pose[1].translation, [1., 2., 3.]);
    assert_eq!(m.bone_keys.heads()[1].next, 32);
    assert_eq!(m.bone_keys.get(32).unwrap().previous, 1);
    assert!(m.bone_keys.get(35).is_none());
    m.bone_keys.validate_tracks().unwrap();
    assert_eq!(saved.doc.pmm.camera.heads()[0].parent_bone, 1);
    assert_eq!(menu(&path).shown(), None);
}

#[test]
fn fit_morphs_without_changing_bones() {
    let project = Project::new();
    let path = project.write(&[("morph4.pmx", true)], |p| {
        let m = &mut p.models[0];
        m.morph_names.swap(0, 1);
        m.morph_pose[0] = 0.75;
        m.morph_keys.heads_mut()[0].value = 0.25;
    });
    let mut rig = menu(&path);
    assert_eq!(rig.shown(), Some(MISMATCH));
    choose(&mut rig, FIT);
    assert_eq!(rig.editor.path, Some(path), "{}", rig.status);
    let m = &rig.editor.doc.pmm.models[0];
    assert_eq!(m.morph_pose[1], 0.75);
    assert_eq!(m.morph_keys.heads()[1].value, 0.25);
    m.morph_keys.validate_tracks().unwrap();
}

#[test]
fn fit_different_counts_then_prompt_for_second_model() {
    let project = Project::new();
    let path = project.write(&[("chain8.pmx", false), ("chain8.pmd", false)], |_| {});
    let mut rig = menu(&path);
    file::answer(Some(fixtures().join("morph4.pmx")));
    choose(&mut rig, LOCATE);
    choose(&mut rig, FIT);
    assert_eq!(rig.shown(), Some(MISSING));
    assert!(rig.editor.path.is_none());
    file::answer(Some(fixtures().join("chain8.pmd")));
    choose(&mut rig, LOCATE);
    assert_eq!(rig.editor.path, Some(path.clone()), "{}", rig.status);
    rig.editor.save().unwrap();
    let loaded = menu(&path);
    assert_eq!(loaded.shown(), None);
    let models = &loaded.editor.doc.pmm.models;
    assert_eq!(models.len(), 2);
    assert!(!models[0].morph_names.is_empty());
    assert_eq!(models[0].bone_pose.len(), models[0].bone_names.len());
    assert!(models[1].path.text.ends_with("chain8.pmd"));
}

#[test]
fn unreadable_model_is_missing_but_group_only_change_is_not_a_mismatch() {
    let project = Project::new();
    let path = project.write(&[("chain8.pmx", true)], |p| {
        let m = &mut p.models[0];
        m.group_count += 1;
        m.selection.group_flags.push(1);
    });
    let rig = menu(&path);
    assert_eq!(rig.shown(), None);
    assert!(rig.editor.doc.pmm.models[0]
        .selection
        .group_flags
        .iter()
        .all(|&b| b == 0));
    fs::write(project.0.join("chain8.pmx"), b"broken").unwrap();
    let mut rig = menu(&path);
    assert_eq!(rig.shown(), Some(MISSING));
    choose(&mut rig, SKIP);
    assert_eq!(rig.editor.path, Some(path));
    assert!(rig.editor.doc.models.is_empty());
    assert_eq!(rig.editor.doc.pmm.settings.options[0], 1);
}

#[test]
fn v1_uses_the_legacy_picker_before_decoding_model_tracks() {
    let project = Project::new();
    let path = project.0.join("scene.pmm");
    fs::copy(fixtures().join("pmm1/v1_rig.pmm"), &path).unwrap();
    let mut rig = Rig::new(Editor::empty());
    file::answer(Some(path.clone()));
    file::answer(Some(fixtures().join("pmm1/rig3.pmd")));
    rig.run("menu:205").unwrap();
    assert_eq!(rig.shown(), None);
    assert_eq!(rig.editor.path, Some(path));
    assert_eq!(rig.editor.doc.models.len(), 1);
    assert!(rig.editor.doc.pmm.models[0].path.text.ends_with("rig3.pmd"));
}

#[test]
fn fit_rejects_cycles_without_touching_the_editor() {
    let project = Project::new();
    let path = project.write(&[("chain8.pmx", true)], |p| {
        let m = &mut p.models[0];
        m.bone_names.swap(0, 1);
        m.bone_keys.heads_mut()[0].next = 32;
        m.bone_keys
            .insert(
                32,
                BoneKey {
                    frame: 5,
                    next: 32,
                    ..m.bone_keys.heads()[1].clone()
                },
            )
            .unwrap();
    });
    let mut rig = menu(&path);
    let before = rig.saved();
    choose(&mut rig, FIT);
    assert!(!rig.status.is_empty());
    assert_eq!(rig.editor.path, None);
    assert_eq!(rig.saved(), before);
}

#[test]
fn fit_shifts_the_sparse_pool_when_a_head_is_added() {
    let project = Project::new();
    let path = project.write(&[("chain8.pmx", true)], |p| {
        let m = &mut p.models[0];
        m.bone_names.pop();
        m.bone_pose.pop();
        let mut heads = m.bone_keys.heads().to_vec();
        heads.pop();
        heads[0].next = 12;
        m.bone_keys = mds_formats::key_pool::KeyPool::new(m.bone_keys.capacity(), heads).unwrap();
        m.bone_keys
            .insert(
                12,
                BoneKey {
                    frame: 5,
                    next: 18,
                    ..m.bone_keys.heads()[1].clone()
                },
            )
            .unwrap();
        m.bone_keys
            .insert(
                18,
                BoneKey {
                    frame: 7,
                    previous: 12,
                    ..m.bone_keys.heads()[1].clone()
                },
            )
            .unwrap();
    });
    let mut rig = menu(&path);
    choose(&mut rig, FIT);
    assert_eq!(rig.editor.path, Some(path.clone()), "{}", rig.status);
    rig.editor.save().unwrap();
    let loaded = Editor::open(&path).unwrap();
    let keys = &loaded.doc.pmm.models[0].bone_keys;
    assert_eq!(keys.heads()[0].next, 13);
    assert_eq!(keys.get(13).unwrap().next, 19);
    assert_eq!(keys.get(19).unwrap().previous, 13);
    keys.validate_tracks().unwrap();
}

#[test]
fn fit_reorders_ik_and_outside_parent_channels_and_their_target_bones() {
    let project = Project::new();
    let path = project.write(&[("chain8_ik.pmx", true), ("chain8.pmx", true)], |p| {
        let m = &mut p.models[0];
        m.bone_names.swap(0, 8);
        assert_eq!(m.ik_bones, [8]);
        m.ik_bones[0] = 0;
        m.ik_pose[0] = 0;
        m.display_keys.heads_mut()[0].ik_enabled[0] = 0;
        assert_eq!(m.selector_bones, [-1, 0, 1, 8]);
        m.selector_pose[1] = [3, 5, -2, 0];
        m.display_keys.heads_mut()[0].selectors[1] = [-2, 0];
        let other = &mut p.models[1];
        other.selector_pose[0] = [2, 7, 0, 8];
        other.display_keys.heads_mut()[0].selectors[0] = [0, 8];
    });
    let mut rig = menu(&path);
    choose(&mut rig, FIT);
    assert_eq!(rig.editor.path, Some(path.clone()), "{}", rig.status);
    rig.editor.save().unwrap();
    let loaded = Editor::open(&path).unwrap();
    let m = &loaded.doc.pmm.models[0];
    assert_eq!(m.ik_bones, [8]);
    assert_eq!(m.ik_pose, [0]);
    assert_eq!(m.display_keys.heads()[0].ik_enabled, [0]);
    assert_eq!(m.selector_pose[3], [3, 5, -2, 0]);
    assert_eq!(m.display_keys.heads()[0].selectors[3], [-2, 0]);
    let other = &loaded.doc.pmm.models[1];
    assert_eq!(other.selector_pose[0], [2, 7, 0, 0]);
    assert_eq!(other.display_keys.heads()[0].selectors[0], [0, 0]);
}
