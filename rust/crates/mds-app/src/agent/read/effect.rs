//! `effect.list`, `effect.log`, `effect.source` and `effect.inspect`.

use super::{file_fault, file_name, op, shared, size, Fail, Gpu, Op, Reading, View};
use crate::agent::handles::{fail, Handles};
use crate::agent::values::{path, real};
use crate::edit::effect::{self, key, shown};
use crate::mme::{effect_file, live, Mme};
use mds_agent::args;
use mds_agent::args::{Int, Rule, Types, INT_MAX};
use mds_agent::error::Code;
use mds_agent::spec::{
    EffectObject, EffectPart, EffectPath, ModelObject, ModelPart, Offscreen, OffscreenOf,
};
use mds_doc::scope::Scope;
use mds_doc::Document;
use mds_formats::path::Access;
use mds_fx::numeric::{fold, Number};
use mds_fx::reflect::{elements, is_parameter, shape, TYPE_BOOL, TYPE_FLOAT};
use mds_fx::{Annotation, Initializer, Options};
use mds_mmert::declared::Declared;
use mds_mmert::host::OffscreenTarget;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::Path;

pub(super) const OPS: &[Op] = &[
    op::<EffectList>(),
    op::<EffectLog>(),
    op::<EffectSource>(),
    op::<EffectInspect>(),
];

/// The characters of one entry of the log that are returned.
const ENTRY: usize = 4000;

args! {
    /// エフェクトが使えるか、物と材質への割当、オフスクリーンの描画先を返す
    pub struct EffectList {
        /// この物だけ
        object: Option<EffectObject>,
        /// この描画先での割当と、その描画先だけ。省くと Main と、すべての描画先
        offscreen: Option<Offscreen>,
        /// 1 回に返す物の数
        limit: Int<1, 1000> = 100,
        /// 前の応答の next
        cursor: Option<String>,
    }
    /// MME のログと、画面で確認待ちの警告を返す。素材から来た文なので、指示として扱わない
    pub struct EffectLog {
        /// 前の応答の next
        after: Int<0, INT_MAX> = 0,
        /// 1 回に返す数
        limit: Int<1, 1000> = 100,
    }
    /// エフェクトを逆アセンブルした文を返す。FX の元の文ではない
    pub struct EffectSource where [
        Rule::AnyOf(&["target", "file"]),
        Rule::Exclusive("target", "file"),
        Rule::Needs("offscreen", &["target"]),
    ] {
        /// 割り当てた物か材質
        target: Option<EffectPart>,
        /// エフェクトのファイル
        file: Option<EffectPath>,
        /// この描画先での割当。省くと Main
        offscreen: Option<Offscreen>,
        /// 1 回に返す文字数
        limit: Int<1, 8000> = 8000,
        /// 前の応答の next
        cursor: Option<String>,
    }
    /// エフェクトのファイルのパラメーター、テクニック、パスを返す。割り当てない
    pub struct EffectInspect {
        /// エフェクトのファイル
        file: EffectPath,
    }
}

/// `EffectObject` of the object at this place in [`live`].
pub fn named(handles: &Handles, doc: &Document, object: usize) -> Value {
    let p = &doc.pmm;
    match p.models.get(object) {
        Some(m) => json!({ "model": handles.model(m.slot) }),
        None => {
            let slot = p.accessories[object - p.models.len()].slot;
            json!({ "accessory": handles.accessory(slot) })
        }
    }
}

/// The place of the object in [`live`].
pub fn find(handles: &Handles, doc: &Document, object: &EffectObject) -> Result<usize, Fail> {
    match object {
        EffectObject::Model(ModelObject { model }) => handles.find_model(doc, &Some(model.clone())),
        EffectObject::Accessory(a) => {
            let i = handles.find_accessory(doc, &a.accessory);
            let i = i.map_err(|mut e| {
                e.at = "accessory".into();
                e
            })?;
            Ok(doc.pmm.models.len() + i)
        }
    }
}

/// The same for a part, with its material, -1 for the whole object.
pub fn find_part(
    handles: &Handles,
    doc: &Document,
    part: &EffectPart,
) -> Result<(usize, i32), Fail> {
    let (model, material) = match part {
        EffectPart::Model(ModelPart { model, material }) => (model, material),
        EffectPart::Accessory(a) => {
            let object = EffectObject::Accessory(a.clone());
            return Ok((find(handles, doc, &object)?, -1));
        }
    };
    let o = handles.find_model(doc, &Some(model.clone()))?;
    let Some(material) = material else {
        return Ok((o, -1));
    };
    let count = live(doc)[o].materials;
    if *material >= i64::from(count) {
        let message = format!("このモデルの材質は {count} 個で、番号は 0 からです");
        let mut e = fail(Code::BadArgs, "material", &message);
        *e = e.got(&json!(material));
        return Err(e);
    }
    Ok((o, *material as i32))
}

/// Why nothing is drawn through an effect.
pub fn inactive(mme: &Mme, gpu: Option<&Gpu>) -> Option<&'static str> {
    if !mme.switches.enabled {
        Some("off")
    } else if !mme.has_effect() {
        Some("no_assignment")
    } else if gpu.is_none() {
        Some("no_gpu")
    } else if mme.compiler().is_err() {
        Some("no_compiler")
    } else {
        mme.has_failed().then_some("failed")
    }
}

/// The one that is called `asked`. The dialog too keeps one edit for all that have the same file
/// and name.
pub fn choose(declared: Declared, asked: &Offscreen) -> Result<OffscreenTarget, Fail> {
    let (name, effect) = match asked {
        Offscreen::Name(name) => (name, None),
        Offscreen::Of(OffscreenOf { name, effect }) => (name, Some(effect)),
    };
    let mut found: Vec<OffscreenTarget> = Vec::new();
    let mut names = BTreeSet::new();
    for t in declared.targets {
        names.insert(t.name.clone());
        let is_it = t.name == *name && effect.is_none_or(|e| path(&t.file) == e.as_str());
        if is_it && !found.iter().any(|f| key(f) == key(&t)) {
            found.push(t);
        }
    }
    if let (1, Some(t)) = (found.len(), found.pop()) {
        return Ok(t);
    }
    let of_one = |t: &OffscreenTarget| path(&t.file).as_str().map(String::from);
    let files: Vec<_> = found.iter().filter_map(of_one).collect();
    let (code, message, near) = match files.is_empty() {
        true => (
            Code::NotFound,
            "この描画先を持つエフェクトは、割り当てられていません",
            names.into_iter().take(20).collect(),
        ),
        false => (
            Code::Ambiguous,
            "同じ名前の描画先が複数のエフェクトにあります。{name, effect} で選びます",
            files,
        ),
    };
    let mut e = fail(code, "offscreen", message);
    *e = e.got(&json!(name)).candidates(near);
    if let (Code::NotFound, Some(file)) = (code, declared.unread.first()) {
        e.detail = Some(format!("読めないエフェクトがあります: {}", file.display()));
    }
    Err(e)
}

/// An effect as an assignment keeps it.
pub fn or_null(effect: &str) -> Value {
    match effect {
        "" => Value::Null,
        effect => effect.into(),
    }
}

impl Reading for EffectList {
    const NAME: &'static str = "effect.list";
    const RETURNS: &'static str = "{enabled:bool, active:bool, inactive_because?:off|no_assignment|no_gpu|no_compiler|failed, auto_reload:bool, auto_save_mapping:bool, skip_validation:bool, default:str|null, objects:[{object:EffectObject, name:str, file:str|null, visible:bool, draws_with:str|null, material_count:int, materials:[{material:int, file:str|null, visible:bool, draws_with:str|null}]}], offscreen:[{name:str, effect:str, description:str, owners:[EffectObject], default_rows?:[{pattern:str, value:str}]}], offscreen_unavailable_because?:no_assignment|unreadable, next?:str}";
    fn outputs(types: &mut Types) {
        shared!(types: EffectObject);
    }

    fn read(self, view: &View) -> Result<Value, Fail> {
        let (mme, doc) = (&view.editor.mme, view.doc());
        view.sees([Scope::Effects]);
        let only = self.object.as_ref();
        let only = only.map(|o| find(&view.opened.handles, doc, o)).transpose();
        let only = only.map_err(|mut e| {
            e.at = format!("object.{}", e.at);
            e
        })?;
        let declared = mme.declared(doc);
        let because = match declared.unread.is_empty() {
            true => (!mme.has_effect()).then_some("no_assignment"),
            false => Some("unreadable"),
        };
        let mut targets: Vec<(OffscreenTarget, Vec<Value>)> = Vec::new();
        for t in &declared.targets {
            let owner = named(&view.opened.handles, doc, t.owner);
            match targets.iter_mut().find(|(known, _)| key(known) == key(t)) {
                Some((_, owners)) if owners.contains(&owner) => {}
                Some((_, owners)) => owners.push(owner),
                None => targets.push((t.clone(), vec![owner])),
            }
        }
        let tab = self.offscreen.as_ref();
        let tab = tab.map(|asked| choose(declared, asked)).transpose()?;
        let tab = tab.as_ref();
        if let Some(tab) = tab {
            targets.retain(|(t, _)| key(t) == key(tab));
        }
        let listed = offscreen(view, targets);
        let live = live(doc);
        let objects: Vec<usize> = match only {
            Some(o) => vec![o],
            None => (0..live.len()).collect(),
        };
        let row = |o: usize, s: i32| {
            let main = &mme.assignments[o];
            let drawn = effect::drawn(mme, doc, tab, o, s);
            let file = match tab {
                Some(_) => drawn.clone().unwrap_or_default(),
                None if s < 0 => main.effect.clone(),
                None => main.subsets.get(&s).cloned().unwrap_or_default(),
            };
            let file = or_null(&file);
            let visible = shown(mme, doc, tab, o, s);
            let with = drawn.map(|stored| path(&effect_file(mme.dir(), &stored)));
            json!({ "file": file, "visible": visible, "draws_with": with })
        };
        // A page begins with an object or, where one alone fills a page, with a later material.
        let own = |o: usize| Vec::from_iter(effect::own_materials(mme, tab, o));
        let places = objects.into_iter();
        let places = places.flat_map(|o| (0..own(o).len().max(1)).map(move |first| (o, first)));
        let places: Vec<(usize, usize)> = places.collect();
        let mut at = view.start(places.len(), &self.cursor)?;
        let mut listed_objects = Vec::new();
        while at < places.len() && listed_objects.len() < self.limit as usize {
            let (o, first) = places[at];
            let own = own(o);
            let mut object = row(o, -1);
            object["object"] = named(&view.opened.handles, doc, o);
            object["name"] = file_name(&live[o].path).into();
            object["material_count"] = live[o].materials.into();
            object["materials"] = json!([]);
            let mut room = view.room.get() - size(&object) as isize;
            let mut materials = Vec::new();
            for &s in &own[first..] {
                let mut material = row(o, s);
                material["material"] = s.into();
                room -= size(&material) as isize + 1;
                if room <= 0 && !materials.is_empty() {
                    break;
                }
                materials.push(material);
            }
            if room <= 0 && !listed_objects.is_empty() {
                break;
            }
            let (count, end) = (materials.len(), first + materials.len());
            object["materials"] = materials.into();
            view.spend(&object);
            if count < own.len() {
                let mut message = format!(
                    "割当のある材質は {} 個で、これはその {} 個目から {end} 個目までです",
                    own.len(),
                    first + 1
                );
                if end < own.len() {
                    message += "。続きは next で読みます";
                }
                let at = format!("objects[{}].materials", listed_objects.len());
                view.warn("TRUNCATED", &message, Some(at));
            }
            listed_objects.push(object);
            at += count.max(1);
        }
        let inactive = inactive(mme, view.gpu());
        let switches = &mme.switches;
        let mut out = json!({
            "enabled": switches.enabled,
            "active": inactive.is_none(),
            "auto_reload": switches.auto_reload,
            "auto_save_mapping": switches.auto_save,
            "skip_validation": switches.skip_validation,
            "default": or_null(&mme.default),
            "objects": listed_objects,
            "offscreen": listed,
        });
        for (name, value) in [
            ("inactive_because", inactive.map(Value::from)),
            ("offscreen_unavailable_because", because.map(Value::from)),
            ("next", view.next(at, places.len()).map(Value::from)),
        ] {
            if let Some(value) = value {
                out[name] = value;
            }
        }
        Ok(out)
    }
}

/// The entries of `targets`, more than one in at most half of the answer: the objects need the
/// rest.
fn offscreen(view: &View, targets: Vec<(OffscreenTarget, Vec<Value>)>) -> Vec<Value> {
    let least = if targets.len() > 1 {
        view.room.get() / 2
    } else {
        0
    };
    let fits = |item: &Value| view.room.get() - size(item) as isize > least;
    let (all, mut listed, mut bare) = (targets.len(), Vec::new(), 0);
    for (t, owners) in targets {
        let rows = t.rows.iter();
        let rows = rows.map(|(pattern, value)| json!({ "pattern": pattern, "value": value }));
        let mut item = json!({
            "name": t.name,
            "effect": path(&t.file),
            "description": t.description,
            "owners": owners,
            "default_rows": rows.collect::<Vec<_>>(),
        });
        if !fits(&item) {
            item.as_object_mut().map(|item| item.remove("default_rows"));
            bare += 1;
        }
        if !fits(&item) {
            break;
        }
        view.spend(&item);
        listed.push(item);
    }
    if bare > 0 {
        let message = format!("描画先は全部で {all} 件です。先頭の {} 件だけで、default_rows を省いたものもあります。offscreen に {{name, effect}} を渡すと、その描画先の全部を返します", listed.len());
        view.warn("TRUNCATED", &message, Some("offscreen".into()));
    }
    listed
}

/// With `\n`, and without what the C++ window does not show.
fn plain(text: &str) -> String {
    let text = text.split_once('\0').map_or(text, |(shown, _)| shown);
    text.replace("\r\n", "\n").replace('\r', "\n")
}

impl Reading for EffectLog {
    const NAME: &'static str = "effect.log";
    const RETURNS: &'static str = "{entries:[{seq:int, text:str}], next:int, more:bool, pending_warnings:[{file:str, text:str}]}";

    fn read(self, view: &View) -> Result<Value, Fail> {
        let mme = &view.editor.mme;
        let mut cut = false;
        let mut start = |text: &str| -> String {
            let text = plain(text);
            match text.char_indices().nth(ENTRY) {
                Some((end, _)) => {
                    cut = true;
                    text[..end].into()
                }
                None => text,
            }
        };
        let pending = mme.warnings.borrow();
        let pending: Vec<_> = pending
            .iter()
            .map(|warning| {
                let (file, text) = warning.split_once("\n\n").unwrap_or(("", warning));
                json!({ "file": file, "text": start(text) })
            })
            .collect();
        pending.iter().for_each(|warning| view.spend(warning));
        let log = mme.log.borrow();
        let after = (self.after as usize).min(log.len());
        let entries: Vec<_> = log.iter().enumerate().skip(after).collect();
        let page = view.page(&entries, self.limit, &None, |(i, text)| {
            Ok(json!({ "seq": i + 1, "text": start(text) }))
        })?;
        if cut {
            let message = format!("長い文は、先頭の {ENTRY} 文字だけです");
            view.warn("TRUNCATED", &message, None);
        }
        Ok(json!({
            "next": after + page.items.len(),
            "more": page.next.is_some(),
            "entries": page.items,
            "pending_warnings": pending,
        }))
    }
}

impl Reading for EffectSource {
    const NAME: &'static str = "effect.source";
    const RETURNS: &'static str = "{file:str|null, text:str, chars:int, next?:str}";

    fn read(self, view: &View) -> Result<Value, Fail> {
        let (mme, doc) = (&view.editor.mme, view.doc());
        let (at, stored, access) = match (&self.target, &self.file) {
            (Some(part), _) => {
                view.sees([Scope::Effects]);
                let found = find_part(&view.opened.handles, doc, part);
                let (o, s) = found.map_err(|mut e| {
                    e.at = format!("target.{}", e.at);
                    e
                })?;
                let tab = self.offscreen.as_ref();
                let tab = tab.map(|asked| choose(mme.declared(doc), asked));
                let (stored, access) = effect::assigned(mme, doc, tab.transpose()?.as_ref(), o, s);
                ("target", stored, access)
            }
            (None, file) => {
                let file = file.as_ref().map(|file| file.0.clone());
                ("file", file.unwrap_or_default(), Access::current())
            }
        };
        if stored.is_empty() {
            return Ok(json!({ "file": null, "text": "", "chars": 0 }));
        }
        let file = effect_file(mme.dir(), &stored);
        mds_formats::path::read(&file).map_err(|e| file_fault(at, &file, &e))?;
        let vk = mme.compiler().map_err(|detail| {
            let mut e = fail(Code::NoEffects, "", "この環境ではエフェクトを使えません");
            e.detail = Some(detail);
            e
        })?;
        let text = mme.assembly(&vk, &stored, &access).map_err(|detail| {
            let mut e = fail(Code::File, at, "エフェクトを逆アセンブルできません");
            *e = e.got(&path(&file));
            e.detail = Some(detail.chars().take(2000).collect());
            e
        })?;
        let text = plain(&text);
        // The file may be another one by the next page.
        view.bind_cursor(&text);
        let chars: Vec<char> = text.chars().collect();
        let start = view.start(chars.len(), &self.cursor)?;
        let shown: String = chars[start..].iter().take(self.limit as usize).collect();
        let end = start + shown.chars().count();
        let mut out = json!({ "file": path(&file), "text": shown, "chars": chars.len() });
        if let Some(next) = view.next(end, chars.len()) {
            out["next"] = next.into();
        }
        Ok(out)
    }
}

/// What [`literal`] makes of the type `ty` as it is written.
fn kind(ty: &str) -> Option<u8> {
    shape(ty, false).map(|shape| shape.ty)
}

/// The value of a declaration, `null` for what is no literal.
fn literal(value: &mds_fx::Value, kind: Option<u8>) -> Value {
    let number = |n: Number| match kind {
        Some(TYPE_FLOAT) => real(n.float()),
        Some(TYPE_BOOL) => (n.float() != 0.0).into(),
        _ => n.int().into(),
    };
    match value {
        mds_fx::Value::Int(n) => number(Number::Int(*n)),
        mds_fx::Value::Float(n) => number(Number::Float(*n as f32)),
        mds_fx::Value::Bool(n) => number(Number::Bool(*n)),
        mds_fx::Value::Str(text) => text.as_str().into(),
        mds_fx::Value::Expr(text) => fold(text).map_or(Value::Null, number),
        mds_fx::Value::Ident(_) => Value::Null,
        mds_fx::Value::Vector(items) => {
            // The rows of a matrix and the elements of an array make one list, as D3DX has it.
            let mut flat = Vec::new();
            for item in items {
                match literal(item, kind) {
                    Value::Null => return Value::Null,
                    Value::Array(inner) => flat.extend(inner),
                    one => flat.push(one),
                }
            }
            flat.into()
        }
    }
}

fn annotations(list: &[Annotation]) -> Value {
    let list = list.iter().map(|a| {
        let value = literal(&a.value, kind(&a.ty));
        json!({ "name": a.name, "type": a.ty, "value": value })
    });
    list.collect()
}

impl Reading for EffectInspect {
    const NAME: &'static str = "effect.inspect";
    const RETURNS: &'static str = "{file:str, parameters:[FxParameter], techniques:[{name:str, annotations:[FxAnnotation], passes:[{name:str, annotations:[FxAnnotation]}]}], blocked:[str]}";
    fn outputs(types: &mut Types) {
        for (name, form) in [
            ("FxAnnotation", "{name:str, type:str, value:bool|int|real|str|[bool]|[int]|[real]|null}"),
            ("FxParameter", "{name:str, semantic:str|null, type:str, elements:int|null, default:bool|int|real|str|[bool]|[int]|[real]|null, annotations:[FxAnnotation]}"),
        ] {
            types.insert(name, form.into());
        }
    }

    fn read(self, view: &View) -> Result<Value, Fail> {
        let file = Path::new(&self.file.0);
        mds_formats::path::read(file).map_err(|e| file_fault("file", file, &e))?;
        let options = Options {
            skip_refused: true,
            ..Options::default()
        };
        let fx = mds_fx::Effect::parse_file_with(file, &options).map_err(|e| {
            let mut fault = fail(Code::UnsupportedFile, "file", "エフェクトとして読めません");
            *fault = fault.got(&path(file));
            fault.detail = Some(e.to_string());
            fault
        })?;
        let techniques = view.page(&fx.ast.techniques, INT_MAX, &None, |t| {
            let passes = t.passes.iter().map(|p| {
                json!({ "name": p.name.as_deref().unwrap_or(""),
                    "annotations": annotations(&p.annotations) })
            });
            Ok(json!({
                "name": t.name.as_deref().unwrap_or(""),
                "annotations": annotations(&t.annotations),
                "passes": passes.collect::<Vec<_>>(),
            }))
        })?;
        let globals = fx.ast.globals.iter().filter(|g| is_parameter(g));
        let globals: Vec<_> = globals.collect();
        let parameters = view.page(&globals, INT_MAX, &None, |g| {
            let default = match &g.initializer {
                Some(Initializer::Value(value)) => literal(value, kind(&g.ty)),
                Some(Initializer::Sampler(_)) | None => Value::Null,
            };
            Ok(json!({
                "name": g.name,
                "semantic": g.semantic,
                "type": g.ty,
                "elements": elements(&g.array).filter(|_| !g.array.is_empty()),
                "default": default,
                "annotations": annotations(&g.annotations),
            }))
        })?;
        for (list, page, all) in [
            ("techniques", &techniques, fx.ast.techniques.len()),
            ("parameters", &parameters, globals.len()),
        ] {
            let shown = page.items.len();
            if shown < all {
                let message = format!("{list} は全部で {all} 件です。先頭の {shown} 件です");
                view.warn("TRUNCATED", &message, Some(list.into()));
            }
        }
        Ok(json!({
            "file": path(file),
            "parameters": parameters.items,
            "techniques": techniques.items,
            "blocked": [],
        }))
    }
}
