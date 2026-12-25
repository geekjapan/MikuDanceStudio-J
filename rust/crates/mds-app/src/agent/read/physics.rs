//! `physics.get`.

use super::{broken_track, differs, op, parts, shared, Fail, Op, Reading, View};
use crate::agent::handles::{fail, matches};
use crate::agent::values::{dialog_degrees, limit_degrees, real, reals};
use crate::editor::Editor;
use mds_agent::args::{Check, Int, Rule, Types};
use mds_agent::spec::Model;
use mds_agent::{args, error::Code};
use mds_doc::scope::Scope;
use mds_doc::value::Value as Shown;
use mds_formats::pmd::{Joint, Rigid};
use mds_formats::pmm::Pmm;
use mds_physics::{BodyPose, Gravity};
use mds_scene::track::evaluate_gravity;
use serde_json::{json, Value};

pub(super) const OPS: &[Op] = &[op::<PhysicsGet>()];

const MODEL_FOR_ITS_PARTS: Rule = Rule::Check(Check {
    schema: r#"{"if":{"anyOf":[{"required":["model"]},{"required":["names"]}]},
        "then":{"required":["include"],"properties":{"include":{"contains":{"not":{"const":"settings"}}}}}}"#,
    holds: |v| {
        let of_model = |v: &Value| {
            v.as_array()
                .is_some_and(|a| a.iter().any(|p| p != "settings"))
        };
        (v.get("model").is_none() && v.get("names").is_none()) || of_model(&v["include"])
    },
    message: "model と names は、include に bodies、joints、live のどれかがあるときだけ使えます",
});

args! {
    /// 返す部分。settings は全体の設定、bodies は剛体、joints はジョイント、live は剛体の現在位置
    pub enum PhysicsPart {
        "settings" => Settings,
        "bodies" => Bodies,
        "joints" => Joints,
        "live" => Live,
    }
    /// 物理の設定と重力、求めればモデルの剛体、ジョイント、現在位置を返す
    pub struct PhysicsGet where [MODEL_FOR_ITS_PARTS] {
        /// 返す部分
        include: Option<Vec<PhysicsPart>> = ["settings"],
        /// モデル
        model: Option<Model>,
        /// 剛体とジョイントの名前。* は任意の文字列に合う
        names: Option<Vec<String>>,
        /// 1 回に返す数。剛体、ジョイント、現在位置を合わせて数える
        limit: Int<1, 500> = 100,
        /// 前の応答の next
        cursor: Option<String>,
    }
}

/// One line of the answer.
enum Item<'a> {
    Body(usize, &'a Rigid),
    Joint(usize, &'a Joint),
    Live(usize, [f32; 3], [f32; 4]),
}
impl Item<'_> {
    fn list(&self) -> &'static str {
        match self {
            Item::Body(..) => "bodies",
            Item::Joint(..) => "joints",
            Item::Live(..) => "live",
        }
    }
}

impl Reading for PhysicsGet {
    const NAME: &'static str = "physics.get";
    const RETURNS: &'static str = "{settings?:{mode:off|always|on_off|trace, playback_on_off:bool, floor:bool, floor_effective:bool, gravity:Gravity, gravity_live:Gravity, settle_pending:bool, engine:str}, bodies?:[BodyState], joints?:[JointState], live?:[{body:Body, position:Vec3, rotation_quat:Quat}], total?:int, next?:str}";
    fn outputs(types: &mut Types) {
        shared!(types: Gravity Body Joint Bone Vec3 Quat);
        for (name, form) in [
            (
                "BodyState",
                "{body:Body, name:str, bone:Bone|null, shape:sphere|box|capsule, size:[real], position:Vec3, rotation_deg:Vec3, mode:bone|physics|physics_aligned, mass:real, group:int, no_collide_groups:[int], linear_damping:real, angular_damping:real, restitution:real, friction:real} — 項目は model.edit_file の bodies と同じ",
            ),
            (
                "JointState",
                "{joint:Joint, name:str, body_a:Body, body_b:Body, position:Vec3, rotation_deg:Vec3, move_min:Vec3, move_max:Vec3, rotation_min_deg:Vec3, rotation_max_deg:Vec3, spring_move:Vec3, spring_rotation:Vec3} — 項目は model.edit_file の joints と同じ",
            ),
        ] {
            types.insert(name, form.into());
        }
    }

    fn read(self, view: &View) -> Result<Value, Fail> {
        let include = parts(&self.include, &[PhysicsPart::Settings]);
        let mut out = json!({});
        if include.contains(&PhysicsPart::Settings) {
            out["settings"] = settings(view);
            view.sees([Scope::Settings, Scope::Shown(Shown::Gravity)]);
        }
        if include.iter().all(|part| *part == PhysicsPart::Settings) {
            return Ok(out);
        }
        let m = view.opened.handles.find_model(view.doc(), &self.model)?;
        let records = view.doc().models[m].physics_records();
        let (bodies, joints) = records.map_err(|e| {
            let mut fault = fail(Code::UnsupportedFile, "model", "剛体を読めません");
            fault.detail = Some(e.to_string());
            fault
        })?;
        let wanted = |i: usize, name: &str| {
            let one = |w: &String| {
                w.strip_prefix('#').and_then(|n| n.parse().ok()) == Some(i) || matches(w, name)
            };
            self.names.as_ref().is_none_or(|w| w.iter().any(one))
        };
        let wanted_bodies = || {
            let all = bodies.iter().enumerate();
            all.filter(|(i, b)| wanted(*i, &b.name.text))
        };
        let mut items = Vec::new();
        if include.contains(&PhysicsPart::Bodies) {
            items.extend(wanted_bodies().map(|(i, b)| Item::Body(i, b)));
            out["bodies"] = json!([]);
        }
        if include.contains(&PhysicsPart::Joints) {
            let all = joints.iter().enumerate();
            let all = all.filter(|(i, j)| wanted(*i, &j.name.text));
            items.extend(all.map(|(i, j)| Item::Joint(i, j)));
            out["joints"] = json!([]);
        }
        if include.contains(&PhysicsPart::Live) {
            let poses = live(view, m)?;
            // The physics builds no body for a shape it does not know.
            let built = wanted_bodies().filter_map(|(i, _)| {
                let (position, rotation) = (*poses.get(i)?)?;
                Some(Item::Live(i, position, rotation))
            });
            items.extend(built);
            out["live"] = json!([]);
        }
        view.spend(&out);
        let page = view.page(&items, self.limit, &self.cursor, |item| {
            Ok(match item {
                Item::Body(i, b) => body(view, m, *i, b),
                Item::Joint(i, j) => joint(*i, j),
                Item::Live(i, position, rotation) => json!({ "body": format!("#{i}"),
                    "position": reals(position), "rotation_quat": reals(rotation) }),
            })
        })?;
        let shown = items[page.start..].iter().zip(page.items);
        for (item, value) in shown {
            if let Some(list) = out[item.list()].as_array_mut() {
                list.push(value);
            }
        }
        out["total"] = items.len().into();
        if let Some(next) = page.next {
            out["next"] = next.into();
        }
        Ok(out)
    }
}

fn live(view: &View, m: usize) -> Result<Vec<Option<BodyPose>>, Fail> {
    let slot = view.doc().pmm.models[m].slot;
    let physics = &view.editor.physics;
    let mut models = physics.scene.models.iter();
    let i = models.position(|m| m.slot == slot);
    let poses = physics.body_poses().map_err(|e| {
        let mut fault = fail(Code::Internal, "", "剛体の現在位置を読めません");
        fault.detail = Some(e);
        fault
    })?;
    Ok(i.and_then(|i| poses.into_iter().nth(i)).unwrap_or_default())
}

/// What the physics world goes by and no document holds.
#[derive(Clone, Copy, PartialEq)]
pub struct World {
    pub playback_on_off: bool,
    /// A project may be stored without the floor that its world starts with.
    pub floor: bool,
    /// That of the document once an edit is done. The window changes only the document, and a jump
    /// to another frame does, too, so that the two can differ.
    pub gravity: Gravity,
}

impl World {
    pub fn of(editor: &Editor) -> World {
        World {
            playback_on_off: editor.physics.always_on_off,
            floor: editor.physics.floor(),
            gravity: editor.physics.gravity(),
        }
    }

    pub fn set(self, editor: &mut Editor) -> Result<(), String> {
        editor.physics.always_on_off = self.playback_on_off;
        if self.floor != editor.physics.floor() {
            editor.floor = self.floor;
            editor.physics.set_floor_visible(self.floor)?;
        }
        match self.gravity == editor.physics.gravity() {
            true => Ok(()),
            // A later step may have changed the document again.
            false => (editor.physics).change_gravity(Gravity::of(&editor.doc.pmm.physics)),
        }
    }
}

fn settings(view: &View) -> Value {
    let (p, physics) = (&view.doc().pmm, &view.editor.physics);
    json!({
        "mode": match p.physics.playback_mode {
            0 => "off",
            1 => "always",
            2 => "on_off",
            _ => "trace",
        },
        "playback_on_off": physics.always_on_off,
        "floor": p.appearance.floor_visible != 0,
        "floor_effective": physics.floor(),
        "gravity": gravity(&Gravity {
            magnitude: p.physics.gravity_magnitude,
            noise: p.physics.gravity_noise,
            direction: p.physics.gravity_direction,
            noise_enabled: p.physics.gravity_noise_enabled != 0,
        }),
        "gravity_live": gravity(&physics.gravity()),
        "settle_pending": physics.settling(),
        "engine": "Bullet 2.75",
    })
}

/// Whether the gravity on screen at the frame `now` is not what the keys say.
pub fn is_gravity_unregistered(p: &Pmm, now: u32) -> Result<bool, Fail> {
    let keyed = evaluate_gravity(&p.gravity, f64::from(now), true).ok_or_else(broken_track)?;
    let p = &p.physics;
    Ok(differs(&[p.gravity_magnitude], &[keyed.acceleration])
        || differs(&p.gravity_direction, &keyed.direction)
        || p.gravity_noise != keyed.noise
        || (p.gravity_noise_enabled != 0) != (keyed.noise_enabled != 0))
}

pub fn gravity(g: &Gravity) -> Value {
    json!({ "acceleration": real(g.magnitude), "direction": reals(&g.direction),
        "noise": g.noise, "noise_enabled": g.noise_enabled })
}

fn body(view: &View, m: usize, i: usize, b: &Rigid) -> Value {
    let (shape, sizes) = match b.shape {
        0 => ("sphere", 1),
        1 => ("box", 3),
        _ => ("capsule", 2),
    };
    let bone = usize::try_from(b.bone).ok();
    // The file keeps the groups that the body does collide with.
    let apart: Vec<u32> = (0..16u32).filter(|g| b.mask >> g & 1 == 0).collect();
    json!({
        "body": format!("#{i}"),
        "name": b.name.text,
        "bone": bone.map(|bone| view.bones(m).label(bone)),
        "shape": shape,
        "size": reals(&b.size[..sizes]),
        "position": reals(&b.position),
        "rotation_deg": dialog_degrees(b.rotation),
        "mode": match b.mode {
            0 => "bone",
            1 => "physics",
            _ => "physics_aligned",
        },
        "mass": real(b.mass),
        "group": u32::from(b.group) + 1,
        "no_collide_groups": apart.iter().map(|g| g + 1).collect::<Vec<_>>(),
        "linear_damping": real(b.linear_damping),
        "angular_damping": real(b.angular_damping),
        "restitution": real(b.restitution),
        "friction": real(b.friction),
    })
}

fn joint(i: usize, j: &Joint) -> Value {
    json!({
        "joint": format!("#{i}"),
        "name": j.name.text,
        "body_a": format!("#{}", j.rigid_a),
        "body_b": format!("#{}", j.rigid_b),
        "position": reals(&j.position),
        "rotation_deg": dialog_degrees(j.rotation),
        "move_min": reals(&j.translation_min),
        "move_max": reals(&j.translation_max),
        "rotation_min_deg": limit_degrees(j.rotation_min),
        "rotation_max_deg": limit_degrees(j.rotation_max),
        "spring_move": reals(&j.spring_translation),
        "spring_rotation": reals(&j.spring_rotation),
    })
}
