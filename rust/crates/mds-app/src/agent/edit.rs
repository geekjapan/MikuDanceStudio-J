//! What the operations of one `edit` work on, and how several of them run as one.

use super::handles::{fail, Handles, Names};
use super::job::Jobs;
use super::read::physics::World;
use super::read::scene::{Screen, ShadowMap, Sound};
use super::read::{gpu, name_blocked, size, Gpu, Source};
use super::session::Visitor;
use super::Fail;
use crate::editor::Editor;
use crate::revision::Conn;
use crate::transact::{Refused, Tx};
use crate::ui::view;
use mds_agent::error::Code;
use mds_doc::scope::Scope;
use mds_doc::value::Value as Shown;
use mds_doc::Document;
use mds_formats::path::Access;
use mds_media::wav::Wave;
use serde_json::{json, Value};
use std::cell::OnceCell;
use std::path::PathBuf;
use std::sync::Arc;

/// The scene as the steps so far left it. Nothing of it is in the editor before the last one.
pub struct Draft<'a, 'd, 'b> {
    pub tx: &'a mut Tx<'d>,
    pub handles: &'a mut Handles,
    pub beside: &'a mut Beside<'b>,
    pub warnings: Vec<Value>,
    /// What this step was not allowed to read, so far.
    blocked: Vec<PathBuf>,
}

/// What the steps of one edit know and set besides the document.
pub struct Beside<'a> {
    access: &'a Access,
    gpu: &'a OnceCell<Option<Gpu>>,
    /// The sound of the scene. The edit loads it again when it is done.
    pub wave: Option<Arc<Wave>>,
    pub playing: bool,
    /// Whether the scene is that of a window.
    pub live: bool,
    /// The frame on screen, that of the playhead while playing.
    pub frame: u32,
    /// Whether the scene draws through effects.
    pub effects: bool,
    /// These hold from the end of the edit on.
    pub sound: Sound,
    pub screen: Screen,
    pub shadow_map: ShadowMap,
    pub world: World,
    /// The characters that the lists of names of all steps may still fill.
    room: usize,
}

/// Of the 40,000 characters of an answer.
pub const NAMES: usize = 20_000;

impl Beside<'_> {
    pub fn gpu(&self) -> Option<&Gpu> {
        gpu(self.gpu)
    }

    fn shown(&self) -> (Sound, Screen, ShadowMap, World) {
        (self.sound, self.screen, self.shadow_map, self.world)
    }
}

impl Draft<'_, '_, '_> {
    pub fn warn(&mut self, code: &str, message: &str, at: Option<&str>) {
        let at = at.map(Into::into);
        self.warnings.push(warning(code, message, at));
    }

    /// Tells that what the step set on screen is not in a picture.
    pub fn not_drawn(&mut self) {
        let message =
            "絵はキーから描くので、登録していないこの値は写りません。frame を渡すとキーになります";
        self.warn("NOT_DRAWN", message, None);
    }

    /// The files that this step was not allowed to read so far.
    pub fn blocked(&mut self) -> &[PathBuf] {
        let refused = self.beside.access.take_refused();
        self.blocked.extend(refused.into_iter().map(|r| r.path));
        &self.blocked
    }

    /// `names` for the list `at` of the result, as many as the answer has room for.
    pub fn list(&mut self, at: &str, names: Vec<String>) -> Value {
        let (list, cut) = fitting(at, names, &mut self.beside.room);
        self.warnings.extend(cut);
        list
    }
}

/// `names` for the list `at` of a result, as many as fit in `room` characters, and a warning when
/// that is not all.
fn fitting(at: &str, names: Vec<String>, room: &mut usize) -> (Value, Option<Value>) {
    let shown = names.iter().take_while(|name| {
        let length = size(&json!(name)) + 1;
        let fits = length <= *room;
        *room = if fits { *room - length } else { 0 };
        fits
    });
    let shown = shown.count();
    let cut = (shown < names.len()).then(|| {
        let message = format!(
            "{at} は全部で {} 件です。先頭の {shown} 件です",
            names.len()
        );
        warning("TRUNCATED", &message, Some(at.into()))
    });
    (json!(names[..shown]), cut)
}

/// The editor, for an operation that is the only one of its edit.
pub struct Stage<'a> {
    pub editor: &'a mut Editor,
    pub egui: &'a egui::Context,
    pub gpu: &'a OnceCell<Option<Gpu>>,
    pub conn: &'a mut Conn,
    /// Kept only when the edit is.
    pub handles: Handles,
    pub access: &'a Access,
    /// What came from which file, each from its revision on.
    pub sources: &'a [(u64, Source)],
    /// Set when the scene is from another file now.
    pub source: Option<Source>,
    /// Set to end the session.
    pub closing: bool,
    /// Set when the operation has made the passes of the window itself.
    pub passed: bool,
    /// How many milliseconds the last pass of `playback.advance` came after its exact time, as
    /// passes come at whole ones.
    pub late: &'a mut f64,
    pub jobs: &'a mut Jobs,
    pub warnings: Vec<Value>,
    /// The scene is that of a window, and a person works in it.
    pub visitor: Option<&'a Visitor>,
}

impl Stage<'_> {
    pub fn is_dry(&self) -> bool {
        self.conn.dry_run
    }

    pub fn warn(&mut self, code: &str, message: &str, at: &str) {
        self.warnings.push(warning(code, message, Some(at.into())));
    }

    /// `names` for the list `at` of the result, as many as `room` holds, which is [`NAMES`] for the
    /// whole answer.
    pub fn list(&mut self, at: &str, names: Vec<String>, room: &mut usize) -> Value {
        let (list, cut) = fitting(at, names, room);
        self.warnings.extend(cut);
        list
    }

    pub fn refused(&self, refused: Refused) -> Fail {
        why(refused, self.editor, &self.handles)
    }
}

pub fn warning(code: &str, message: &str, at: Option<String>) -> Value {
    let mut warning = json!({ "code": code, "message": message });
    if let Some(at) = at {
        warning["at"] = at.into();
    }
    warning
}

pub type Step = Box<dyn FnOnce(&mut Draft) -> Result<Value, Fail>>;

/// Runs all of `steps`, or changes nothing and says which one failed, if it was one.
pub fn steps(stage: &mut Stage, steps: Vec<Step>) -> Result<Vec<Value>, (Option<usize>, Fail)> {
    let mut failed = None;
    let sound = Sound::of(stage.egui, stage.editor);
    let screen = Screen::of(stage.egui, stage.editor);
    let world = World::of(stage.editor);
    let shadow_map = ShadowMap::of(stage.editor);
    let mut beside = Beside {
        access: stage.access,
        gpu: stage.gpu,
        wave: stage.editor.wave.clone(),
        playing: stage.editor.playing(),
        live: stage.visitor.is_some(),
        frame: stage.editor.shown_frame(),
        effects: stage.editor.mme.active(),
        sound,
        screen,
        world,
        shadow_map,
        room: NAMES,
    };
    let shadow_color = view::shadow_color_window(stage.egui).filter(|_| stage.visitor.is_some());
    let handles = &mut stage.handles;
    let done = stage.editor.transact(stage.conn, |tx| {
        let mut results = Vec::new();
        for (i, step) in steps.into_iter().enumerate() {
            let before = beside.shown();
            let mut draft = Draft {
                tx: &mut *tx,
                handles: &mut *handles,
                beside: &mut beside,
                warnings: Vec::new(),
                blocked: Vec::new(),
            };
            let done = step(&mut draft);
            draft.blocked();
            let (mut warnings, blocked) = (draft.warnings, draft.blocked);
            let mut result = done.map_err(|e| {
                failed = Some((Some(i), e));
                String::new()
            })?;
            let lost = tx.dropped().len();
            if lost > 0 {
                let message = format!("画面上の値 {lost} 個は、キーに登録しなかったので残りません");
                warnings.push(warning("NOT_KEPT", &message, None));
            }
            if !blocked.is_empty() {
                let (named, cut) = name_blocked(blocked);
                result["blocked"] = named;
                warnings.extend(cut.map(|m| warning("TRUNCATED", &m, Some("blocked".into()))));
            }
            let holds = beside.screen.shadow_gray != screen.shadow_gray;
            if let Some(window) = shadow_color.filter(|_| holds) {
                failed = Some((Some(i), in_hand(window)));
                return Err(String::new());
            }
            result["changed"] = (tx.close()? || beside.shown() != before).into();
            result["warnings"] = warnings.into();
            results.push(result);
        }
        Ok(results)
    });
    let results = done.map_err(|refused| match (refused, failed) {
        (Refused::Failed(_), Some(failed)) => failed,
        (refused, _) => (None, stage.refused(refused)),
    })?;
    if !stage.is_dry() {
        if beside.sound != sound {
            beside.sound.set(stage.egui);
        }
        if beside.screen != screen {
            beside.screen.set(stage.egui, stage.editor);
        }
        beside.shadow_map.set(stage.editor);
        if beside.world != world {
            let set = beside.world.set(stage.editor);
            set.map_err(|e| (None, stage.refused(Refused::Failed(e))))?;
        }
    }
    Ok(results)
}

/// Why nothing may be edited now.
pub fn busy(editor: &Editor) -> Option<Fail> {
    let (code, message) = if editor.recording.is_some() {
        (Code::Recording, "録画が終わるまで待ちます")
    } else if editor.held {
        (Code::UiBusy, "人が操作しています。終わるまで待ちます")
    } else if editor.playing() {
        (Code::Playing, "再生が止まるまで待ちます")
    } else {
        return None;
    };
    Some(fail(code, "", message))
}

/// Why nothing that the open `window` holds may be edited now.
pub fn in_hand(window: &str) -> Fail {
    let message =
        format!("「{window}」の窓が開いています。閉じるまで、その窓が持つ値は変えられません");
    fail(Code::UiBusy, "", &message)
}

pub fn why(refused: Refused, editor: &Editor, handles: &Handles) -> Fail {
    let with = |code, message, detail| {
        let mut e = fail(code, "", message);
        e.detail = Some(detail);
        e
    };
    match refused {
        Refused::Busy => busy(editor).unwrap_or_else(|| fail(Code::Busy, "", "今は編集できません")),
        Refused::Conflict(scopes) => {
            let message = "読んだ後に、ほかの人が変えたものがあります。読み直し、その応答の base を edit に渡します";
            let mut e = fail(Code::Conflict, "", message);
            let names = scopes.iter().map(|s| scope_name(*s, &editor.doc, handles));
            let mut names: Vec<String> = names.collect();
            names.dedup();
            *e = e.candidates(names.into_iter().take(20));
            e
        }
        Refused::InHand(window) => in_hand(window),
        Refused::Failed(detail) => with(Code::File, "場面を変えられません", detail),
        Refused::Panicked(detail) => {
            let message = "処理の途中で異常が起きました。同じ呼出しは、また失敗します";
            with(Code::Internal, message, detail)
        }
    }
}

/// What a caller has to read again, as it writes it itself.
pub fn scope_name(scope: Scope, doc: &Document, handles: &Handles) -> String {
    let model = |slot| handles.model(slot).unwrap_or(format!("slot {slot}"));
    let accessory = |slot| handles.accessory(slot).unwrap_or(format!("slot {slot}"));
    let of = |slot, line: &dyn Fn(usize) -> String| {
        let index = doc.pmm.models.iter().position(|m| m.slot == slot);
        format!("{} {}", model(slot), index.map_or("".into(), line))
    };
    let bone = |slot, bone: u32| {
        of(slot, &|m| {
            format!("bone:{}", Names::bones(doc, m).label(bone as usize))
        })
    };
    match scope {
        Scope::Objects => "objects".into(),
        Scope::Model(slot) => model(slot),
        Scope::Accessory(slot) | Scope::Shown(Shown::Accessory(slot)) => accessory(slot),
        Scope::Camera | Scope::Shown(Shown::Camera) => "camera".into(),
        Scope::Shown(Shown::View | Shown::Reference) => "view".into(),
        Scope::Light | Scope::Shown(Shown::Light) => "light".into(),
        Scope::SelfShadow | Scope::Shown(Shown::SelfShadow) => "shadow".into(),
        Scope::Gravity | Scope::Shown(Shown::Gravity) => "gravity".into(),
        Scope::Media => "media".into(),
        Scope::Settings => "settings".into(),
        Scope::Playback => "playback".into(),
        Scope::KeyOptions => "keys.options".into(),
        Scope::Effects => "effects".into(),
        Scope::Shown(Shown::Bone(slot, i)) => bone(slot, i),
        Scope::Shown(Shown::Morph(slot, i)) => of(slot, &|m| {
            format!("morph:{}", Names::morphs(doc, m).label(i as usize))
        }),
        Scope::Shown(Shown::Ik(slot, _) | Shown::Parent(slot, _) | Shown::Visible(slot)) => {
            of(slot, &|_| "display".into())
        }
    }
}
