//! `model.edit_file`: what the dialogs of the "enhanced model" menu change in a model file.

use super::super::pose::{nothing_given, twice, Stand};
use super::super::{refused, Draft, Fail, Step};
use crate::agent::handles::{fail, Names};
use crate::agent::read::model::group_names;
use crate::agent::read::{file_fault, model_file, shared};
use crate::agent::sight::Sight;
use crate::agent::values::{dialog_radians, limit_radians};
use crate::edit::bodies::{self, Records};
use crate::scene;
use mds_agent::args;
use mds_agent::args::{Rule, Types};
use mds_agent::error::Code;
use mds_agent::spec::{
    Body, BodyEdit, BodyMode, BodyShape, Bone, EditKind, EnglishNames, Joint, JointEdit, Model,
    ToonFile,
};
use mds_doc::{Command, EnglishName, ModelFile};
use mds_formats::path::search;
use mds_formats::pmd::Rigid;
use mds_formats::text::decode_sjis;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::Path;

args! {
    /// モデルファイル側の英名、トゥーン、剛体、ジョイントを変える。PMM には入らない。PMD は model.save で書けるが、PMX の変更はこのセッションの間だけ残る
    pub struct ModelEditFile where [
        Rule::AnyOf(&["english", "toons", "bodies", "joints"]),
    ] {
        /// モデル
        model: Option<Model>,
        /// 英名
        english: Option<EnglishNames>,
        /// トゥーンの画像。PMD だけ
        toons: Option<Vec<ToonFile>>,
        /// 剛体の追加、変更、削除
        bodies: Option<Vec<BodyEdit>>,
        /// ジョイントの追加、変更、削除
        joints: Option<Vec<JointEdit>>,
    }
}

/// A PMD has 100 bytes for the name of a toon, 20 for most names, 50 for that of a group and 256
/// for the comment, each with a NUL.
const TOON: usize = 99;
const NAME: usize = 19;
const GROUP: usize = 49;
const COMMENT: usize = 255;

impl Step for ModelEditFile {
    const NAME: &'static str = "model.edit_file";
    const RETURNS: &'static str = "{counts:{english:int, toons:int, bodies_added:int, bodies_updated:int, bodies_deleted:int, joints_added:int, joints_updated:int, joints_deleted:int, joints_removed_with_body:int}, added:{bodies:[Body], joints:[Joint]}, saveable:bool}";
    fn outputs(types: &mut Types) {
        shared!(types: Body Joint);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        // OK in that dialog writes all bodies and joints as it holds them.
        let open = draft.tx.screen().edit.physics_scratch.is_some();
        if open && (self.bodies.is_some() || self.joints.is_some()) {
            let message = "人が物理モデルのダイアログを開いています。閉じるまで待ちます";
            return Err(fail(Code::UiBusy, "", message));
        }
        let model = Stand::new(draft, &self.model, "model", None)?.model;
        let mut counts = json!({ "english": 0, "toons": 0 });
        if let Some(names) = &self.english {
            counts["english"] = english(draft, model, names)?.into();
        }
        if let Some(given) = &self.toons {
            counts["toons"] = toons(draft, model, given)?.into();
        }
        let records = match self.bodies.is_some() || self.joints.is_some() {
            true => draft.tx.doc().models[model].physics_records(),
            false => Ok(Records::default()),
        };
        let records = records.map_err(|e| {
            let mut fault = fail(Code::UnsupportedFile, "model", "剛体を読めません");
            fault.detail = Some(e.to_string());
            fault
        })?;
        let mut parts = Parts::new(records);
        let sight = Sight::new(draft.tx.doc(), draft.handles);
        for (i, edit) in self.bodies.iter().flatten().enumerate() {
            parts.body(&sight, model, edit, &format!("bodies[{i}]"))?;
        }
        for (i, edit) in self.joints.iter().flatten().enumerate() {
            parts.joint(&sight, model, edit, &format!("joints[{i}]"))?;
        }
        let added = parts.finish(draft, &mut counts)?;
        if counts
            .as_object()
            .into_iter()
            .flatten()
            .any(|(_, n)| *n != 0)
        {
            draft.tx.bench().file_edited();
        }
        Ok(json!({
            "counts": counts,
            "added": added,
            "saveable": matches!(draft.tx.doc().models[model], ModelFile::Pmd(_)),
        }))
    }
}

/// Refuses a text that the window would cut or write with `?`.
fn fits(text: &str, limit: usize, at: &str) -> Result<(), Fail> {
    let wrong = |message: &str| {
        let mut e = fail(Code::BadArgs, at, message);
        *e = e.got(&json!(text));
        Err(e)
    };
    let lines = limit == COMMENT;
    let plain = |c: char| !c.is_control() || lines && matches!(c, '\n' | '\t');
    if !text.chars().all(plain) {
        return wrong("改行などの制御文字は使えません");
    }
    let (bytes, _, _) = encoding_rs::SHIFT_JIS.encode(text);
    if decode_sjis(&bytes) != text {
        return wrong("Shift_JIS にない文字があります");
    }
    if bytes.len() > limit {
        return wrong(&format!(
            "長すぎます。Shift_JIS で {limit} バイトまでです（今は {}）",
            bytes.len()
        ));
    }
    Ok(())
}

/// Returns how many names became other ones.
fn english(draft: &mut Draft, model: usize, given: &EnglishNames) -> Result<usize, Fail> {
    let sight = Sight::new(draft.tx.doc(), draft.handles);
    let file = &sight.doc().models[model];
    let now = file.english_names();
    let now = now.ok_or_else(|| refused("the model has no English names".into()))?;
    let mut set = Vec::new();
    if let Some(name) = &given.name {
        // The project has it, too, as much as it holds of it, and that is what was read. A short
        // one goes into a file that has another.
        let own = match file {
            ModelFile::Pmx(p) => Some(&p.name_en.text),
            ModelFile::Pmd(p) => {
                let names = p.extension.as_ref().and_then(|x| x.english.as_ref());
                names.map(|names| &names.name.text)
            }
            ModelFile::Missing => None,
        };
        let held = |own: &String| {
            let held = mds_doc::fixed_path(own).raw;
            let held = decode_sjis(held.split(|b| *b == 0).next().unwrap_or_default());
            held == *name || held.starts_with(name) && fits(name, NAME - 1, "").is_err()
        };
        let same = sight.doc().pmm.models[model].name_en.text == *name;
        let long = || fits(name, NAME, "").is_err();
        if !same || !own.is_some_and(|own| own == name || held(own)) && !long() {
            fits(name, NAME, "english.name")?;
            set.push((EnglishName::Model, name.clone()));
        }
    }
    if let Some(comment) = &given.comment {
        let comment = comment.replace("\r\n", "\n");
        if now.comment.replace("\r\n", "\n") != comment {
            fits(&comment, COMMENT, "english.comment")?;
            set.push((EnglishName::Comment, comment));
        }
    }
    let [bones, morphs, groups] = &now.lists;
    let mut seen = BTreeSet::new();
    let mut one = |names: &Names, name: &str, number, at: &str, field: &str| {
        let place = format!("{at}.{field}");
        let i = names.find(name, number).map_err(|e| placed(e, &place))?;
        if !seen.insert((field.to_owned(), i)) {
            return Err(twice(place, name));
        }
        Ok((i, place))
    };
    let fixed = |place: &str, message| Err(fail(Code::BadArgs, place, message));
    for (i, n) in given.bones.iter().flatten().enumerate() {
        let at = format!("english.bones[{i}]");
        let names = sight.bones(model);
        let (b, _) = one(names, &n.bone.0, n.bone.number(), &at, "bone")?;
        if bones.get(b) != Some(&n.name) {
            fits(&n.name, NAME, &format!("{at}.name"))?;
            set.push((EnglishName::Bone(b as u32), n.name.clone()));
        }
    }
    for (i, n) in given.morphs.iter().flatten().enumerate() {
        let at = format!("english.morphs[{i}]");
        let names = sight.morphs(model);
        let (m, place) = one(names, &n.morph.0, n.morph.number(), &at, "morph")?;
        // The list leaves out the first morph.
        let Some(old) = m.checked_sub(1).and_then(|m| morphs.get(m)) else {
            return match m {
                0 => fixed(&place, "先頭のモーフの英名は変えられません"),
                _ => fixed(
                    &place,
                    "表示枠にモーフが 1 個もない PMX では、モーフの英名を変えられません",
                ),
            };
        };
        if *old != n.name {
            fits(&n.name, NAME, &format!("{at}.name"))?;
            set.push((EnglishName::Morph(m as u32), n.name.clone()));
        }
    }
    // The names of a PMD end with a line feed.
    let names: Vec<&str> = group_names(file).into_iter().map(str::trim_end).collect();
    let names = Names::of("表示枠", names);
    for (i, n) in given.groups.iter().flatten().enumerate() {
        let at = format!("english.groups[{i}]");
        let number = n.group.strip_prefix('#').and_then(|n| n.parse().ok());
        let (g, _) = one(&names, n.group.trim_end(), number, &at, "group")?;
        if groups.get(g) != Some(&n.name) {
            fits(&n.name, GROUP, &format!("{at}.name"))?;
            set.push((EnglishName::Group(g as u32), n.name.clone()));
        }
    }
    let lists = [
        given.bones.is_some(),
        given.morphs.is_some(),
        given.groups.is_some(),
    ];
    if given.name.is_none() && given.comment.is_none() && lists == [false; 3] {
        return Err(nothing_given("english"));
    }
    let count = set.len();
    for (name, text) in set {
        let done = draft.tx.run(Command::SetEnglishName { name, text });
        done.map_err(|e| refused(e.to_string()))?;
    }
    Ok(count)
}

fn placed(mut e: Fail, at: &str) -> Fail {
    e.at = at.into();
    e
}

/// Returns how many files became other ones.
fn toons(draft: &mut Draft, model: usize, given: &[ToonFile]) -> Result<usize, Fail> {
    let doc = draft.tx.doc();
    let now = match &doc.models[model] {
        ModelFile::Pmd(p) => p.extension.as_ref().map(|x| &x.toon_textures),
        _ => {
            let message = "トゥーンを変えられるのは PMD だけです";
            return Err(fail(Code::UnsupportedFile, "toons", message));
        }
    };
    let now = now.ok_or_else(|| refused("the model has no toons".into()))?;
    let now: [String; 10] = std::array::from_fn(|i| now[i].text.clone());
    let file = model_file(doc, draft.tx.dir(), model);
    let folder = file.parent().unwrap_or(Path::new("."));
    let mut names = now.clone();
    let mut seen = BTreeSet::new();
    for (i, toon) in given.iter().enumerate() {
        if !seen.insert(toon.slot) {
            return Err(twice(format!("toons[{i}].slot"), &toon.slot.to_string()));
        }
        let default = format!("toon{:02}.bmp", toon.slot);
        let name = toon.file.as_ref().unwrap_or(&default);
        let at = format!("toons[{i}].file");
        let slot = &mut names[toon.slot as usize - 1];
        if name != slot {
            fits(name, TOON, &at)?;
        }
        // A model may come without the file it names, and that is what a reading gives back.
        if *name != default && name != slot {
            let there = || scene::has_toon(folder, name).then_some(());
            search(there).map_err(|e| {
                let mut e = file_fault(&at, Path::new(name), &e);
                if e.code == Code::File {
                    e.message = "モデルと同じフォルダーに、このファイルがありません".into();
                }
                e
            })?;
        }
        slot.clone_from(name);
    }
    let count = names.iter().zip(&now).filter(|(a, b)| a != b).count();
    if count > 0 {
        let done = draft.tx.bench().set_toons(&names);
        done.map_err(|e| refused(e.to_string()))?;
    }
    Ok(count)
}

/// The bodies and the joints of a model while an operation edits them. The numbers are those from
/// before it until [`Parts::finish`] deletes.
struct Parts {
    before: Records,
    now: Records,
    updated: [BTreeSet<usize>; 2],
    deleted: [BTreeSet<usize>; 2],
}

/// The place of the bodies and of the joints in the pairs above.
const BODIES: usize = 0;
const JOINTS: usize = 1;

impl Parts {
    fn new(records: Records) -> Parts {
        Parts {
            before: records.clone(),
            now: records,
            updated: Default::default(),
            deleted: Default::default(),
        }
    }

    /// One added before in the operation has no number yet, only a name.
    fn find_body(&self, body: &Body, at: &str) -> Result<usize, Fail> {
        let names = self.now.0.iter().map(|b| b.name.text.as_str()).collect();
        find(
            "剛体",
            names,
            self.before.0.len(),
            (&body.0, body.number()),
            at,
        )
    }

    fn find_joint(&self, joint: &Joint, at: &str) -> Result<usize, Fail> {
        let names = self.now.1.iter().map(|j| j.name.text.as_str()).collect();
        let known = self.before.1.len();
        find("ジョイント", names, known, (&joint.0, joint.number()), at)
    }

    fn delete(&mut self, list: usize, i: usize, name: &str, at: &str) -> Result<(), Fail> {
        if i >= [self.before.0.len(), self.before.1.len()][list] {
            let message = "同じ呼出しで足したものは消せません";
            return Err(fail(Code::BadArgs, at, message));
        }
        if self.updated[list].contains(&i) {
            return Err(changed_and_deleted(at));
        }
        match self.deleted[list].insert(i) {
            true => Ok(()),
            false => Err(twice(at.into(), name)),
        }
    }

    fn update(&mut self, list: usize, i: usize, at: &str) -> Result<(), Fail> {
        self.updated[list].insert(i);
        match self.deleted[list].contains(&i) {
            true => Err(changed_and_deleted(at)),
            false => Ok(()),
        }
    }

    fn body(&mut self, sight: &Sight, m: usize, edit: &BodyEdit, at: &str) -> Result<(), Fail> {
        let place = |field: &str| format!("{at}.{field}");
        let i = match (&edit.r#do, &edit.body) {
            (EditKind::Add, _) => {
                self.now.0.push(bodies::new_body(self.now.0.len()));
                self.now.0.len() - 1
            }
            (kind, body) => {
                let body = body.as_ref().expect("the rules ask for it");
                let i = self.find_body(body, &place("body"))?;
                if *kind == EditKind::Delete {
                    return self.delete(BODIES, i, &body.0, &place("body"));
                }
                self.update(BODIES, i, &place("body"))?;
                i
            }
        };
        let from = edit.copy_from.as_ref();
        let from = from.map(|from| self.find_body(from, &place("copy_from")));
        let from = from.transpose()?.map(|from| self.now.0[from].clone());
        let r = &mut self.now.0[i];
        if let Some(from) = &from {
            bodies::copy_body(r, from);
        }
        if let Some(name) = edit.name.as_ref().filter(|name| **name != r.name.text) {
            fits(name, NAME, &place("name"))?;
            bodies::set_name(&mut r.name, name);
        }
        if let Some(bone) = &edit.bone {
            r.bone = match bone {
                None => -1,
                Some(bone) => {
                    let found = find_bone(sight, m, bone, &place("bone"))?;
                    i16::try_from(found).map_err(|_| {
                        let message = "番号が 32767 を超えるボーンには付けられません";
                        fail(Code::BadArgs, &place("bone"), message)
                    })?
                }
            };
        }
        if let Some(shape) = &edit.shape {
            r.shape = match shape {
                BodyShape::Sphere => 0,
                BodyShape::Box => 1,
                BodyShape::Capsule => 2,
            };
        }
        size(r, edit, &place("size"))?;
        set_axes(&mut r.position, &edit.position);
        r.rotation = dialog_radians(edit.rotation_deg.unwrap_or_default(), r.rotation);
        if let Some(mode) = &edit.mode {
            r.mode = match mode {
                BodyMode::Bone => 0,
                BodyMode::Physics => 1,
                BodyMode::PhysicsAligned => 2,
            };
        }
        if let Some(group) = edit.group {
            r.group = group as u8 - 1;
        }
        if let Some(apart) = &edit.no_collide_groups {
            // The file keeps the groups that the body does collide with.
            r.mask = !apart.iter().fold(0, |mask, group| mask | 1 << (group - 1));
        }
        for (now, given) in [
            (&mut r.mass, edit.mass),
            (&mut r.linear_damping, edit.linear_damping),
            (&mut r.angular_damping, edit.angular_damping),
            (&mut r.restitution, edit.restitution),
            (&mut r.friction, edit.friction),
        ] {
            *now = given.unwrap_or(*now);
        }
        Ok(())
    }

    fn joint(&mut self, sight: &Sight, m: usize, edit: &JointEdit, at: &str) -> Result<(), Fail> {
        let place = |field: &str| format!("{at}.{field}");
        let i = match (&edit.r#do, &edit.joint) {
            (EditKind::Add, _) => {
                if self.now.0.is_empty() {
                    let message = "剛体が 1 個もないので、先に bodies で足します";
                    return Err(fail(Code::BadArgs, at, message));
                }
                self.now.1.push(bodies::new_joint(self.now.1.len()));
                self.now.1.len() - 1
            }
            (kind, joint) => {
                let joint = joint.as_ref().expect("the rules ask for it");
                let i = self.find_joint(joint, &place("joint"))?;
                if *kind == EditKind::Delete {
                    return self.delete(JOINTS, i, &joint.0, &place("joint"));
                }
                self.update(JOINTS, i, &place("joint"))?;
                i
            }
        };
        let from = edit.copy_from.as_ref();
        let from = from.map(|from| self.find_joint(from, &place("copy_from")));
        let from = from.transpose()?.map(|from| self.now.1[from].clone());
        let tied = [("body_a", &edit.body_a), ("body_b", &edit.body_b)].map(|(field, body)| {
            let body = body.as_ref();
            body.map(|body| self.find_body(body, &place(field)))
                .transpose()
        });
        let [a, b] = tied;
        let (a, b) = (a?, b?);
        let j = &mut self.now.1[i];
        if let Some(from) = &from {
            bodies::copy_joint(j, from);
        }
        if let Some(name) = edit.name.as_ref().filter(|name| **name != j.name.text) {
            fits(name, NAME, &place("name"))?;
            bodies::set_name(&mut j.name, name);
        }
        j.rigid_a = a.map_or(j.rigid_a, |a| a as u32);
        j.rigid_b = b.map_or(j.rigid_b, |b| b as u32);
        if let Some(bone) = &edit.at_bone {
            let bone = find_bone(sight, m, bone, &place("at_bone"))?;
            j.position = match &sight.doc().models[m] {
                ModelFile::Pmd(p) => p.bones[bone].position,
                ModelFile::Pmx(p) => p.bones[bone].position,
                ModelFile::Missing => j.position,
            };
        }
        let turned = |given: Option<[Option<f32>; 3]>| given.unwrap_or_default();
        j.rotation = dialog_radians(turned(edit.rotation_deg), j.rotation);
        j.rotation_min = limit_radians(turned(edit.rotation_min_deg), j.rotation_min);
        j.rotation_max = limit_radians(turned(edit.rotation_max_deg), j.rotation_max);
        for (now, given) in [
            (&mut j.position, &edit.position),
            (&mut j.translation_min, &edit.move_min),
            (&mut j.translation_max, &edit.move_max),
            (&mut j.spring_translation, &edit.spring_move),
            (&mut j.spring_rotation, &edit.spring_rotation),
        ] {
            set_axes(now, given);
        }
        // Without this it would be gone again with the body, and nothing would tell.
        for (field, body) in [("body_a", j.rigid_a), ("body_b", j.rigid_b)] {
            if self.deleted[BODIES].contains(&(body as usize)) {
                let message = "この呼出しで消す剛体にはつなげません。別の剛体を渡します";
                return Err(fail(Code::BadArgs, &place(field), message));
            }
        }
        Ok(())
    }

    /// Deletes what is to go, joints first, and gives the model its new lists. Returns the numbers
    /// that the added ones have then.
    fn finish(mut self, draft: &mut Draft, counts: &mut Value) -> Result<Value, Fail> {
        let was = [self.before.0.len(), self.before.1.len()];
        let added = [self.now.0.len() - was[0], self.now.1.len() - was[1]];
        fn updated<T: PartialEq>(old: &[T], new: &[T]) -> usize {
            old.iter().zip(new).filter(|(old, new)| old != new).count()
        }
        // None of them is to go.
        counts["bodies_updated"] = updated(&self.before.0, &self.now.0).into();
        counts["joints_updated"] = updated(&self.before.1, &self.now.1).into();
        let [bodies, joints] = &self.deleted;
        // An added record has no row of its own in the file.
        let mut rows = Some(was.map(|n| (0..n).collect()));
        for &j in joints.iter().rev() {
            bodies::remove_joint(&mut self.now, &mut rows, j);
        }
        let left = self.now.1.len();
        for &b in bodies.iter().rev() {
            bodies::remove_body(&mut self.now, &mut rows, b);
        }
        for (name, count) in [
            ("bodies_added", added[BODIES]),
            ("bodies_deleted", bodies.len()),
            ("joints_added", added[JOINTS]),
            ("joints_deleted", joints.len()),
            ("joints_removed_with_body", left - self.now.1.len()),
        ] {
            counts[name] = count.into();
        }
        let last = |all: usize, added: usize| -> Vec<String> {
            (all - added..all).map(|i| format!("#{i}")).collect()
        };
        let added = json!({
            "bodies": last(self.now.0.len(), added[BODIES]),
            "joints": last(self.now.1.len(), added[JOINTS]),
        });
        if self.now != self.before {
            let (rigids, joints) = self.now;
            let rows = rows.expect("filled above");
            let done = draft.tx.bench().set_bodies(rigids, joints, rows);
            done.map_err(|e| refused(e.to_string()))?;
        }
        Ok(added)
    }
}

fn changed_and_deleted(at: &str) -> Fail {
    let message = "この呼出しで消すものは変えられません。変更か削除のどちらかにします";
    fail(Code::BadArgs, at, message)
}

/// `known` of the `names` were there before the operation.
fn find(
    what: &'static str,
    mut names: Vec<&str>,
    known: usize,
    (name, number): (&str, Option<u32>),
    at: &str,
) -> Result<usize, Fail> {
    if number.is_some() {
        names.truncate(known);
    }
    let found = Names::of(what, names).find(name, number);
    found.map_err(|e| placed(e, at))
}

fn find_bone(sight: &Sight, model: usize, bone: &Bone, at: &str) -> Result<usize, Fail> {
    let found = sight.bones(model).find(&bone.0, bone.number());
    found.map_err(|e| placed(e, at))
}

fn set_axes(now: &mut [f32; 3], given: &Option<[Option<f32>; 3]>) {
    for (now, given) in now.iter_mut().zip(given.iter().flatten()) {
        *now = given.unwrap_or(*now);
    }
}

/// The dialog makes every size that the shape has at least 0.1.
fn size(r: &mut Rigid, edit: &BodyEdit, at: &str) -> Result<(), Fail> {
    let (axes, what) = match r.shape {
        0 => (1, "sphere は [半径]"),
        1 => (3, "box は [幅,高さ,奥行]"),
        _ => (2, "capsule は [半径,円柱部の高さ]"),
    };
    if let Some(given) = &edit.size {
        if given.len() != axes {
            let message = format!("大きさの数が形に合いません。{what} です");
            let mut e = fail(Code::BadArgs, at, &message);
            *e = e.got(&json!(given));
            return Err(e);
        }
        for (now, given) in r.size.iter_mut().zip(given) {
            *now = given.unwrap_or(*now);
        }
    }
    // The other shape may have left a size that this one has not used yet.
    if edit.shape.is_some() && r.size[..axes].iter().any(|v| *v < 0.1) {
        let message = format!("この形の大きさが 0.1 より小さいので、size も渡します。{what} です");
        return Err(fail(Code::BadArgs, at, &message));
    }
    Ok(())
}
