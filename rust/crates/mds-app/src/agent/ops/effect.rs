//! `effect.set`, `effect.assign`, `effect.reload`, `effect.load_mapping`, `effect.save_mapping`
//! and `effect.save_settings`. The others are readings.

use super::super::export::{Made, Work};
use super::super::handles::fail;
use super::load::not_there;
use super::{
    alone, export, is_free, step, Alone, Draft, Export, Fail, Op, Output, Plan, Stage, Step, When,
};
use crate::agent::edit::warning;
use crate::agent::read::effect::{choose, find, find_part, inactive, named, or_null};
use crate::agent::read::{file_fault, gpu, shared};
use crate::agent::values;
use crate::edit::{effect, load};
use crate::editor::Editor;
use crate::file::Pending;
use crate::ui::mme::settings;
use mds_agent::args;
use mds_agent::args::{Check, Nullable, Rule, Types};
use mds_agent::error::Code;
use mds_agent::spec::{
    EffectObject, EffectPath, EffectTarget, MappingOutPath, MappingPath, Offscreen,
};
use mds_mmert::emm;
use serde_json::{json, Value};
use std::io::Write;
use std::path::{Path, PathBuf};

pub(super) const OPS: &[Op] = &[
    alone::<EffectSet>(),
    step::<EffectAssign>(),
    alone::<EffectReload>(),
    step::<EffectLoadMapping>(),
    export::<EffectSaveMapping>(),
    export::<EffectSaveSettings>(),
];

const ONE_CHANGE: Rule = Rule::Check(Check {
    schema: r#"{"anyOf":[{"required":["file"]},{"required":["visible"]},{"required":["reset"],"properties":{"reset":{"const":true}}}]}"#,
    holds: |v| {
        let given = |name| v.get(name).is_some();
        given("file") || given("visible") || v["reset"] == true
    },
    message: "file、visible、reset:true のどれかを渡します",
});

const RESET_OR_FILE: Rule = Rule::Check(Check {
    schema: r#"{"not":{"required":["file","reset"],"properties":{"reset":{"const":true}}}}"#,
    holds: |v| v.get("file").is_none() || v["reset"] != true,
    message: "reset:true と file は、同時に渡せません",
});

args! {
    /// MME の有効、自動更新、割当の自動保存、検証の省略を、この起動の間だけ変える
    pub struct EffectSet where [
        Rule::AnyOf(&["enabled", "auto_reload", "auto_save_mapping", "skip_validation"]),
    ] {
        /// false ではエフェクトなしで描く。割当は残る
        enabled: Option<bool>,
        /// 画面で、変わったエフェクトのファイルを読み直す。画像と動画はいつも今のファイルで描く
        auto_reload: Option<bool>,
        /// project.save が隣に .emm も書く
        auto_save_mapping: Option<bool>,
        /// テクニックの検証を省く。次の描画から
        skip_validation: Option<bool>,
    }
    /// 物か材質にエフェクトを割り当てる、外す、隠す、既定に戻す。PMM には入らず、.emm に入る
    pub struct EffectAssign where [ONE_CHANGE, RESET_OR_FILE] {
        /// 対象。default は、reset と .emm の読込みが使う既定で、file だけを受ける
        targets: Vec<EffectTarget>,
        /// エフェクトのファイル。null で外す。Main では対象が表示にもなる
        file: Option<Nullable<EffectPath>>,
        /// 表示
        visible: Option<bool>,
        /// 既定に戻す。物の単位で、材質の指定も消える。visible はその後に効く
        reset: bool = false,
        /// この描画先での割当。省くと Main
        offscreen: Option<Offscreen>,
    }
    /// すべてのエフェクトを次の描画で読み直す。オフスクリーンの個別の指定は消える
    pub struct EffectReload {}
    /// 割当のファイルを読み込む。.emm は場面全体に重ね、.emd は targets の割当を置き換える
    pub struct EffectLoadMapping {
        /// 割当のファイル
        path: MappingPath,
        /// .emd を読み込む物。.emm では渡さない
        targets: Option<Vec<EffectObject>>,
    }
    /// Main の割当をファイルに保存する。.emm は場面全体、.emd は物 1 つ
    pub struct EffectSaveMapping {
        /// 書き出すファイル
        path: MappingOutPath,
        /// .emd に書く物。.emm では渡さない
        target: Option<EffectObject>,
        /// 既存ファイルを置き換える
        overwrite: bool = false,
    }
    /// 今の割当の自動保存と検証の省略を、次に起動する画面でも使うように MMEffect.ini に書く
    pub struct EffectSaveSettings {
        /// 既存ファイルを置き換える。ほかの設定は残る
        overwrite: bool = false,
    }
}

impl Alone for EffectSet {
    const NAME: &'static str = "effect.set";
    const RETURNS: &'static str = "{enabled:bool, auto_reload:bool, auto_save_mapping:bool, skip_validation:bool, active:bool, inactive_because?:str, changed:bool}";
    const WHEN: When = When::Always;

    fn run(self, stage: &mut Stage) -> Result<Value, Fail> {
        is_free(stage.editor)?;
        let mme = &mut stage.editor.mme;
        let was = mme.switches;
        let s = &mut mme.switches;
        s.enabled = self.enabled.unwrap_or(s.enabled);
        s.auto_reload = self.auto_reload.unwrap_or(s.auto_reload);
        s.auto_save = self.auto_save_mapping.unwrap_or(s.auto_save);
        s.skip_validation = self.skip_validation.unwrap_or(s.skip_validation);
        let now = *s;
        let because = inactive(mme, gpu(stage.gpu));
        if stage.conn.dry_run {
            mme.switches = was;
        }
        let mut out = json!({
            "enabled": now.enabled,
            "auto_reload": now.auto_reload,
            "auto_save_mapping": now.auto_save,
            "skip_validation": now.skip_validation,
            "active": because.is_none(),
            "changed": now != was,
        });
        if let Some(because) = because {
            out["inactive_because"] = because.into();
        }
        Ok(out)
    }
}

/// The fault `e` of the entry `i` of the argument `list`.
fn entry(list: &str, i: usize, mut e: Fail) -> Fail {
    e.at = match e.at.as_str() {
        "" => format!("{list}[{i}]"),
        inner => format!("{list}[{i}].{inner}"),
    };
    e
}

/// What each of `asked` is by `find`. None may come twice, or be missing.
fn each<T, K: PartialEq>(
    list: &str,
    asked: &[T],
    find: impl Fn(&T) -> Result<K, Fail>,
) -> Result<Vec<K>, Fail> {
    if asked.is_empty() {
        return Err(fail(Code::BadArgs, list, "対象を 1 つ以上渡します"));
    }
    let mut found = Vec::new();
    for (i, one) in asked.iter().enumerate() {
        let one = find(one).map_err(|e| entry(list, i, e))?;
        if found.contains(&one) {
            let e = fail(Code::BadArgs, "", "同じ対象が、前にもあります");
            return Err(entry(list, i, e));
        }
        found.push(one);
    }
    Ok(found)
}

impl Step for EffectAssign {
    const NAME: &'static str = "effect.assign";
    const RETURNS: &'static str = "{changed:bool, targets:[{target:EffectTarget, file:str|null, visible?:bool}], warnings:[Warning]}";
    const WHEN: When = When::Always;
    fn outputs(types: &mut Types) {
        shared!(types: EffectTarget);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let file = self.file.as_ref().map(|file| match file {
            Some(file) => file.0.as_str(),
            None => "",
        });
        if let Some(file) = file.filter(|file| !file.is_empty()) {
            let file = Path::new(file);
            mds_formats::path::read(file).map_err(|e| file_fault("file", file, &e))?;
        }
        let only_file = self.visible.is_none() && !self.reset && self.offscreen.is_none();
        let handles = &*draft.handles;
        let doc = draft.tx.doc();
        let rows = each("targets", &self.targets, |target| {
            let message = match target {
                EffectTarget::Default if only_file => return Ok(None),
                EffectTarget::Default => {
                    "default が受けるのは file だけです。visible、reset、offscreen とは渡せません"
                }
                EffectTarget::Part(part) => match find_part(handles, doc, part)? {
                    (_, s) if s >= 0 && self.reset => {
                        "reset は物の単位です。material なしで渡します"
                    }
                    row => return Ok(Some(row)),
                },
            };
            Err(fail(Code::BadArgs, "", message))
        })?;
        let (mme, doc) = draft.tx.effects();
        let tab = self.offscreen.as_ref();
        let tab = tab.map(|asked| choose(mme.declared(doc), asked));
        let tab = tab.transpose()?;
        let tab = tab.as_ref();
        let (mut results, mut unseen) = (Vec::new(), 0);
        for row in rows {
            let Some((o, s)) = row else {
                let file = file.unwrap_or_default();
                if mme.default != file {
                    mme.set_default(file.into());
                }
                results.push(json!({ "target": "default", "file": or_null(file) }));
                continue;
            };
            if self.reset {
                effect::reset(mme, doc, tab, o);
            }
            if let Some(file) = file {
                // One that is there already may read more than the caller.
                match effect::has(mme, tab, o, s, file) {
                    true if tab.is_none() && !file.is_empty() => {
                        effect::show(mme, None, o, s, true)
                    }
                    true => {}
                    false => effect::assign(mme, tab, o, s, file),
                }
            }
            if let Some(on) = self.visible {
                effect::show(mme, tab, o, s, on);
            }
            let visible = effect::shown(mme, doc, tab, o, s);
            unseen += u32::from(!visible && file.is_some_and(|file| !file.is_empty()));
            let mut target = named(handles, doc, o);
            if s >= 0 {
                target["material"] = s.into();
            }
            results.push(json!({
                "target": target,
                "file": or_null(&effect::assigned(mme, doc, tab, o, s).0),
                "visible": visible,
            }));
        }
        let off = !mme.switches.enabled;
        if tab.is_none() && file.is_some_and(|file| !file.is_empty() && !emm::keeps(file)) {
            let message = "パスに Shift_JIS にない文字か ; か # があり、.emm と .emd に正しく書けません。保存して開き直すと、この割当は戻りません";
            draft.warn("PATH_LOST", message, Some("file"));
        }
        if unseen > 0 {
            let message = "割り当てても隠れている対象があります。visible:true で表示になります";
            draft.warn("NOT_EFFECTIVE", message, Some("file"));
        }
        if off {
            let message =
                "エフェクトがオフなので、割り当てたものでは描きません。effect.set の enabled でオンにします";
            draft.warn("NOT_EFFECTIVE", message, None);
        }
        Ok(json!({ "targets": results }))
    }
}

impl Alone for EffectReload {
    const NAME: &'static str = "effect.reload";
    const RETURNS: &'static str = "{changed:bool, reloaded:int, offscreen_overrides_cleared:int}";
    const WHEN: When = When::Always;

    fn run(self, stage: &mut Stage) -> Result<Value, Fail> {
        let mme = &stage.editor.mme;
        let (reloaded, cleared) = (mme.loaded(), effect::overridden(mme, None));
        let cleared_now = stage.editor.transact(stage.conn, |tx| {
            effect::reload(tx.effects().0);
            Ok(())
        });
        cleared_now.map_err(|e| stage.refused(e))?;
        if !stage.is_dry() {
            stage.editor.mme.unload();
        }
        Ok(json!({
            "changed": reloaded > 0 || cleared > 0,
            "reloaded": reloaded,
            "offscreen_overrides_cleared": cleared,
        }))
    }
}

fn is_emd(path: &str) -> bool {
    let extension = Path::new(path).extension();
    extension.is_some_and(|e| e.eq_ignore_ascii_case("emd"))
}

impl Step for EffectLoadMapping {
    const NAME: &'static str = "effect.load_mapping";
    const RETURNS: &'static str = "{changed:bool, applied:int, unmatched:[str], missing_files:[str], default:str|null, warnings:[Warning]}";
    const WHEN: When = When::Always;

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        let path = Path::new(&self.path.0);
        load::read(path).map_err(|e| file_fault("path", &e.path, &e.error))?;
        let handles = &*draft.handles;
        let doc = draft.tx.doc();
        let objects = match (is_emd(&self.path.0), &self.targets) {
            (true, Some(targets)) => Some(each("targets", targets, |object| {
                find(handles, doc, object)
            })?),
            (true, None) => {
                let message = ".emd は、読み込む物を targets で渡します";
                return Err(fail(Code::BadArgs, "targets", message));
            }
            (false, Some(_)) => {
                let message = ".emm は場面全体なので、targets を渡せません";
                return Err(fail(Code::BadArgs, "targets", message));
            }
            (false, None) => None,
        };
        let (mme, doc) = draft.tx.effects();
        let before = mme.mapping();
        let applied = match objects {
            Some(objects) => effect::load_emd(mme, doc, path, &objects)
                .map(|missing| (objects.len(), Vec::new(), missing)),
            None => mme
                .load_mapping(doc, path, None)
                .map(|a| (a.objects, a.unmatched, a.missing)),
        };
        let (applied, unmatched, missing) = applied.map_err(|detail| {
            let mut e = fail(
                Code::UnsupportedFile,
                "path",
                "割当のファイルとして読めません",
            );
            *e = e.got(&json!(self.path.0));
            e.detail = Some(detail);
            e
        })?;
        mme.keep_access(&before);
        let default = or_null(&mme.default);
        let missing = not_there(draft, missing);
        Ok(json!({
            "applied": applied,
            "unmatched": draft.list("unmatched", unmatched),
            "missing_files": draft.list("missing_files", missing),
            "default": default,
        }))
    }
}

/// The warning that a mapping file does not give back `effects`.
pub(super) fn lost(mut effects: Vec<String>) -> Option<Value> {
    if effects.is_empty() {
        return None;
    }
    let message = format!("割当 {} 件は、書いた割当のファイルから戻りません。エフェクトか物のパスに Shift_JIS にない文字か ; か # があるか、同じファイルの物が複数あります", effects.len());
    let mut warning = warning("PATH_LOST", &message, None);
    effects.sort();
    effects.dedup();
    effects.truncate(10);
    warning["detail"] = effects.join("\n").into();
    Some(warning)
}

/// Writes `bytes` as the only file.
fn only(bytes: Vec<u8>) -> Work {
    Work::Now(Box::new(move |_: &Editor, pending: &mut Pending| {
        let write = |w: &mut std::io::BufWriter<std::fs::File>| {
            w.write_all(&bytes).map_err(|e| e.to_string())
        };
        pending.write(0, write).map_err(|e| e.to_string())
    }))
}

impl Export for EffectSaveMapping {
    const NAME: &'static str = "effect.save_mapping";
    const RETURNS: &'static str = "{written:[WritePath], path:WritePath, bytes:int, not_saved:{offscreen_overrides:int, hidden_only:bool}}";
    const WHEN: When = When::Always;
    fn outputs(types: &mut Types) {
        shared!(types: WritePath);
    }

    fn plan(self, plan: &Plan) -> Result<Output, Fail> {
        let object = match (is_emd(&self.path.0), &self.target) {
            (true, Some(object)) => {
                let found = find(plan.handles, &plan.editor.doc, object).map_err(|mut e| {
                    e.at = format!("target.{}", e.at);
                    e
                })?;
                Some(found)
            }
            (true, None) => {
                let message = ".emd は物 1 つの割当なので、target で渡します";
                return Err(fail(Code::BadArgs, "target", message));
            }
            (false, Some(_)) => {
                let message = ".emm は場面全体の割当なので、target を渡せません";
                return Err(fail(Code::BadArgs, "target", message));
            }
            (false, None) => None,
        };
        let path = PathBuf::from(self.path.0);
        Ok(Output {
            files: vec![path.clone()],
            overwrite: self.overwrite,
            project: None,
            make: Box::new(move |plan| {
                let (mme, doc) = (&plan.editor.mme, &plan.editor.doc);
                let (bytes, gone) = match object {
                    Some(o) => {
                        let bytes = effect::emd(mme, doc, o, &path);
                        let gone = effect::lost_in_emd(mme, o, &path, &bytes);
                        (bytes, gone)
                    }
                    None => (mme.save_emm(doc), mme.lost_in_emm(doc)),
                };
                let hidden = object.is_some_and(|o| {
                    let a = &mme.assignments[o];
                    a.effect.is_empty() && !a.shown
                });
                let mut result = json!({
                    "path": values::path(&path),
                    "bytes": bytes.len(),
                    "not_saved": {
                        "offscreen_overrides": effect::overridden(mme, object),
                        "hidden_only": hidden,
                    },
                });
                if let Some(warning) = lost(gone) {
                    result["warnings"] = json!([warning]);
                }
                Ok(Made {
                    work: only(bytes),
                    result,
                    after: None,
                })
            }),
        })
    }
}

impl Export for EffectSaveSettings {
    const NAME: &'static str = "effect.save_settings";
    const RETURNS: &'static str =
        "{written:[WritePath], path:WritePath, auto_save_mapping:bool, skip_validation:bool}";
    const WHEN: When = When::Always;
    fn outputs(types: &mut Types) {
        shared!(types: WritePath);
    }

    fn plan(self, _: &Plan) -> Result<Output, Fail> {
        let path = settings::path().ok_or_else(|| {
            let message = "プログラムのあるフォルダーが分からないので、設定を書けません";
            fail(Code::File, "", message)
        })?;
        Ok(Output {
            files: vec![path.clone()],
            overwrite: self.overwrite,
            project: None,
            make: Box::new(move |plan| {
                let switches = plan.editor.mme.switches;
                let bytes = settings::with(&path, &switches);
                let bytes = bytes.map_err(|e| file_fault("", &path, &e))?;
                let result = json!({
                    "path": values::path(&path),
                    "auto_save_mapping": switches.auto_save,
                    "skip_validation": switches.skip_validation,
                });
                Ok(Made {
                    work: only(bytes),
                    result,
                    after: None,
                })
            }),
        })
    }
}
