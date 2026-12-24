//! `track.list`.

use super::{op, shared, Fail, Op, Reading, View};
use crate::agent::lines;
use crate::ui::timeline::keys_in;
use mds_agent::args;
use mds_agent::args::{Int, Types};
use mds_agent::spec::{Model, Tracks};
use mds_doc::keys::Line;
use mds_doc::Track;
use mds_formats::key_pool::{Key, KeyPool};
use serde_json::{json, Value};

pub(super) const OPS: &[Op] = &[op::<TrackList>()];

args! {
    /// キーのある系列と、その件数、最初と最後のフレーム、キーの空きを一覧する。first はフレーム 0 のキーを除く
    pub struct TrackList {
        /// モデル。省略は全モデルと場面の系列
        model: Option<Model>,
        /// 系列
        tracks: Option<Vec<Tracks>>,
        /// フレーム 0 のキーだけの系列も返す
        empty: bool = false,
        /// 1 回に返す数
        limit: Int<1, 1000> = 100,
        /// 前の応答の next
        cursor: Option<String>,
    }
}

/// More models than this get their pools only when they are asked for one by one.
const MODELS_WITH_POOLS: usize = 20;

impl Reading for TrackList {
    const NAME: &'static str = "track.list";
    const RETURNS: &'static str = "{tracks:[{track:Track, index?:int, model?:Model, keys:int, first:int|null, last:int, selected?:int, physics_on?:int}], pools:[{pool:str, model?:Model, used:int, capacity:int}], next?:str}";
    fn outputs(types: &mut Types) {
        shared!(types: Model Track);
    }

    fn read(self, view: &View) -> Result<Value, Fail> {
        let doc = view.doc();
        let models: Vec<usize> = match &self.model {
            Some(_) => vec![view.opened.handles.find_model(doc, &self.model)?],
            None => (0..doc.pmm.models.len()).collect(),
        };
        let lines = match &self.tracks {
            Some(tracks) => lines::select(view, tracks, "tracks", || Ok(models.clone()))?,
            None => {
                let of_models = models.iter().flat_map(|&m| lines::of_model(view, m));
                let scene = match self.model {
                    Some(_) => Vec::new(),
                    None => lines::of_scene(view),
                };
                of_models.chain(scene).collect()
            }
        };
        // The key at frame 0 is always there.
        let mut lines: Vec<(Line, Vec<(u32, bool)>)> = lines
            .into_iter()
            .map(|line| (line, keys_in(doc, line.model, line.track)))
            .collect();
        lines.retain(|(_, keys)| self.empty || keys.len() > 1);
        let mut pools = Vec::new();
        if self.cursor.is_none() {
            let shown = &models[..models.len().min(MODELS_WITH_POOLS)];
            if shown.len() < models.len() {
                let message = "モデルが多いので、pools は先頭の 20 体だけです。model を渡すと 1 体分を返します";
                view.warn("TRUNCATED", message, Some("pools".into()));
            }
            shown.iter().for_each(|&m| of_model(view, m, &mut pools));
            if self.model.is_none() {
                of_scene(view, &mut pools);
            }
        }
        view.spend(&json!(pools));
        let page = view.page(&lines, self.limit, &self.cursor, |(line, keys)| {
            let mut out = json!({
                "track": lines::label(view, *line),
                "keys": keys.len(),
                "first": keys.get(1).map(|k| k.0),
                "last": keys.last().map_or(0, |k| k.0),
            });
            if let Track::Bone(i) | Track::Morph(i) = line.track {
                out["index"] = i.into();
            }
            if let Some(m) = line.model {
                out["model"] = view.model(m).into();
            }
            let marked = keys.iter().filter(|k| k.1).count();
            if marked > 0 {
                out["selected"] = marked.into();
            }
            if let (Track::Bone(i), Some(m)) = (line.track, line.model) {
                if view.is_physical(m, i as usize) {
                    let keys = doc.pmm.models[m].bone_keys.track(i);
                    out["physics_on"] = keys.filter(|k| k.physics_disabled == 0).count().into();
                }
            }
            Ok(out)
        })?;
        let mut out = json!({ "tracks": page.items, "pools": pools });
        if let Some(next) = page.next {
            out["next"] = next.into();
        }
        Ok(out)
    }
}

fn pool<K: Key>(name: String, pool: &KeyPool<K>) -> Value {
    let used = pool.heads().len() + pool.records().len();
    json!({ "pool": name, "used": used, "capacity": pool.capacity() })
}

fn of_model(view: &View, m: usize, out: &mut Vec<Value>) {
    let model = &view.doc().pmm.models[m];
    for mut pool in [
        pool("bone".into(), &model.bone_keys),
        pool("morph".into(), &model.morph_keys),
        pool("display".into(), &model.display_keys),
    ] {
        pool["model"] = view.model(m).into();
        out.push(pool);
    }
}

fn of_scene(view: &View, out: &mut Vec<Value>) {
    let p = &view.doc().pmm;
    out.extend([
        pool("camera".into(), &p.camera),
        pool("light".into(), &p.light),
        pool("shadow".into(), &p.self_shadow),
        pool("gravity".into(), &p.gravity),
    ]);
    let accessories = p.accessories.iter();
    out.extend(accessories.map(|a| {
        let name = format!("accessory:{}", view.accessory(a.slot));
        pool(name, &a.keys)
    }));
}
