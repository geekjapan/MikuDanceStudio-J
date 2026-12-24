//! Opening a PMM for a session: what the caller says about its models, and what it is told of the
//! files that are not there.

use super::handles::fail;
use super::ops::{Mismatch, MissingModel};
use super::read::{file_fault, file_name, Source};
use super::{values, Fail};
use crate::editor::Editor;
use crate::file::{self, Opening};
use crate::mme;
use crate::scene::{read_model, resolve};
use mds_agent::error::Code;
use mds_agent::spec::{ModelFix, ModelFixAction};
use mds_doc::{Document, ModelFile, ProjectModel};
use mds_formats::path::{is_file, Access, Reason, Refusal};
use mds_formats::pmd::Pmd;
use mds_formats::pmm::Model;
use mds_formats::text::Sjis;
use mds_mmert::emm::NONE;
use serde_json::{json, Value};
use std::collections::{BTreeSet, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

/// `--project`: as the program opens the PMM of its command line, with the models that it names.
/// One with other names of as many bones and morphs is taken, and the names of the PMM stay.
pub fn plain(path: &Path, access: &Access) -> Result<(Editor, Source), Fail> {
    let (data, stamp) = read_file("", path)?;
    let dir = path.parent().unwrap_or(Path::new("."));
    let mut missing = Vec::new();
    let doc = file::load_with(&data, |stored| {
        let model = read_model(dir, stored).ok();
        if model.is_none() {
            missing.push(stored.to_owned());
        }
        model
    });
    // Before the fault of the load: a PMM 0001 does not load without its first model.
    if !missing.is_empty() {
        return Err(outside(path, access).unwrap_or_else(|| {
            let message = "PMM が使うモデルがありません。project.open の missing_model か models で扱いを決めます。中身は file.inspect で調べます";
            let mut e = fail(Code::File, "", message);
            *e = e.got(&values::path(path));
            e.detail = Some(missing.join("\n"));
            e
        }));
    }
    let doc = doc.map_err(|e| broken(e, path))?;
    let editor = ready(path, doc, false).map_err(|e| broken(e, path))?;
    Ok((editor, source(stamp, access)))
}

/// The scene of the PMM at `path`, for a session. `running` as in [`Opening::open`].
fn ready(path: &Path, doc: Document, running: bool) -> Result<Editor, String> {
    // The way to a frame follows the links without a look, and never comes back from a ring.
    for m in &doc.pmm.models {
        let of = |track: &'static str| move |e| format!("slot {}: {track} keys: {e}", m.slot);
        m.display_keys.check_links(true).map_err(of("display"))?;
        m.bone_keys.check_links(true).map_err(of("bone"))?;
        // MMD itself leaves a wrong way back when it moves the keys of the lips.
        m.morph_keys.check_links(false).map_err(of("morph"))?;
    }
    let wave = doc.pmm.wave.clone();
    let mut editor = Editor::open_document(path, doc, running)?;
    // The window forgets a sound that does not load, and a save would take it out of the file.
    if !wave.path.text.is_empty() {
        editor.doc.pmm.wave = wave;
    }
    let named = editor.doc.pmm.wave.path.text.clone();
    editor.doc.edit.lost_wave = editor.lacks_wave().then_some(named);
    // What the pose cannot be computed with, at any frame.
    let scene = &editor.physics.scene;
    for m in &scene.models {
        let iks = m.check_iks().and_then(|()| m.check_parents());
        iks.map_err(|e| format!("slot {}: {e}", m.slot))?;
        let keys = m.display_keys.track(0);
        let mut lost = keys.filter(|k| k.selectors.iter().any(|&link| !scene.has_parent(link)));
        if let Some(key) = lost.next() {
            let (frame, slot) = (key.frame, m.slot);
            return Err(format!(
                "slot {slot}: the outside parent of the key at frame {frame} is not there"
            ));
        }
    }
    // What a window does before it shows the first frame. Without it no bone is where the keys
    // put it. This pass is the only one until an edit.
    editor.physics.links_at_once = true;
    editor.pump(0)?;
    Ok(editor)
}

/// The bytes of the PMM that the caller named in `at`, and what tells them from other ones.
fn read_file(at: &str, path: &Path) -> Result<(Vec<u8>, u64), Fail> {
    let data = mds_formats::path::read(path).map_err(|e| file_fault(at, path, &e))?;
    let mut stamp = DefaultHasher::new();
    (path, data.len(), mds_formats::path::modified(path)).hash(&mut stamp);
    Ok((data, stamp.finish()))
}

fn source(stamp: u64, access: &Access) -> Source {
    let refused = access.take_refused().into_iter();
    Source {
        stamp,
        blocked: refused.map(|r| r.path).collect(),
    }
}

/// The fault of the models that a person would have to allow first, if there are such.
fn outside(project: &Path, access: &Access) -> Option<Fail> {
    // A name that only Windows can read is refused elsewhere, and no flag helps there.
    let denied =
        |r: &Refusal| r.reason == Reason::Outside || cfg!(windows) && r.reason == Reason::Name;
    let files = access.take_refused().into_iter().filter(denied);
    let files: Vec<_> = files.map(|r| r.path.display().to_string()).collect();
    if files.is_empty() {
        return None;
    }
    let message =
        "PMM が使うモデルが、読取りを許可したフォルダーの外です。起動時の --read-root で許可します";
    let mut e = fail(Code::PathDenied, "", message);
    *e = e.got(&values::path(project));
    e.detail = Some(files.join("\n"));
    Some(e)
}

/// A project that opened.
pub struct Found {
    pub editor: Editor,
    pub source: Source,
    /// The slot in the PMM, the name, and what became of it.
    pub models: Vec<(u8, String, &'static str)>,
    pub dropped: Vec<Dropped>,
    pub missing: Vec<Value>,
}

/// The tracks of a model that its file has no place for.
pub struct Dropped {
    pub slot: u8,
    pub tracks: Vec<String>,
    pub keys: usize,
}

/// A model that the arguments do not say enough about.
struct Problem {
    slot: u8,
    name: String,
    stored: String,
    /// The file that the caller gave for it.
    file: Option<PathBuf>,
    reason: Unfit,
}

enum Unfit {
    Missing,
    Unreadable,
    /// The names that only the PMM has and those that only the file has, of the bones and of the
    /// morphs.
    Mismatch([[Vec<String>; 2]; 2]),
}

enum Fate {
    Install(Box<ProjectModel>, &'static str),
    Skip,
}

/// A PMM, and what the caller says about its models.
pub struct Request<'a> {
    pub path: &'a Path,
    pub missing_model: MissingModel,
    pub mismatch: Mismatch,
    pub fixes: &'a [ModelFix],
}

impl<'a> Request<'a> {
    fn fix(&self, slot: u8) -> Option<&'a ModelFix> {
        self.fixes.iter().find(|fix| fix.slot == i64::from(slot))
    }

    /// The file that the caller gave for the model in `slot`.
    fn file(&self, slot: u8) -> Option<&'a Path> {
        let file = self.fix(slot)?.file.as_ref()?;
        Some(Path::new(&file.0))
    }

    /// Opens the project beside the scene of the session.
    pub fn open(&self, access: &Access) -> Result<Found, Fail> {
        let path = self.path;
        let (data, stamp) = read_file("path", path)?;
        access.take_refused();

        let (mut opening, replaced) = self.read(&data, access)?;
        let fates = self.fates(&opening, &replaced, access)?;
        let mut found = (Vec::new(), Vec::new());
        let mut index = 0;
        for (slot, fate) in fates {
            let saved = &opening.doc.pmm.models[index];
            let name = saved.name.text.clone();
            let action = match fate {
                None if replaced.contains(&slot) => "replaced",
                None => "loaded",
                Some(Fate::Skip) => {
                    let skipped = opening.doc.skip_pmm_model(slot);
                    skipped.map_err(|e| broken(e.to_string(), path))?;
                    found.0.push((slot, name, "skipped"));
                    continue;
                }
                Some(Fate::Install(model, action)) => {
                    found.1.extend(Dropped::of(saved, &model));
                    let installed = model.install(&mut opening.doc, index);
                    installed.map_err(|e| broken(e.to_string(), path))?;
                    action
                }
            };
            found.0.push((slot, name, action));
            index += 1;
        }

        let editor = ready(path, opening.doc, true).map_err(|e| broken(e, path))?;
        let source = source(stamp, access);
        Ok(Found {
            missing: missing_files(&editor, &source),
            editor,
            source,
            models: found.0,
            dropped: found.1,
        })
    }

    /// The document, and the slots of a PMM 0001 whose model the caller gave: that one cannot be
    /// read without its models.
    fn read(&self, data: &[u8], access: &Access) -> Result<(Opening, HashSet<u8>), Fail> {
        let dir = self.path.parent().unwrap_or(Path::new("."));
        let (mut problem, mut replaced) = (None, HashSet::new());
        let opening = Opening::read(self.path, data, |slot, name, stored| {
            let file = self.file(slot);
            let read = |file: &Path| Pmd::read(&mds_formats::path::read(file).ok()?).ok();
            if let Some(file) = file.filter(|file| read(file).is_some()) {
                replaced.insert(slot);
                return Some(file.to_string_lossy().into_owned());
            }
            let end = name.iter().position(|&b| b == 0).unwrap_or(name.len());
            problem = Some(Problem {
                slot,
                name: mds_formats::text::decode_sjis(&name[..end]),
                stored: stored.into(),
                reason: Unfit::unread(dir, stored, file),
                file: file.map(Path::to_owned),
            });
            None
        });
        // Before the fault of the load, which comes from the same.
        if let Some(problem) = problem {
            return Err(self.unsettled(vec![problem], true, access));
        }
        let opening = opening.map_err(|e| broken(e, self.path))?;
        Ok((opening, replaced))
    }

    /// What becomes of each model, or everything that the caller has to say first. `None`: it is
    /// there already, as in a PMM 0001.
    fn fates(
        &self,
        opening: &Opening,
        replaced: &HashSet<u8>,
        access: &Access,
    ) -> Result<Vec<(u8, Option<Fate>)>, Fail> {
        let saved = &opening.doc.pmm.models;
        self.check_fixes(opening, replaced)?;
        let (mut fates, mut problems) = (Vec::new(), Vec::new());
        for (i, (m, now)) in saved.iter().zip(&opening.doc.models).enumerate() {
            let action = self.fix(m.slot).and_then(|fix| fix.action);
            if action == Some(ModelFixAction::Skip) {
                fates.push((m.slot, Some(Fate::Skip)));
                continue;
            }
            if !matches!(now, ModelFile::Missing) {
                fates.push((m.slot, None));
                continue;
            }
            let file = self.file(m.slot);
            let model = opening.model(i, file, false).map(Box::new);
            let problem = |reason| Problem {
                slot: m.slot,
                name: m.name.text.clone(),
                stored: m.path.text.clone(),
                file: file.map(Path::to_owned),
                reason,
            };
            let fate = match (model, action, self.mismatch) {
                (Err(_), ..) if self.missing_model == MissingModel::Skip => Fate::Skip,
                (Err(_), ..) => {
                    let dir = self.path.parent().unwrap_or(Path::new("."));
                    problems.push(problem(Unfit::unread(dir, &m.path.text, file)));
                    continue;
                }
                (Ok(model), ..) if model.matches(m) => {
                    let action = if file.is_some() { "replaced" } else { "loaded" };
                    Fate::Install(model, action)
                }
                (Ok(model), Some(ModelFixAction::Fit), _) | (Ok(model), _, Mismatch::Fit) => {
                    Fate::Install(model, "fitted")
                }
                (Ok(_), _, Mismatch::Skip) => Fate::Skip,
                (Ok(model), _, Mismatch::Error) => {
                    problems.push(problem(Unfit::mismatch(m, model.loaded())));
                    continue;
                }
            };
            fates.push((m.slot, Some(fate)));
        }
        match problems.is_empty() {
            true => Ok(fates),
            false => Err(self.unsettled(problems, false, access)),
        }
    }

    /// Refuses a word on a model that would not be heard.
    fn check_fixes(&self, opening: &Opening, replaced: &HashSet<u8>) -> Result<(), Fail> {
        let models = &opening.doc.pmm.models;
        let mut slots = BTreeSet::new();
        for (i, fix) in self.fixes.iter().enumerate() {
            let at = format!("models[{i}].slot");
            let there = models.iter().position(|m| i64::from(m.slot) == fix.slot);
            let Some(there) = there else {
                let mut e = fail(Code::NotFound, &at, "PMM にこの番号のモデルがありません");
                let known = models.iter().take(20).map(|m| m.slot.to_string());
                *e = e.got(&json!(fix.slot)).candidates(known);
                return Err(e);
            };
            if !slots.insert(fix.slot) {
                let mut e = fail(Code::BadArgs, &at, "同じ番号が 2 回あります");
                *e = e.got(&json!(fix.slot));
                return Err(e);
            }
            let read = !matches!(opening.doc.models[there], ModelFile::Missing);
            if fix.file.is_some() && read && !replaced.contains(&models[there].slot) {
                let message = "古い版の PMM では、見つかったモデルを別のファイルに替えられません";
                return Err(fail(Code::BadArgs, &format!("models[{i}].file"), message));
            }
        }
        Ok(())
    }

    /// The answer about `problems`; `old`: of a PMM 0001.
    fn unsettled(&self, problems: Vec<Problem>, old: bool, access: &Access) -> Fail {
        if let Some(e) = outside(self.path, access) {
            return e;
        }
        let any = |of: fn(&Unfit) -> bool| problems.iter().any(|p| of(&p.reason));
        let (code, message) = if any(|r| matches!(r, Unfit::Missing)) {
            (
                Code::File,
                match old {
                    true => "PMM が使うモデルがありません。この古い版は、モデルなしでは読めません。project.open の models に file を渡します。中身は file.inspect で調べます",
                    false => "PMM が使うモデルがありません。project.open の missing_model か models で扱いを決めます。中身は file.inspect で調べます",
                },
            )
        } else if any(|r| matches!(r, Unfit::Unreadable)) {
            (
                Code::UnsupportedFile,
                "PMM が使うモデルを読めません。project.open の missing_model か models で扱いを決めます",
            )
        } else {
            (
                Code::NeedsConfirmation,
                "PMM が使うモデルの、ボーンかモーフの並びが違います。project.open の mismatch か models で扱いを決めます",
            )
        };
        let mut e = fail(code, "", message);
        *e = e.got(&values::path(self.path));
        let listed = (100 / problems.len()).min(20);
        let list: Vec<_> = problems.iter().map(|p| p.show(listed)).collect();
        e.detail = Some(json!(list).to_string());
        e
    }
}

impl Unfit {
    fn unread(dir: &Path, stored: &str, file: Option<&Path>) -> Unfit {
        let there = match file {
            Some(file) => is_file(file),
            None => is_file(&resolve(dir, stored)),
        };
        match there {
            true => Unfit::Unreadable,
            false => Unfit::Missing,
        }
    }

    fn mismatch(saved: &Model, file: &Model) -> Unfit {
        let both = |of: fn(&Model) -> &Vec<Sjis>| {
            let names = [saved, file].map(|m| of(m).iter().map(|n| &*n.text));
            let known = names.clone().map(HashSet::<&str>::from_iter);
            let [pmm, file] = names;
            [
                pmm.filter(|n| !known[1].contains(n))
                    .map(Into::into)
                    .collect(),
                file.filter(|n| !known[0].contains(n))
                    .map(Into::into)
                    .collect(),
            ]
        };
        Unfit::Mismatch([both(|m| &m.bone_names), both(|m| &m.morph_names)])
    }
}

impl Problem {
    /// With up to `listed` names of each kind.
    fn show(&self, listed: usize) -> Value {
        let mut out = json!({ "slot": self.slot, "name": self.name, "stored_path": self.stored });
        if let Some(file) = &self.file {
            out["file"] = values::path(file);
        }
        out["reason"] = match &self.reason {
            Unfit::Missing => "missing",
            Unfit::Unreadable => "unreadable",
            Unfit::Mismatch(names) => {
                let first = |names: &[String]| json!(&names[..names.len().min(listed)]);
                for (of, [pmm, file]) in ["bones", "morphs"].into_iter().zip(names) {
                    out[of] = json!({ "only_in_pmm": first(pmm), "only_in_file": first(file) });
                }
                "mismatch"
            }
        }
        .into();
        out
    }
}

impl Dropped {
    fn of(saved: &Model, model: &ProjectModel) -> Option<Dropped> {
        let [bones, morphs] = model.dropped(saved);
        let mut tracks = Vec::new();
        let mut keys = 0;
        for i in bones {
            tracks.push(format!("bone:{}", saved.bone_names[i].text));
            keys += saved.bone_keys.track(i as u32).count();
        }
        for i in morphs {
            tracks.push(format!("morph:{}", saved.morph_names[i].text));
            keys += saved.morph_keys.track(i as u32).count();
        }
        (!tracks.is_empty()).then_some(Dropped {
            slot: saved.slot,
            tracks,
            keys,
        })
    }
}

fn broken(detail: String, path: &Path) -> Fail {
    let mut e = fail(Code::UnsupportedFile, "", "場面を開けません");
    *e = e.got(&values::path(path));
    e.detail = Some(detail);
    e
}

/// The files that the scene names and does without. One that may not be read is in `blocked`.
pub fn missing_files(editor: &Editor, source: &Source) -> Vec<Value> {
    let (p, assets) = (&editor.doc.pmm, &editor.assets);
    let mut files: Vec<(&str, &str)> = Vec::new();
    let accessories = p.accessories.iter().zip(&assets.accessories);
    let lost = accessories.filter(|(_, mesh)| mesh.is_none());
    files.extend(lost.map(|(a, _)| ("accessory", &*a.path.text)));
    if editor.lacks_wave() {
        files.push(("wave", &p.wave.path.text));
    }
    for (kind, b, loaded) in [
        ("movie", &p.avi, assets.movie.is_some()),
        ("picture", &p.picture, assets.picture.is_some()),
    ] {
        if b.enabled != 0 && !b.path.text.is_empty() && !loaded {
            files.push((kind, &b.path.text));
        }
    }
    let effects = editor.mme.assignments.iter();
    let effects: BTreeSet<&str> = effects
        .flat_map(|a| std::iter::once(&a.effect).chain(a.subsets.values()))
        .map(String::as_str)
        .filter(|effect| !effect.is_empty() && *effect != NONE)
        .filter(|effect| !is_file(&mme::effect_file(editor.mme.dir(), effect)))
        .collect();
    files.extend(effects.into_iter().map(|file| ("effect", file)));
    let of_models = assets.meshes.iter().flat_map(|m| m.missing_textures());
    let of_accessories = assets.accessories.iter().flatten();
    let of_accessories = of_accessories.flat_map(|m| m.missing_textures());
    let textures: BTreeSet<&str> = of_models.chain(of_accessories).collect();
    files.extend(textures.into_iter().map(|file| ("texture", file)));

    let blocked = source.blocked.iter().filter_map(|path| path.file_name());
    let blocked: HashSet<_> = blocked.map(|name| name.to_string_lossy()).collect();
    files.retain(|(_, file)| !blocked.contains(file_name(file)));
    let files = files.into_iter();
    files
        .map(|(kind, file)| json!({ "kind": kind, "file": file }))
        .collect()
}
