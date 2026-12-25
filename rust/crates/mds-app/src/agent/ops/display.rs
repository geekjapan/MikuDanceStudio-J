//! `display.set`: how the window draws.

use super::refused;
use super::{step, Draft, Fail, Op, Step, When};
use crate::agent::read::scene::{display_state, display_type};
use mds_agent::args;
use mds_agent::args::Types;
use mds_agent::real;
use mds_agent::spec::Color;
use mds_doc::retarget::Target;
use mds_doc::{Command, ViewOption};
use mds_render::scene::stage_at;
use serde_json::{json, Value};

pub(super) const OPS: &[Op] = &[step::<DisplaySet>()];

args! {
    /// 画面を描き直す回数の上限。1 秒あたり
    pub enum FpsLimit {
        30 => Half,
        60 => Full,
        "unlimited" => Unlimited,
    }
    /// 画面の表示方法を変える。ground_shadow_brightness と、transparent_models から後は画面だけの値で、PMM に入らず、history.restore で戻らない
    pub struct DisplaySet {
        /// 情報表示
        information: Option<bool>,
        /// 座標軸
        coordinate_axis: Option<bool>,
        /// 地面影
        ground_shadow: Option<bool>,
        /// 地面影色の欄の値。描画には使われない
        ground_shadow_brightness: Option<real!(0.0, 2.0)>,
        /// 地面影の透明化
        ground_shadow_transparent: Option<bool>,
        /// セルフ影全体の有効と無効。方式と範囲は shadow.set
        self_shadow: Option<bool>,
        /// 全モデルのエッジの色
        outline_color: Option<Color>,
        /// 表示の間隔だけを変え、動きの速さと録画は変えない
        fps_limit: Option<FpsLimit>,
        /// モデルの半透明化
        transparent_models: Option<bool>,
        /// モデルを隠し、影だけを残す
        hide_models: Option<bool>,
        /// ワイヤーフレーム
        wireframe: Option<bool>,
        /// アンチエイリアス
        antialias: Option<bool>,
        /// ミップマップと異方性フィルタ
        mipmap: Option<bool>,
        /// 省エネモード
        low_power: Option<bool>,
        /// 剛体の表示。物理の世界を作り直すと消える
        rigid_bodies: Option<bool>,
    }
}

impl Step for DisplaySet {
    const NAME: &'static str = "display.set";
    const RETURNS: &'static str =
        "{changed:bool, state:DisplayState, not_effective:[{field:str,reason:str}]}";
    const WHEN: When = When::Always;
    fn outputs(types: &mut Types) {
        display_type(types);
    }

    fn step(self, draft: &mut Draft) -> Result<Value, Fail> {
        draft.tx.at(Target::Scene, 0).map_err(refused)?;
        let switches = [
            (ViewOption::Information, self.information),
            (ViewOption::CoordinateAxis, self.coordinate_axis),
            (ViewOption::GroundShadow, self.ground_shadow),
            (
                ViewOption::GroundShadowTransparency,
                self.ground_shadow_transparent,
            ),
            (ViewOption::SelfShadow, self.self_shadow),
        ];
        let mut commands: Vec<_> = switches
            .into_iter()
            .filter_map(|(option, on)| on.map(|on| Command::SetViewOption { option, on }))
            .collect();
        commands.extend(self.outline_color.map(|color| {
            let color = color.map(|part| (part * 255.0).round() as u8);
            Command::SetOutlineColor(color)
        }));
        commands.extend(self.fps_limit.map(|limit| {
            Command::SetFpsLimit(match limit {
                FpsLimit::Half => 30.0,
                FpsLimit::Full => 60.0,
                FpsLimit::Unlimited => 1000.0,
            })
        }));
        for command in commands {
            let done = draft.tx.run(command);
            done.map_err(|e| refused(e.to_string()))?;
        }
        let beside = &mut *draft.beside;
        let screen = &mut beside.screen;
        for (now, on) in [
            (&mut screen.transparent_models, self.transparent_models),
            (&mut screen.hide_models, self.hide_models),
            (&mut screen.wireframe, self.wireframe),
            (&mut screen.antialias, self.antialias),
            (&mut screen.mipmap, self.mipmap),
            (&mut screen.low_power, self.low_power),
            (&mut screen.rigid_bodies, self.rigid_bodies),
        ] {
            *now = on.unwrap_or(*now);
        }
        let mut idle = Vec::new();
        if let Some(brightness) = self.ground_shadow_brightness {
            screen.shadow_gray = brightness;
            let reason =
                "画面の欄の値だけが変わります。描画と保存に使うのは、state にある PMM の値です";
            idle.push(json!({ "field": "ground_shadow_brightness", "reason": reason }));
        }
        let coarse = beside.live && beside.gpu().is_some_and(|gpu| !gpu.antialias);
        if self.antialias == Some(true) && coarse {
            let reason = "この画面の GPU では、画面の絵を滑らかにできません";
            idle.push(json!({ "field": "antialias", "reason": reason }));
        }
        let pmm = &draft.tx.doc().pmm;
        if self.hide_models == Some(true) {
            let reason = if !beside.playing && pmm.timeline.edit_mode < 2 {
                Some("再生中か、ボーンの選択と範囲選択の道具を選んでいない間だけ隠れます")
            } else if stage_at(pmm, beside.frame).self_shadow.is_none() {
                Some("セルフ影が出ている間だけ隠れます")
            } else {
                None
            };
            idle.extend(reason.map(|r| json!({ "field": "hide_models", "reason": r })));
        }
        Ok(json!({
            "state": display_state(draft.tx.doc(), beside.screen),
            "not_effective": idle,
        }))
    }
}
