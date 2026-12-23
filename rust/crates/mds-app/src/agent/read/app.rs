//! `app.info`.

use super::{can_type, op, Fail, Op, Reading, View};
use crate::ui::{help, mme, physics};
use mds_agent::args;
use mds_agent::args::Types;
use serde_json::{json, Value};

pub(super) const OPS: &[Op] = &[op::<AppInfo>()];

/// Grows when a request that worked could stop to work.
const API: u32 = 1;

args! {
    /// アプリと部品の版、使える機能を返す
    pub struct AppInfo {}
}

impl Reading for AppInfo {
    const NAME: &'static str = "app.info";
    const RETURNS: &'static str = "{app:{name:str,version:str,author:str}, physics:{name:str,version:str,url:str}, effects:{name:str,version:str,author:str,loaded:bool}, api:int, can:Can, gpu_name:str|null, max_texture_size:[int,int]|null}";
    fn outputs(types: &mut Types) {
        can_type(types);
    }

    fn read(self, view: &View) -> Result<Value, Fail> {
        let gpu = view.gpu();
        let can = view.can();
        Ok(json!({
            "app": app(&help::about_text(false)),
            "physics": physics(physics::ABOUT),
            "effects": effects(mme::ABOUT, &can["effects"]),
            "api": API,
            "can": can,
            "gpu_name": gpu.map(|gpu| &gpu.name),
            "max_texture_size": gpu.map(|gpu| [gpu.max_texture_size; 2]),
        }))
    }
}

// The three texts of the About boxes, taken apart, so that both always say the same.

fn between<'a>(text: &'a str, before: &str, after: &str) -> &'a str {
    let text = text.split_once(before).map_or("", |(_, rest)| rest);
    text.split_once(after).map_or(text, |(text, _)| text)
}

fn app(about: &str) -> Value {
    json!({
        "name": about.split(' ').next(),
        "version": between(about, "Ver.", "\n"),
        "author": between(about, "programmed by ", "\n"),
    })
}

fn physics(about: &str) -> Value {
    json!({
        "name": about.split_once(" Ver.").map(|(name, _)| name),
        "version": between(about, "Ver.", "\n"),
        "url": about.lines().last(),
    })
}

fn effects(about: &str, loaded: &Value) -> Value {
    json!({
        "name": about.split(' ').next(),
        "version": between(about, "ver", " "),
        "author": between(about, "(by ", ")"),
        "loaded": loaded,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_about_boxes_give_names_versions_and_authors() {
        let version = include_str!("../../../../../../VERSION").trim();
        assert_eq!(
            app(&help::about_text(false)),
            json!({ "name": "MikuDanceStudio", "version": version, "author": "樋口優" })
        );
        assert_eq!(
            physics(physics::ABOUT),
            json!({ "name": "Bullet Physics Library", "version": "2.75",
                "url": "http://www.bulletphysics.com/" })
        );
        assert_eq!(
            effects(mme::ABOUT, &json!(true)),
            json!({ "name": "MikuMikuEffect", "version": "0.37", "author": "舞力介入Ｐ",
                "loaded": true })
        );
    }
}
