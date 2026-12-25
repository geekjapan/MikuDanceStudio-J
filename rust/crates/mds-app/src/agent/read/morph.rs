//! `morph.list`.

use super::{op, shared, Fail, Op, Reading, View};
use crate::agent::values::real;
use crate::ui::timeline::{keys_in, morph_lane};
use mds_agent::args;
use mds_agent::args::{Int, Types};
use mds_agent::spec::Model;
use mds_doc::scope::Scope;
use mds_doc::value::Value as Shown;
use mds_doc::{ModelFile, Track};
use serde_json::{json, Value};

pub(super) const OPS: &[Op] = &[op::<MorphList>()];

args! {
    /// 画面の区分
    pub enum MorphCategory {
        "eyebrow" => Eyebrow,
        "eye" => Eye,
        "lip" => Lip,
        "other" => Other,
    }
    /// モーフの一覧(番号、名前、区分、現在値)を返す
    pub struct MorphList {
        /// モデル
        model: Option<Model>,
        /// 名前。* は任意の文字列に合う
        names: Option<Vec<String>>,
        /// 区分
        category: Option<MorphCategory>,
        /// 現在値が 0 でないものだけ
        nonzero: bool = false,
        /// 1 回に返す数
        limit: Int<1, 500> = 100,
        /// 前の応答の next
        cursor: Option<String>,
    }
}

impl Reading for MorphList {
    const NAME: &'static str = "morph.list";
    const RETURNS: &'static str = "{model:Model, morphs:[{index:int, name:str, track:Track, name_en?:str, category:base|eyebrow|eye|lip|other, kind:group|vertex|bone|uv|extra_uv|material|flip|impulse, value:real, keyed:bool}], total:int, next?:str}";

    fn outputs(types: &mut Types) {
        shared!(types: Model Track);
    }

    fn read(self, view: &View) -> Result<Value, Fail> {
        let doc = view.doc();
        let m = view.opened.handles.find_model(doc, &self.model)?;
        let names = view.morphs(m);
        let values = &doc.pmm.models[m].morph_pose;
        let lane = self.category.map(|c| c as u8);
        let mut chosen: Vec<usize> = (0..names.len()).collect();
        chosen.retain(|&i| {
            names.wanted(i, &self.names)
                && (lane.is_none() || morph_lane(doc, m, i as u32) == lane)
                && !(self.nonzero && values[i] == 0.0)
        });
        let english = doc.models[m].english_names().map(|e| e.lists);
        let slot = doc.pmm.models[m].slot;
        let page = view.page(&chosen, self.limit, &self.cursor, |&i| {
            view.sees([Scope::Shown(Shown::Morph(slot, i as u32))]);
            let category = match morph_lane(doc, m, i as u32) {
                Some(0) => "eyebrow",
                Some(1) => "eye",
                Some(2) => "lip",
                Some(3) => "other",
                _ => "base",
            };
            let mut out = json!({
                "index": i,
                "name": names.full(i),
                "track": format!("morph:{}", names.label(i)),
                "category": category,
                "kind": kind(&doc.models[m], i),
                "value": real(values[i]),
                "keyed": keys_in(doc, Some(m), Track::Morph(i as u32)).len() > 1,
            });
            // The list leaves out the first morph.
            let english = english.as_ref().zip(i.checked_sub(1));
            let english = english.and_then(|([_, morphs, _], i)| morphs.get(i));
            if let Some(name) = english.filter(|name| !name.is_empty()) {
                out["name_en"] = json!(name);
            }
            Ok(out)
        })?;
        let mut out =
            json!({ "model": view.model(m), "morphs": page.items, "total": chosen.len() });
        if let Some(next) = page.next {
            out["next"] = next.into();
        }
        Ok(out)
    }
}

fn kind(file: &ModelFile, i: usize) -> &'static str {
    let ModelFile::Pmx(p) = file else {
        return "vertex";
    };
    match p.morphs[i].kind {
        0 => "group",
        2 => "bone",
        3 => "uv",
        4..=7 => "extra_uv",
        8 => "material",
        9 => "flip",
        10 => "impulse",
        _ => "vertex",
    }
}
