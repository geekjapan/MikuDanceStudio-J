//! What the argument types accept and what they say about the rest.

use mds_agent::args::{read, usage, Arg, Types};
use mds_agent::error::{At, Code, Errors, OpError, Retry, MAX_ERRORS};
use mds_agent::spec::*;
use mds_agent::{args, real};
use serde_json::{json, Value};
use std::io::Write;
use std::process::{Command, Stdio};

fn parse<T: Arg>(v: &Value) -> Result<T::Out, Errors> {
    let mut errors = Errors::default();
    let out = read::<T>("op", v, &At::Root, &mut errors);
    match out {
        Some(out) if errors.total() == 0 => Ok(out),
        None if errors.total() > 0 => Err(errors),
        _ => panic!("the result and the errors disagree on {v}: {errors:?}"),
    }
}

/// `at: message`, and the candidates after `|`.
fn problems<T: Arg>(v: Value) -> Vec<String> {
    let errors = parse::<T>(&v).err().unwrap_or_default();
    let line = |e: &OpError| {
        assert_eq!((e.code, e.code.retry()), (Code::BadArgs, Retry::FixArgs));
        match e.candidates.as_slice() {
            [] => format!("{}: {}", e.at, e.message),
            names => format!("{}: {} | {}", e.at, e.message, names.join(" ")),
        }
    };
    errors.list().iter().map(line).collect()
}

struct Case {
    name: &'static str,
    schema: fn() -> Value,
    label: fn(&mut Types) -> String,
    /// The value written again after reading, or the errors.
    judge: fn(&Value) -> Result<Value, Errors>,
    good: Vec<Value>,
    /// A wrong value and the places of its errors.
    bad: Vec<Vec<Value>>,
}
macro_rules! cases {
    ($($t:ident: $good:tt not $bad:tt;)+) => { vec![$(Case {
        name: stringify!($t),
        schema: $t::schema,
        label: $t::label,
        judge: |v| parse::<$t>(v).map(|out| $t::json(&out)),
        good: serde_json::from_value(json!($good)).unwrap(),
        bad: serde_json::from_value(json!($bad)).unwrap(),
    }),+] };
}

/// An absolute path of this system.
fn abs(path: &str) -> String {
    format!("{}/{path}", if cfg!(windows) { "C:" } else { "" })
}

/// Values of every type in `spec`, written from the table of types in
/// `docs/AGENT_CONTROL_OPERATIONS.md` and not from the declarations. The good ones use every field
/// and both ends of every range. The bad ones break one condition each: just outside of a range,
/// a missing field, a rule. `null` has a test of its own.
#[rustfmt::skip]
fn cases() -> Vec<Case> {
    cases! {
        Vec3: [[0, -3.4e38, 3.4e38]]
            not [[[0, -3.5e38, 0], "[1]"], [[0, 0, 3.5e38], "[2]"], [[null, 0, 0], "[0]"], [[0, 0], ""], [[0, 0, 0, 0], ""]];
        Vec3Part: [[null, -3.4e38, 0.1], [null, null, null]]
            not [[[null, 3.5e38, null], "[1]"], [[null, null], ""], [[0, 0, 0, 0], ""], [null, ""]];
        Quat: [[0, 0, 0, 1], [-2, 2, 0, 0]] not [[[0, 0, 0], ""], [[0, 0, 0, 0, 1], ""], [[0, 0, 0, null], "[3]"]];
        Color: [[0, 0.5, 1]] not [[[-0.01, 0, 0], "[0]"], [[0, 0, 1.01], "[2]"], [[0, null, 0], "[1]"], [[0, 0], ""]];
        ColorPart: [[null, 0, 1]] not [[[-0.01, null, null], "[0]"], [[null, null, 1.01], "[2]"], [[null, null], ""]];
        Frame: [0, 9_999_999, 30.0] not [[-1, ""], [10_000_000, ""], [0.5, ""], ["0", ""], [null, ""]];
        FrameRange: [{"from": 0, "to": 0}, {"from": 5, "to": 3_999_999}, {"from": 3_999_999, "to": 3_999_999}]
            not [[{"from": 1, "to": 0}, ""], [{"from": -1, "to": 0}, "from"], [{"from": 0, "to": 4_000_000}, "to"], [{"from": 4_000_000, "to": 4_000_000}, "from", "to"], [{"from": 0, "to": -1}, "to", ""],
                [{"to": 0}, "from"], [{"from": 0}, "to"]];
        Size: [[1, 8192], [8192, 1]] not [[[0, 1], "[0]"], [[1, 8193], "[1]"], [[1], ""], [[1, 1, 1], ""], [[1, null], "[1]"]];
        Model: ["m1", "初音ミク"] not [["", ""], [1, ""], [null, ""]];
        Acc: ["a1"] not [["", ""], [1, ""]];
        Bone: ["右腕", "#12", "@a*"] not [["", ""], [12, ""]];
        Morph: ["あ"] not [["", ""], [12, ""]];
        Body: ["#0"] not [["", ""], [0, ""]];
        Joint: ["#0"] not [["", ""], [0, ""]];
        ReadPath: [abs("a b/c"), abs("")] not [["a", ""], ["./a", ""], ["C:a", ""], ["", ""], [null, ""]];
        WritePath: [abs("a\n")] not [["a", ""], ["../a", ""]];
        AccessoryPath: [abs("a.x"), abs("a.b.VAC")] not [["a.x", ""], [abs("a.pmx"), ""], [abs("x"), ""], [abs("a.x\n"), ""]];
        EffectPath: [abs("a.fx"), abs("a.FXM"), abs("a.fxsub")] not [["a.fx", ""], [abs("a.x"), ""], [abs("a.fx.txt"), ""]];
        MappingPath: [abs("a.emm"), abs("a.emd")] not [["a.emm", ""], [abs("a.pmm"), ""]];
        MappingOutPath: [abs("a.Emm"), abs("a.emd")] not [["a.emm", ""], [abs("a"), ""], [abs("a.pmm"), ""]];
        OniPath: [abs("a.oni")] not [["a.oni", ""], [abs("a.json"), ""]];
        BoneAt: [{"model": "m1"}, {"model": "m1", "bone": "頭"}]
            not [[{"bone": "頭"}, "model"], [{"model": ""}, "model"], [{"model": "m1", "bone": ""}, "bone"]];
        ParentBone: ["ground", {"model": "m1", "bone": "頭"}] not [[null, ""], ["root", ""], [{}, "model"]];
        OutsideParent: [null, "ground", {"model": "m1"}] not [["none", ""], [{"bone": "頭"}, "model"]];
        ChildBone: ["root", "頭"] not [["", ""], [null, ""], [{"model": "m1"}, ""]];
        ParentLink: [{"bone": "root", "parent": null}, {"bone": "#1", "parent": {"model": "m1"}}, {"bone": "a", "parent": "ground"}]
            not [[{"parent": null}, "bone"], [{"bone": "root"}, "parent"], [{"bone": "", "parent": null}, "bone"], [{"bone": "root", "parent": "root"}, "parent"]];
        IkSwitch: [{"bone": "左足IK", "enabled": true}, {"bone": "#1", "enabled": false, "chain": 0}, {"bone": "#1", "enabled": false, "chain": 2_147_483_647}]
            not [[{"enabled": true}, "bone"], [{"bone": "#1"}, "enabled"], [{"bone": "", "enabled": true}, "bone"], [{"bone": "#1", "enabled": 1}, "enabled"],
                [{"bone": "#1", "enabled": true, "chain": -1}, "chain"]];
        CurvePoints: [[0, 127, 20, 107]] not [[[-1, 0, 0, 0], "[0]"], [[0, 0, 0, 128], "[3]"], [[0, 0, null, 0], "[2]"], [[0, 0, 0], ""], [[0, 0, 0, 0, 0], ""]];
        Curve: ["linear", "auto", [0, 127, 0, 127]] not [["bezier", ""], [null, ""], [[0, 0, 0, 128], "[3]"], [[null, 0, 0, 0], "[0]"]];
        CurvePointsPart: [[0, 127, null, null], [null, null, null, 0]]
            not [[[null, null, null, null], ""], [[-1, null, null, null], "[0]"], [[null, null, null, 128], "[3]"], [[0, 0, 0], ""]];
        CurveEdit: ["linear", "auto", [null, null, null, 127]] not [["keep", ""], [null, ""], [[null, null, null, null], ""], [[128, null, null, null], "[0]"]];
        BoneCurves: [{}, {"x": "auto", "y": [0, 0, 1, 1], "z": "linear", "rotation": "linear"}]
            not [[{"y": [0, 0, 0, null]}, "y[3]"], [{"z": "a"}, "z"], [{"rotation": [0, 0, 0, 128]}, "rotation[3]"], [{"fov": "auto"}, "fov"]];
        BoneCurve: ["auto", [1, 2, 3, 4], {"rotation": [1, 2, 3, 4]}] not [[null, ""], [[1, 2, 3, 128], "[3]"], [{"distance": "auto"}, "distance"]];
        CameraCurves: [{}, {"x": "auto", "y": "auto", "z": "auto", "rotation": "auto", "distance": "auto", "fov": [1, 2, 3, 4]}]
            not [[{"y": 0}, "y"], [{"distance": [0]}, "distance"], [{"fov": [-1, 0, 0, 0]}, "fov[0]"]];
        CameraCurve: ["auto", [1, 2, 3, 4], {"fov": "linear"}] not [[null, ""], [[1, 2, 3, 128], "[3]"], [{"frame": 0}, "frame"]];
        Rebuild: ["auto", "keep"] not [["linear", ""], [true, ""]];
        BoneKey: [{"frame": 0}, {"frame": 9_999_999, "position": [-1, 2, 3], "rotation_deg": [0, 900, 0], "physics": true, "curve": {"x": "auto"}},
            {"frame": 1, "rotation_quat": [0, -0.6, 0, 0.8], "curve": "auto"}]
            not [[{"position": [0, 0, 0]}, "frame"], [{"frame": -1}, "frame"], [{"frame": 10_000_000}, "frame"], [{"frame": 0, "position": [null, 0, 0]}, "position[0]"],
                [{"frame": 0, "rotation_deg": [0, null, 0]}, "rotation_deg[1]"], [{"frame": 0, "rotation_quat": [0, 0, 0]}, "rotation_quat"],
                [{"frame": 0, "rotation_deg": [0, 0, 0], "rotation_quat": [0, 0, 0, 1]}, "rotation_quat"],
                [{"frame": 0, "curve": {"distance": "auto"}}, "curve.distance"], [{"frame": 0, "curve": [0, 0, 0, null]}, "curve[3]"], [{"frame": 0, "visible": true}, "visible"]];
        MorphKey: [{"frame": 0}, {"frame": 9_999_999, "value": -0.25}, {"frame": 1, "value": 2}]
            not [[{"value": 1}, "frame"], [{"frame": -1}, "frame"], [{"frame": 10_000_000}, "frame"], [{"frame": 0, "value": 3.5e38}, "value"]];
        DisplayKey: [{"frame": 0}, {"frame": 9_999_999, "visible": false, "ik": [{"bone": "#1", "enabled": true}],
            "outside_parent": [{"bone": "右手", "parent": "ground"}]}]
            not [[{"visible": true}, "frame"], [{"frame": -1}, "frame"], [{"frame": 10_000_000}, "frame"],
                [{"frame": 0, "ik": [{"bone": "#1"}]}, "ik[0].enabled"],
                [{"frame": 0, "outside_parent": [{"bone": "右手"}]}, "outside_parent[0].parent"]];
        CameraKey: [{"frame": 0, "parent": null, "fov_deg": 1}, {"frame": 9_999_999, "position": [0, 10, 0], "rotation_deg": [0, 720, 0],
            "distance": -45, "fov_deg": 125, "orthographic": false, "parent": {"model": "m1", "bone": "頭"}, "curve": {"fov": "auto"}}, {"frame": 1}]
            not [[{"distance": 1}, "frame"], [{"frame": -1}, "frame"], [{"frame": 10_000_000}, "frame"], [{"frame": 0, "position": [0, 0, null]}, "position[2]"],
                [{"frame": 0, "rotation_deg": [null, 0, 0]}, "rotation_deg[0]"], [{"frame": 0, "distance": 3.5e38}, "distance"],
                [{"frame": 0, "fov_deg": 0}, "fov_deg"], [{"frame": 0, "fov_deg": 126}, "fov_deg"], [{"frame": 0, "fov_deg": 30.5}, "fov_deg"],
                [{"frame": 0, "parent": "ground"}, "parent"]];
        LightKey: [{"frame": 0}, {"frame": 9_999_999, "color": [0, 0.6, 1], "direction": [-5, -1, 0.5]}, {"frame": 1, "direction": [0, 0, 0]}]
            not [[{"color": [0, 0, 0]}, "frame"], [{"frame": -1}, "frame"], [{"frame": 10_000_000}, "frame"], [{"frame": 0, "color": [0, 0, 1.01]}, "color[2]"],
                [{"frame": 0, "color": [null, 0, 0]}, "color[0]"], [{"frame": 0, "direction": [0, null, 0]}, "direction[1]"]];
        ShadowMode: ["off", "mode1", "mode2"] not [["mode3", ""], [1, ""]];
        ShadowKey: [{"frame": 0, "range": 0}, {"frame": 9_999_999, "mode": "mode2", "range": 9999}, {"frame": 1, "range": 8875.5}, {"frame": 1}]
            not [[{"range": 1}, "frame"], [{"frame": -1}, "frame"], [{"frame": 10_000_000}, "frame"],
                [{"frame": 0, "range": -0.01}, "range"], [{"frame": 0, "range": 9999.01}, "range"]];
        GravityDirection: [[0, -1, 0], [0, 0, 1e-14], [5, 0, 0]] not [[[0, 0, 0], ""], [[0, -0.0, 1e-16], ""], [[0, null, 1], "[1]"], [[0, 1], ""]];
        GravityKey: [{"frame": 0}, {"frame": 9_999_999, "acceleration": -9.8, "direction": [0, -1, 0], "noise": 2_147_483_647, "noise_enabled": true},
            {"frame": 1, "noise": -2_147_483_648i64}]
            not [[{"noise": 1}, "frame"], [{"frame": -1}, "frame"], [{"frame": 10_000_000}, "frame"],
                [{"frame": 0, "acceleration": 3.5e38}, "acceleration"], [{"frame": 0, "direction": [0, 0, 0]}, "direction"], [{"frame": 0, "direction": [null, 1, 0]}, "direction[0]"],
                [{"frame": 0, "noise": 0.5}, "noise"], [{"frame": 0, "noise": 2_147_483_648u64}, "noise"], [{"frame": 0, "noise": -2_147_483_649i64}, "noise"]];
        AccessoryKey: [{"frame": 0, "parent": null, "opacity": 0}, {"frame": 9_999_999, "visible": true, "opacity": 1, "shadow": true,
            "parent": {"model": "m1"}, "position": [-9, 0, 9], "rotation_deg": [0, 720, 0], "scale": -10}, {"frame": 1}]
            not [[{"opacity": 1}, "frame"], [{"frame": -1}, "frame"], [{"frame": 10_000_000}, "frame"],
                [{"frame": 0, "opacity": -0.01}, "opacity"], [{"frame": 0, "opacity": 1.01}, "opacity"],
                [{"frame": 0, "parent": "ground"}, "parent"], [{"frame": 0, "position": [null, 0, 0]}, "position[0]"], [{"frame": 0, "rotation_deg": [null, 0, 0]}, "rotation_deg[0]"],
                [{"frame": 0, "scale": 3.5e38}, "scale"], [{"frame": 0, "additive": true}, "additive"]];
        Track: ["camera", "light", "shadow", "gravity", "display", "bone:右腕", "bone:a:b", "bone:a\n", "morph:#7", "accessory:a1"]
            not [["bone", ""], ["bone:", ""], ["camera:a", ""], ["bone:*", ""], ["bone:右*", ""], ["morph:@eye", ""], ["accessory:@a", ""], ["model:m1", ""], [null, ""]];
        BoneSet: ["@physics", "@root", "@unregistered", "@operable"] not [["@eye", ""], ["physics", ""]];
        MorphSet: ["@eyebrow", "@eye", "@lip", "@other", "@vertex", "@bone", "@uv"] not [["@root", ""], ["eye", ""]];
        TrackGlob: ["bone:右*", "morph:*", "accessory:*a", "bone:@physics", "morph:@uv", "bone:\n*"]
            not [["bone:右腕", ""], ["*", ""], ["camera*", ""], ["bone:@eye", ""], ["morph:@root", ""], ["accessory:@physics", ""], ["bone:@a*", ""], ["camera", ""]];
        Tracks: ["camera", "bone:右腕", "bone:右*", "morph:@lip"] not [["bone:", ""], ["bone:@lip", ""], [["camera"], ""]];
        SelectPart: [{"tracks": ["bone:*", "camera"]}, {"tracks": [], "from": 3, "to": 9_999_999, "physics": true},
            {"tracks": ["display"], "frames": [0, 9_999_999]}, {"tracks": [], "from": 9_999_999}, {"tracks": [], "to": 0}]
            not [[{"from": 0}, "tracks"], [{"tracks": "camera"}, "tracks"], [{"tracks": ["bone:"]}, "tracks[0]"], [{"tracks": [], "from": 2, "to": 1}, ""],
                [{"tracks": [], "from": -1}, "from"], [{"tracks": [], "from": 10_000_000}, "from"],
                [{"tracks": [], "to": -1}, "to"], [{"tracks": [], "to": 10_000_000}, "to"],
                [{"tracks": [], "frames": [-1]}, "frames[0]"], [{"tracks": [], "frames": [10_000_000]}, "frames[0]"],
                [{"tracks": [], "frames": [1], "from": 0}, "from"], [{"tracks": [], "frames": [1], "to": 1}, "to"]];
        Select: ["selected", {"tracks": ["bone:*"], "to": 10}, [{"tracks": ["bone:*"], "frames": [1]}, {"tracks": ["light"]}], []]
            not [["all", ""], [null, ""], [{}, "tracks"], [["selected"], "[0]"], [[{"tracks": [], "from": 1, "to": 0}], "[0]"]];
        RangeFamily: ["bone:*", "morph:*", "display"] not [["camera", ""], ["bone:a", ""]];
        LineFamily: ["bone:*", "morph:*", "camera", "light"] not [["display", ""], ["shadow", ""]];
        ScaleReal: [{}, {"scale": -2, "add": 0.5}, {"scale": 0.5, "add": -3}]
            not [[{"scale": 3.5e38}, "scale"], [{"add": -3.5e38}, "add"], [{"scale": [1, 1, 1]}, "scale"]];
        ScaleVec: [{}, {"scale": [-1, 2, 3], "add": [0, -1, 2]}] not [[{"scale": [null, 1, 1]}, "scale[0]"], [{"add": [0, 0, null]}, "add[2]"], [{"scale": 1}, "scale"]];
        StepCount: [-1000, -1, 1, 1000] not [[0, ""], [-1001, ""], [1001, ""], [0.5, ""], [null, ""]];
        SeekStep: [{"step": -1}] not [[{}, "step"], [{"step": 0}, "step"], [{"step": 1001}, "step"]];
        SeekTo: ["next", "previous"] not [["first", ""]];
        SeekTracks: ["selected_rows", ["bone:*", "camera"]] not [["selected", ""], ["camera", ""], [["bone:"], "[0]"]];
        SeekKey: [{"key": "next", "tracks": "selected_rows"}, {"key": "previous", "tracks": ["morph:あ"]}]
            not [[{"tracks": []}, "key"], [{"key": "next"}, "tracks"], [{"key": 1, "tracks": []}, "key"]];
        KeysSet: [{"track": "camera", "keys": [{"frame": 0, "fov_deg": 30}]},
            {"model": "m1", "track": "bone:右腕", "keys": [{"frame": 0, "rotation_deg": [1, 2, 3]}]},
            {"model": "m1", "track": "morph:あ", "keys": [{"frame": 0, "value": 1}]},
            {"model": "m1", "track": "display", "keys": [{"frame": 0, "visible": false}]},
            {"track": "display", "keys": []},
            {"track": "light", "keys": [{"frame": 0, "color": [1, 1, 1]}]},
            {"track": "shadow", "keys": [{"frame": 0, "range": 1}]},
            {"track": "gravity", "keys": [{"frame": 0, "noise": 1}]},
            {"track": "accessory:a1", "keys": [{"frame": 0, "opacity": 1}]}]
            not [[{"keys": []}, "track"], [{"track": "camera"}, "keys"], [{"track": "camera", "keys": {"frame": 0}}, "keys"],
                [{"model": "m1", "track": "camera", "keys": []}, "model"], [{"model": "m1", "track": "light", "keys": []}, "model"],
                [{"model": "m1", "track": "shadow", "keys": []}, "model"], [{"model": "m1", "track": "gravity", "keys": []}, "model"], [{"model": "m1", "track": "accessory:a1", "keys": []}, "model"],
                [{"track": "camera", "keys": [{"frame": 0, "value": 1}]}, "keys[0].value"], [{"track": "bone:a", "keys": [{"frame": 0, "value": 1}]}, "keys[0].value"],
                [{"track": "morph:a", "keys": [{"frame": 0, "position": [0, 0, 0]}]}, "keys[0].position"], [{"track": "display", "keys": [{"frame": 0, "value": 1}]}, "keys[0].value"],
                [{"track": "light", "keys": [{"frame": 0, "value": 1}]}, "keys[0].value"], [{"track": "shadow", "keys": [{"frame": 0, "value": 1}]}, "keys[0].value"],
                [{"track": "gravity", "keys": [{"frame": 0, "value": 1}]}, "keys[0].value"], [{"track": "accessory:a1", "keys": [{"frame": 0, "value": 1}]}, "keys[0].value"]];
        BonePose: [{"bone": "右腕", "rotation_deg": [null, 0, 300]}, {"bone": "#1", "position": [null, -2, 0], "rotation_quat": [0, -0.6, 0, 0.8]}, {"bone": "#1", "position": [0, 0, 0]}]
            not [[{"bone": "a"}, ""], [{"bone": "", "position": [0, 0, 0]}, "bone"], [{"position": [0, 0, 0]}, "bone"], [{"bone": "a", "rotation_deg": [0, 0, 0], "rotation_quat": [0, 0, 0, 1]}, "rotation_quat"],
                [{"bone": "a", "rotation_quat": [0, 0, 0, null]}, "rotation_quat[3]"]];
        Axis: ["x", "y", "z"] not [["w", ""], [0, ""]];
        RotationSpace: ["local", "view"] not [["global", ""]];
        Rotation: [{"axis": "x", "angle_deg": 400}, {"axis": "z", "angle_deg": -30, "space": "view", "view_deg": [0, -90, 400]}]
            not [[{"angle_deg": 1}, "axis"], [{"axis": "x"}, "angle_deg"], [{"axis": "x", "angle_deg": 3.5e38}, "angle_deg"],
                [{"axis": "x", "angle_deg": 1, "space": "view"}, "view_deg"], [{"axis": "x", "angle_deg": 1, "view_deg": [0, 0, 0]}, "view_deg"],
                [{"axis": "x", "angle_deg": 1, "space": "local", "view_deg": [0, 0, 0]}, "view_deg"], [{"axis": "x", "angle_deg": 1, "space": "view", "view_deg": [0, 0, null]}, "view_deg[2]"]];
        TranslationSpace: ["local", "global", "view"] not [["world", ""]];
        Translation: [{"delta": [1, -2, 3]}, {"delta": [1, 2, 3], "space": "local"},
            {"delta": [1, 2, 0], "space": "view", "view_deg": [0, -90, 400]}]
            not [[{}, "delta"], [{"delta": [null, 0, 0]}, "delta[0]"], [{"delta": [0, 0, 0], "space": "view"}, "view_deg"],
                [{"delta": [0, 0, 0], "view_deg": [0, 0, 0]}, "view_deg"], [{"delta": [0, 0, 0], "space": "local", "view_deg": [0, 0, 0]}, "view_deg"],
                [{"delta": [0, 0, 0], "space": "global", "view_deg": [0, 0, 0]}, "view_deg"], [{"delta": [0, 0, 1], "space": "view", "view_deg": [0, 0, 0]}, ""],
                [{"delta": [0, 0, 0], "space": "view", "view_deg": [null, 0, 0]}, "view_deg[0]"]];
        MorphWeight: [{"morph": "あ", "value": 1.5}, {"morph": "あ", "value": -1}]
            not [[{"value": 1}, "morph"], [{"morph": "あ"}, "value"], [{"morph": "", "value": 1}, "morph"], [{"morph": "あ", "value": 3.5e38}, "value"]];
        Gravity: [{}, {"acceleration": -9.8, "direction": [null, 5, null], "noise": -2_147_483_648i64, "noise_enabled": false}, {"noise": 2_147_483_647}]
            not [[{"acceleration": 3.5e38}, "acceleration"], [{"direction": [0, 1]}, "direction"],
                [{"noise": 2_147_483_648u64}, "noise"], [{"noise": -2_147_483_649i64}, "noise"], [{"noise_enabled": 1}, "noise_enabled"]];
        ModelFixAction: ["fit", "skip"] not [["error", ""]];
        ModelFix: [{"slot": 0, "action": "skip"}, {"slot": 254, "file": abs("a.pmx"), "action": "fit"}, {"slot": 1, "file": abs("a.pmx")}, {"slot": 1, "action": "fit"}]
            not [[{"action": "skip"}, "slot"], [{"slot": 1}, ""], [{"slot": -1, "action": "skip"}, "slot"], [{"slot": 255, "action": "skip"}, "slot"],
                [{"slot": 1, "file": abs("a.pmx"), "action": "skip"}, "file"], [{"slot": 1, "file": "a.pmx"}, "file"]];
        BoneName: [{"bone": "頭", "name": "head"}, {"bone": "頭", "name": ""}] not [[{"name": "a"}, "bone"], [{"bone": "頭"}, "name"], [{"bone": "", "name": "a"}, "bone"]];
        MorphName: [{"morph": "あ", "name": "a"}, {"morph": "あ", "name": ""}] not [[{"name": "a"}, "morph"], [{"morph": "あ"}, "name"], [{"morph": "", "name": "a"}, "morph"]];
        GroupName: [{"group": "#1", "name": "body"}, {"group": "#1", "name": ""}] not [[{"name": "a"}, "group"], [{"group": "#1"}, "name"], [{"group": 1, "name": "a"}, "group"]];
        EnglishNames: [{}, {"name": "Miku", "comment": "a\nb", "bones": [{"bone": "頭", "name": "head"}],
            "morphs": [{"morph": "あ", "name": "a"}], "groups": [{"group": "腕", "name": "arm"}]}]
            not [[{"bones": [{"bone": "頭"}]}, "bones[0].name"],
                [{"morphs": [{"name": "a"}]}, "morphs[0].morph"], [{"groups": [{"name": "a"}]}, "groups[0].group"]];
        ToonFile: [{"slot": 1, "file": null}, {"slot": 10, "file": "a.bmp"}] not [[{"file": null}, "slot"], [{"slot": 1}, "file"], [{"slot": 0, "file": null}, "slot"], [{"slot": 11, "file": null}, "slot"], [{"slot": 1, "file": 1}, "file"]];
        EditKind: ["update", "add", "delete"] not [["remove", ""]];
        BodyShape: ["sphere", "box", "capsule"] not [["cube", ""]];
        BodyMode: ["bone", "physics", "physics_aligned"] not [["static", ""]];
        BodyEdit: [{"body": "#1", "mass": 0}, {"body": "#1", "size": [0.1]}, {"do": "delete", "body": "頭"}, {"do": "add"}, {"do": "add", "copy_from": "頭", "name": "a", "group": 1},
            {"body": "#1", "copy_from": "頭", "name": "a", "bone": null, "shape": "box", "size": [0.1, null, 3], "position": [null, -9, 0],
             "rotation_deg": [null, 0, 900], "mode": "physics", "mass": 9, "group": 16, "no_collide_groups": [1, 16],
             "linear_damping": -0.5, "angular_damping": 1.5, "restitution": -2, "friction": 2}, {"body": "#1", "bone": "頭", "linear_damping": 2, "angular_damping": -1, "restitution": 2, "friction": -2}]
            not [[{"mass": 1}, "body"], [{"do": "update"}, "body"], [{"do": "delete"}, "body"], [{"do": "add", "body": "#1"}, "body"],
                [{"body": "#1", "bone": ""}, "bone"],
                [{"body": "#1", "size": [0.09]}, "size[0]"], [{"body": "#1", "size": []}, "size"], [{"body": "#1", "size": [1, 1, 1, 1]}, "size"],
                [{"body": "#1", "mass": -0.01}, "mass"], [{"body": "#1", "group": 0}, "group"], [{"body": "#1", "group": 17}, "group"],
                [{"body": "#1", "no_collide_groups": [0]}, "no_collide_groups[0]"], [{"body": "#1", "no_collide_groups": [17]}, "no_collide_groups[0]"],
                [{"do": "delete", "body": "#1", "copy_from": "a"}, "copy_from"], [{"do": "delete", "body": "#1", "name": "a"}, "name"], [{"do": "delete", "body": "#1", "bone": "a"}, "bone"],
                [{"do": "delete", "body": "#1", "shape": "box"}, "shape"], [{"do": "delete", "body": "#1", "size": [1]}, "size"], [{"do": "delete", "body": "#1", "position": [0, 0, 0]}, "position"],
                [{"do": "delete", "body": "#1", "rotation_deg": [0, 0, 0]}, "rotation_deg"], [{"do": "delete", "body": "#1", "mode": "bone"}, "mode"], [{"do": "delete", "body": "#1", "mass": 1}, "mass"],
                [{"do": "delete", "body": "#1", "group": 1}, "group"], [{"do": "delete", "body": "#1", "no_collide_groups": []}, "no_collide_groups"], [{"do": "delete", "body": "#1", "linear_damping": 0}, "linear_damping"],
                [{"do": "delete", "body": "#1", "angular_damping": 0}, "angular_damping"], [{"do": "delete", "body": "#1", "restitution": 0}, "restitution"], [{"do": "delete", "body": "#1", "friction": 0}, "friction"]];
        JointAngle: [[-180, -89.9, null], [500, 89.9, 0], [null, null, null]] not [[[0, 90, 0], ""], [[null, -90, null], ""], [[0, 0], ""], [[3.5e38, 0, 0], "[0]"]];
        JointEdit: [{"joint": "#1"}, {"do": "delete", "joint": "a"}, {"do": "add"}, {"do": "add", "at_bone": "頭", "body_a": "a", "body_b": "b"},
            {"joint": "#1", "copy_from": "b", "name": "a", "position": [null, -9, 9], "rotation_deg": [null, -9, 90], "move_min": [null, -9, 0],
             "move_max": [null, 9, 0], "rotation_min_deg": [-10, null, -10], "rotation_max_deg": [10, null, 10],
             "spring_move": [null, -9, 9], "spring_rotation": [null, -9, 9]}]
            not [[{}, "joint"], [{"do": "update"}, "joint"], [{"do": "delete"}, "joint"], [{"do": "add", "joint": "#1"}, "joint"],
                [{"joint": "#1", "position": [0, 0, 0], "at_bone": "頭"}, "at_bone"], [{"joint": "#1", "at_bone": ""}, "at_bone"],
                [{"joint": "#1", "rotation_min_deg": [0, -90, 0]}, "rotation_min_deg"], [{"joint": "#1", "rotation_max_deg": [0, 90, 0]}, "rotation_max_deg"],
                [{"do": "delete", "joint": "a", "copy_from": "a"}, "copy_from"], [{"do": "delete", "joint": "a", "name": "a"}, "name"], [{"do": "delete", "joint": "a", "body_a": "a"}, "body_a"],
                [{"do": "delete", "joint": "a", "body_b": "a"}, "body_b"], [{"do": "delete", "joint": "a", "position": [0, 0, 0]}, "position"], [{"do": "delete", "joint": "a", "at_bone": "a"}, "at_bone"],
                [{"do": "delete", "joint": "a", "rotation_deg": [0, 0, 0]}, "rotation_deg"], [{"do": "delete", "joint": "a", "move_min": [0, 0, 0]}, "move_min"], [{"do": "delete", "joint": "a", "move_max": [0, 0, 0]}, "move_max"],
                [{"do": "delete", "joint": "a", "rotation_min_deg": [0, 0, 0]}, "rotation_min_deg"], [{"do": "delete", "joint": "a", "rotation_max_deg": [0, 0, 0]}, "rotation_max_deg"],
                [{"do": "delete", "joint": "a", "spring_move": [0, 0, 0]}, "spring_move"], [{"do": "delete", "joint": "a", "spring_rotation": [0, 0, 0]}, "spring_rotation"]];
        ModelObject: [{"model": "m1"}] not [[{}, "model"], [{"model": ""}, "model"]];
        AccessoryObject: [{"accessory": "a1"}] not [[{}, "accessory"], [{"accessory": ""}, "accessory"]];
        EffectObject: [{"model": "m1"}, {"accessory": "a1"}] not [["m1", ""], [{"model": "m1", "material": 0}, "material"], [{"model": "m1", "accessory": "a1"}, "accessory"]];
        ModelPart: [{"model": "m1", "material": 0}, {"model": "m1"}, {"model": "m1", "material": 65535}]
            not [[{"material": 0}, "model"], [{"model": ""}, "model"], [{"model": "m1", "material": -1}, "material"], [{"model": "m1", "material": 65536}, "material"]];
        EffectPart: [{"model": "m1", "material": 65535}, {"accessory": "a1"}] not [["m1", ""], [{"accessory": "a1", "material": 0}, "material"]];
        EffectTarget: ["default", {"model": "m1", "material": 3}, {"accessory": "a1"}] not [["all", ""], [null, ""], [{"accessory": "a1", "material": 0}, "material"]];
        OffscreenOf: [{"name": "a", "effect": "b"}] not [[{"effect": "b"}, "name"], [{"name": "a"}, "effect"]];
        Offscreen: ["a", {"name": "a", "effect": "b"}] not [[null, ""], [{"name": "a"}, "effect"]];
        OniSource: [{"oni": abs("a.oni")}] not [[{}, "oni"], [{"oni": abs("a.txt")}, "oni"]];
        FramesSource: [{"frames": abs("a.json")}] not [[{}, "frames"], [{"frames": "a.json"}, "frames"]];
        MocapSource: ["virtual", "device", {"oni": abs("a.oni")}, {"frames": abs("a.json")}] not [["kinect", ""], [null, ""], [{"oni": "a.oni"}, "oni"]];
        ShotView: [{"position": [-9, 0, 0], "rotation_deg": [0, 720, 0], "distance": -45, "fov_deg": 1, "orthographic": true},
            {"position": [0, 0, 0], "rotation_deg": [0, 0, 0], "distance": 45, "fov_deg": 125}]
            not [[{"rotation_deg": [0, 0, 0], "distance": 45, "fov_deg": 30}, "position"], [{"position": [0, 0, 0], "distance": 45, "fov_deg": 30}, "rotation_deg"],
                [{"position": [0, 0, 0], "rotation_deg": [0, 0, 0], "fov_deg": 30}, "distance"], [{"position": [0, 0, 0], "rotation_deg": [0, 0, 0], "distance": 45}, "fov_deg"],
                [{"position": [null, 0, 0], "rotation_deg": [0, 0, 0], "distance": 45, "fov_deg": 30}, "position[0]"], [{"position": [0, 0, 0], "rotation_deg": [null, 0, 0], "distance": 45, "fov_deg": 30}, "rotation_deg[0]"],
                [{"position": [0, 0, 0], "rotation_deg": [0, 0, 0], "distance": 3.5e38, "fov_deg": 30}, "distance"], [{"position": [0, 0, 0], "rotation_deg": [0, 0, 0], "distance": 45, "fov_deg": 0}, "fov_deg"],
                [{"position": [0, 0, 0], "rotation_deg": [0, 0, 0], "distance": 45, "fov_deg": 126}, "fov_deg"]];
        ShotCamera: ["track", "live", "front", "back", "left", "right", "top", "bottom", "near_ground",
            {"position": [0, 0, 0], "rotation_deg": [0, 0, 0], "distance": 45, "fov_deg": 30}] not [["camera", ""], [null, ""], [{"position": [0, 0, 0], "rotation_deg": [0, 0, 0], "distance": 45}, "fov_deg"]];
        PanelStates: [{}, {"camera": true, "light": true, "accessory": true, "bone": true, "morph": true, "self_shadow": false}]
            not [[{"camera": 1}, "camera"], [{"timeline": true}, "timeline"]];
        GroupState: [{"group": "腕", "expanded": true}, {"model": "m1", "group": "表情", "folded": false}]
            not [[{"group": "腕"}, ""], [{"expanded": true}, "group"], [{"model": "", "group": "腕", "folded": true}, "model"], [{"group": 1, "folded": true}, "group"]];
        TimelineScroll: [{}, {"track": "camera", "model": "m1", "first_frame": 0}, {"first_frame": 9_999_999}]
            not [[{"track": "bone:*"}, "track"], [{"model": ""}, "model"], [{"first_frame": -1}, "first_frame"], [{"first_frame": 10_000_000}, "first_frame"]];
        BakeProject: ["current", abs("a.pmm")] not [["a.pmm", ""], [null, ""]];
        InteropBake: [{"project": "current", "end": 3_999_999}, {"project": abs("a.pmm"), "end": 0, "settle_steps": 3_999_999},
            {"project": abs("a.pmm"), "end": 0, "recording": abs("a.timed")}]
            not [[{"end": 0}, "project"], [{"project": "current"}, "end"], [{"project": "current", "end": -1}, "end"], [{"project": "current", "end": 4_000_000}, "end"],
                [{"project": "current", "end": 0, "settle_steps": -1}, "settle_steps"], [{"project": "current", "end": 0, "settle_steps": 4_000_000}, "settle_steps"],
                [{"project": "current", "end": 0, "recording": "a"}, "recording"],
                [{"project": "current", "end": 0, "settle_steps": 1, "recording": abs("a.timed")}, "recording"]];
        ReduceTolerance: [{"position_mm": 0.001, "rotation_deg": 180}, {"position_mm": 3.4e38, "rotation_deg": 0.001}]
            not [[{"rotation_deg": 1}, "position_mm"], [{"position_mm": 1}, "rotation_deg"], [{"position_mm": 0, "rotation_deg": 1}, "position_mm"], [{"position_mm": 1, "rotation_deg": 0}, "rotation_deg"],
                [{"position_mm": 1, "rotation_deg": 180.01}, "rotation_deg"]];
        ReduceCurve: ["linear", "bezier"] not [["auto", ""]];
        InteropReduce: [{"max_bone_keys": 600_000}, {"tolerance": {"position_mm": 1, "rotation_deg": 1}},
            {"tolerance": {"position_mm": 1, "rotation_deg": 1}, "max_bone_keys": 1, "keep_frames": {"from": 0, "to": 1},
             "joint_mm": 0.001, "joint_weight": 9.5, "interpolation": "bezier"}]
            not [[{}, ""], [{"max_bone_keys": 0}, "max_bone_keys"], [{"max_bone_keys": 600_001}, "max_bone_keys"],
                [{"max_bone_keys": 1, "keep_frames": {"from": 0, "to": 1}}, "tolerance"], [{"max_bone_keys": 1, "joint_mm": 1}, "tolerance"],
                [{"max_bone_keys": 1, "joint_weight": 1}, "tolerance"], [{"max_bone_keys": 1, "interpolation": "bezier"}, "tolerance"],
                [{"tolerance": {"position_mm": 1, "rotation_deg": 1}, "keep_frames": {"from": 0, "to": 1}}, "max_bone_keys"], [{"tolerance": {"position_mm": 1, "rotation_deg": 1}, "joint_mm": 1}, "max_bone_keys"],
                [{"tolerance": {"position_mm": 1, "rotation_deg": 1}, "joint_weight": 1}, "max_bone_keys"], [{"tolerance": {"position_mm": 1, "rotation_deg": 1}, "interpolation": "bezier"}, "max_bone_keys"],
                [{"tolerance": {"position_mm": 1, "rotation_deg": 1}, "max_bone_keys": 1, "keep_frames": {"from": 1, "to": 0}}, "keep_frames"],
                [{"tolerance": {"position_mm": 1, "rotation_deg": 1}, "max_bone_keys": 1, "joint_mm": 0}, "joint_mm"],
                [{"tolerance": {"position_mm": 1, "rotation_deg": 1}, "max_bone_keys": 1, "joint_weight": -0.01}, "joint_weight"]];
        Step: [{"op": "a.b"}, {"op": "", "path": null}] not [[{}, "op"], [{"op": 1}, "op"], [{"op": null}, "op"], ["a.b", ""], [null, ""]];
        Read: [{}, {"reads": []}, {"reads": [{"op": "project.get"}, {"op": "keys.get", "tracks": ["camera"]}]}]
            not [[{"reads": {"op": "a"}}, "reads"], [{"reads": [{"op": "a"}, {}]}, "reads[1].op"], [{"reads": ["a"]}, "reads[0]"], [{"ops": []}, "ops"]];
        RenderPhysics: ["from_start", "preroll", "settled", "none"] not [["live", ""], [null, ""]];
        RenderDisplay: [{}, {"hide_models": true, "transparent_models": false, "wireframe": true, "rigid_bodies": true}] not [[{"wireframe": 1}, "wireframe"], [{"bones": true}, "bones"]];
        Located: [{"bone": "頭"}, {"model": "m1", "bone": "#1"}] not [[{"model": "m1"}, "bone"], [{"model": "", "bone": "頭"}, "model"]];
        Render: [{}, {"frames": [0, 9_999_999], "from": 9_999_999, "camera": "front", "size": 64, "physics": "none", "effects": false,
            "display": {"wireframe": true}, "locate": [{"bone": "頭"}]}, {"frames": [1, 2, 3, 4, 5, 6, 7, 8, 9], "size": 1536}]
            not [[{"frames": []}, "frames"], [{"frames": [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]}, "frames"], [{"frames": [-1]}, "frames[0]"], [{"from": -1}, "from"],
                [{"camera": "a"}, "camera"], [{"size": 63}, "size"], [{"size": 1537}, "size"], [{"physics": "live"}, "physics"], [{"effects": 1}, "effects"],
                [{"display": {"bones": true}}, "display.bones"], [{"locate": [{}]}, "locate[0].bone"]];
        Edit: [{"ops": []}, {"ops": [{"op": "keys.set", "keys": []}], "dry_run": true, "preview": {"frames": [0]}, "base": "a"}]
            not [[{}, "ops"], [{"ops": [{}]}, "ops[0].op"], [{"ops": [], "dry_run": 1}, "dry_run"], [{"ops": [], "preview": {"size": 1}}, "preview.size"], [{"ops": [], "base": 1}, "base"]];
        Export: [{"ops": [{"op": "project.save"}]}] not [[{}, "ops"], [{"ops": [], "dry_run": true}, "dry_run"]];
        Job: [{}, {"job": "a", "wait_s": 25, "cancel": true, "keep_partial": true}, {"cancel": true}]
            not [[{"job": 1}, "job"], [{"wait_s": -1}, "wait_s"], [{"wait_s": 26}, "wait_s"], [{"keep_partial": true}, ""], [{"keep_partial": true, "cancel": false}, ""]];
        Help: [{}, {"ops": ["keys.set"], "search": "カメラ"}] not [[{"ops": "keys.set"}, "ops"], [{"search": 1}, "search"]];
    }
}

#[test]
fn every_type_of_the_module_has_cases() {
    let source = include_str!("../src/spec.rs");
    let declared = source.lines().filter_map(|line| {
        let line = line.trim();
        let name = ["pub struct ", "pub enum ", "pub type "]
            .iter()
            .find_map(|start| line.strip_prefix(start))
            .or_else(|| line.contains(": Text::").then_some(line))?;
        let end = name.find(|c: char| !c.is_alphanumeric())?;
        Some(&name[..end])
    });
    // `Unit` is a range of `Num`, and `Keys` has no meaning without the track of `KeysSet`.
    let mut declared: Vec<_> = declared
        .filter(|n| !["", "Unit", "Keys"].contains(n))
        .collect();
    let cases = cases();
    let mut tested: Vec<_> = cases.iter().map(|c| c.name).collect();
    declared.sort();
    tested.sort();
    assert_eq!(declared, tested);
    // All of them share one `Types`, which panics on two types of one name.
    let mut types = Types::new();
    cases.iter().for_each(|c| drop((c.label)(&mut types)));
}

#[test]
fn a_missing_field_means_what_the_table_says() {
    let mut defaults = Vec::new();
    for case in cases() {
        let schema = (case.schema)();
        for (field, schema) in schema["properties"].as_object().into_iter().flatten() {
            if let Some(default) = schema.get("default") {
                defaults.push(format!("{}.{field}={default}", case.name));
            }
        }
    }
    assert_eq!(
        defaults,
        [
            "BoneAt.bone=\"#0\"",
            "SelectPart.from=0",
            "ScaleReal.add=0",
            "ScaleReal.scale=1",
            "ScaleVec.add=[0,0,0]",
            "ScaleVec.scale=[1,1,1]",
            "Rotation.space=\"local\"",
            "Translation.space=\"global\"",
            "BodyEdit.do=\"update\"",
            "JointEdit.do=\"update\"",
            "ShotView.orthographic=false",
            "InteropBake.settle_steps=0",
            "InteropReduce.interpolation=\"linear\"",
            "InteropReduce.joint_weight=0",
            "Render.camera=\"track\"",
            "Render.effects=true",
            "Render.from=0",
            "Render.physics=\"from_start\"",
            "Render.size=768",
            "Edit.dry_run=false",
            "Job.cancel=false",
            "Job.keep_partial=false",
            "Job.wait_s=0",
        ]
    );
}

/// Equal as JSON Schema sees it, so that 30.0 may come back as 30.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b))
        }
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len() && a.iter().all(|(k, v)| b.get(k).is_some_and(|w| same(v, w)))
        }
        _ => a == b,
    }
}

#[test]
fn good_values_come_back_unchanged() {
    for case in cases() {
        for good in &case.good {
            let back = (case.judge)(good);
            assert!(
                back.as_ref().is_ok_and(|b| same(b, good)),
                "{}: {good} came back as {back:?}",
                case.name
            );
        }
    }
}

#[test]
fn bad_values_have_errors_at_the_wrong_parts() {
    let mut wrong = Vec::new();
    for case in cases() {
        for bad in &case.bad {
            let errors = (case.judge)(&bad[0]).err().unwrap_or_default();
            let places: Vec<_> = errors.list().iter().map(|e| e.at.as_str()).collect();
            if places != bad[1..] {
                wrong.push(format!(
                    "{}: {} has errors at {places:?}",
                    case.name, bad[0]
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn null_is_a_value_of_few_fields() {
    let mut fields = Vec::new();
    for case in cases() {
        for good in &case.good {
            for key in good.as_object().into_iter().flat_map(|map| map.keys()) {
                let mut with_null = good.clone();
                with_null[key] = Value::Null;
                if (case.judge)(&with_null).is_ok() {
                    fields.push(format!("{}.{key}", case.name));
                }
            }
        }
    }
    fields.dedup();
    assert_eq!(
        fields,
        [
            "ParentLink.parent",
            "CameraKey.parent",
            "AccessoryKey.parent",
            "ToonFile.file",
            "BodyEdit.bone",
            // An argument of the operation, which checks it itself.
            "Step.path",
        ]
    );
}

#[test]
fn numbers_come_back_as_the_same_f32() {
    // The bits walk over the whole range of f32 in steps of a prime.
    for bits in (0..=u32::MAX).step_by(65_537) {
        let n = f32::from_bits(bits);
        if n.is_finite() && f64::from(n.abs()) <= 3.4e38 {
            let back = parse::<Vec3>(&json!([0, 0, Vec3::json(&[n, n, n])[0]])).unwrap()[2];
            assert_eq!((back, back.is_sign_negative()), (n, n.is_sign_negative()));
        }
    }
    assert_eq!(Vec3::json(&[0.1, 1.0, -2.5]).to_string(), "[0.1,1.0,-2.5]");
}

/// `good` with one part changed, for every part and every change.
fn mutations(good: &Value) -> Vec<Value> {
    let odd = json!([
        null, true, "", "x", "#1", "@root", "bone:*", "bone:a*", "bone:@x", "bone:@a*", "bone:#1", "bone:", "camera",
        "camera\n", "Camera", "linear", "default", "root", "view", "skip", "update", "delete", "add", "/a", "a/b.x", "/a.x\n", "/a.fx", "C:a.x", "\\a", "C:\\a", "c:/a.x", "\\\\host\\a",
        0, -0.0, -1, 0.5, 1, 1.0, 1.5, 30.0, 89.999999, 90, -90, 127, 128, 254, 255, 9999.5, 10_000_000,
        2_147_483_648u64, 18_446_744_073_709_551_615u64, 1e-20, 1e19, 3.4e38, 3.5e38, 1e300, -1e300,
        [], {}, [null], [0], [0, 0], [0, 0, 0], [0, 0, 0, 0], [null, null, null], [null, null, null, null],
        [1, 1e-16, "a"], [1, 95, 1], [1, 2, 3, 4], [1, 2, 3, 4, 5], {"model": "m1"}, {"accessory": "a1"}, {"model": "m1", "accessory": "a1"}
    ]);
    let odd = odd.as_array().unwrap();
    let mut out: Vec<Value> = odd.clone();
    let put_back = |inner: Vec<Value>, put: &dyn Fn(&mut Value, Value), out: &mut Vec<Value>| {
        for v in inner {
            let mut whole = good.clone();
            put(&mut whole, v);
            out.push(whole);
        }
    };
    match good {
        Value::Array(list) => {
            for (i, item) in list.iter().enumerate() {
                put_back(mutations(item), &|whole, v| whole[i] = v, &mut out);
            }
            let mut longer = list.clone();
            longer.extend(list.first().cloned());
            out.push(longer.into());
            out.push(list.iter().skip(1).cloned().collect());
        }
        Value::Object(map) => {
            for (key, item) in map {
                put_back(
                    mutations(item),
                    &|whole, v| whole[key.as_str()] = v,
                    &mut out,
                );
                let mut less = map.clone();
                less.remove(key);
                out.push(less.clone().into());
                less.insert(format!("{key}x"), item.clone());
                out.push(less.into());
            }
        }
        _ => {}
    }
    out
}

/// Fields of `other` that `good` does not have, added one at a time.
fn merged(good: &Value, other: &Value) -> Vec<Value> {
    let (Some(good), Some(other)) = (good.as_object(), other.as_object()) else {
        return Vec::new();
    };
    let new = other.iter().filter(|(k, _)| !good.contains_key(*k));
    new.map(|(k, v)| {
        let mut both = good.clone();
        both.insert(k.clone(), v.clone());
        both.into()
    })
    .collect()
}

#[test]
fn the_schemas_are_valid_and_agree_with_the_reader() {
    let cases = cases();
    let mut input = Vec::new();
    for case in &cases {
        let mut values = case.good.clone();
        values.extend(case.bad.iter().map(|bad| bad[0].clone()));
        for good in &case.good {
            values.extend(mutations(good));
            values.extend(case.good.iter().flat_map(|other| merged(good, other)));
        }
        input.push(json!([(case.schema)(), values]));
    }
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/schema_check.py");
    let python = |args: &[&str]| {
        let mut command = Command::new("python3");
        command
            .arg("-I")
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped());
        command
    };
    let probe = python(&["-c", "import jsonschema"])
        .stderr(Stdio::null())
        .status();
    if !probe.is_ok_and(|s| s.success()) {
        // CI greps for this line.
        eprintln!("SKIP: no Python jsonschema");
        return;
    }
    let mut child = python(&[script]).spawn().unwrap();
    let text = serde_json::to_vec(&input).unwrap();
    child.stdin.take().unwrap().write_all(&text).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "a schema is not valid");

    let verdicts: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    let mut wrong = Vec::new();
    let mut accepted = 0;
    for ((case, input), verdicts) in cases.iter().zip(&input).zip(&verdicts) {
        let values = input[1].as_array().unwrap();
        assert_eq!(values.len(), verdicts.as_array().unwrap().len());
        for (value, by_schema) in values.iter().zip(verdicts.as_array().unwrap()) {
            let read = (case.judge)(value);
            accepted += usize::from(read.is_ok());
            // The conditions of these types that a Schema cannot express.
            let across = [
                "from は to 以下にします",
                "同じフレームのキーが、この前にもあります",
            ];
            let across_only =
                matches!(&read, Err(e) if e.list().iter().all(|e| across.contains(&&*e.message)));
            if by_schema.as_bool() != Some(read.is_ok() || across_only) {
                wrong.push(format!(
                    "{}: {value}: schema {by_schema}, reader {read:?}",
                    case.name
                ));
            }
        }
    }
    let total: usize = input.iter().map(|i| i[1].as_array().unwrap().len()).sum();
    println!("{total} values, {accepted} accepted");
    assert!(
        wrong.is_empty(),
        "{} of {total}:\n{}",
        wrong.len(),
        wrong[..wrong.len().min(20)].join("\n")
    );
}

#[test]
fn numbers_that_are_not_finite_are_refused() {
    for text in ["[NaN,0,0]", "[Infinity,0,0]", "[1e999,0,0]"] {
        assert!(serde_json::from_str::<Value>(text).is_err(), "{text}");
    }
    // Where Rust code builds the value, serde_json has already turned NaN into null.
    for n in [f64::NAN, f64::INFINITY, 1e39] {
        assert_eq!(problems::<Vec3>(json!([n, 0, 0])).len(), 1, "{n}");
    }
}

#[test]
fn four_mistakes_in_keys_set_are_reported_with_their_places() {
    let mut errors = Errors::default();
    let args = json!({ "track": "camera", "keys": [
        { "frame": -1, "distance": 45 },
        { "frame": 30, "rotaton_deg": [0, 0, 0], "fov_deg": 200, "position": [0, "10", 0] },
    ] });
    let ops = At::Key(&At::Root, "ops");
    assert_eq!(
        read::<KeysSet>("keys.set", &args, &At::Index(&ops, 1), &mut errors),
        None
    );
    let form = "keys.set(model?:Model, track:Track, keys:[KeyValue])";
    let e = |at: &str, message: &str, got: Option<&str>| {
        let mut e = json!({ "code": "BAD_ARGS", "at": at, "message": message, "usage": form, "retry": "fix_args" });
        if let Some(got) = got {
            e["got"] = got.into();
        }
        e
    };
    let mut unknown = e(
        "ops[1].keys[1].rotaton_deg",
        "知らない項目です。rotation_deg の間違いではありませんか",
        None,
    );
    unknown["candidates"] = json!(["rotation_deg"]);
    let expected = json!({ "ok": false, "applied": false, "errors": [
        e("ops[1].keys[0].frame", "int[0..9999999] の範囲外です", Some("-1")),
        unknown,
        e("ops[1].keys[1].position[1]", "real が必要です", Some("\"10\"")),
        e("ops[1].keys[1].fov_deg", "int[1..125] の範囲外です", Some("200")),
    ] });
    assert_eq!(errors.to_json(), expected);
}

#[test]
fn the_track_decides_the_fields_of_its_keys() {
    let set = |track: &str, key: Value| problems::<KeysSet>(json!({"track": track, "keys": [key]}));
    assert_eq!(
        set("bone:右腕", json!({"frame": 0, "physics": true})),
        [""; 0]
    );
    let wrong = set("morph:あ", json!({"frame": 0, "physics": true}));
    assert_eq!(
        wrong,
        ["keys[0].physics: 知らない項目です。使える項目は candidates にあります | frame value"]
    );
    // A wrong track does not hide the mistakes in the keys.
    let wrong = set("camra", json!({"frame": 0, "fov_deg": 0, "distance": 1}));
    assert_eq!(
        wrong,
        [
            "track: 系列の書き方が違います | camera",
            "keys[0].fov_deg: int[1..125] の範囲外です"
        ]
    );
    let wrong = set("bone:右*", json!({"frame": 0, "value": 1}));
    assert_eq!(wrong.len(), 2, "{wrong:?}");
    assert!(
        wrong[1].starts_with("keys[0].value: 知らない項目です"),
        "{wrong:?}"
    );
    let args = json!({"track": "camra", "keys": {"frame": 0}});
    assert_eq!(problems::<KeysSet>(args)[1], "keys: [CameraKey] が必要です");
    let args = json!({"track": "accessory:@s", "keys": [{"frame": 0, "opacty": 1}], "model": "m1"});
    let wrong = problems::<KeysSet>(args);
    assert_eq!(
        wrong[1..],
        [
            "model: 場面の系列には渡せません",
            "keys[0].opacty: 知らない項目です。opacity の間違いではありませんか | opacity"
        ]
    );
    // Without a usable track, the fields of the keys show the kind.
    let wrong = set("?", json!({"frame": 0, "fov_deg": 0, "distance": 1}));
    assert_eq!(wrong[1], "keys[0].fov_deg: int[1..125] の範囲外です");
    let args = json!({"model": "m1", "track": "light", "keys": []});
    assert_eq!(
        problems::<KeysSet>(args),
        ["model: 場面の系列には渡せません"]
    );
}

#[test]
fn choices_explain_the_alternative_that_was_meant() {
    assert_eq!(
        problems::<Curve>(json!("liner")),
        [": 知らない値です。linear の間違いではありませんか | linear"]
    );
    assert_eq!(
        problems::<BoneKey>(json!({"frame": 0, "curve": {"x": [1, 2, 3, 128]}})),
        ["curve.x[3]: int[0..127] の範囲外です"]
    );
    assert_eq!(
        problems::<EffectTarget>(json!({"model": "m1", "materal": 1})),
        ["materal: 知らない項目です。material の間違いではありませんか | material"]
    );
    assert_eq!(
        problems::<MocapSource>(json!({"frames": "a.json"})),
        ["frames: この OS の絶対パスが必要です"]
    );
    assert_eq!(
        problems::<Select>(json!([{"tracks": ["bone:@phisics"]}])),
        ["[0].tracks[0]: 知らない値です。@physics の間違いではありませんか | @physics"]
    );
    assert_eq!(
        problems::<Select>(json!(5)),
        [": 次のどれかが必要です: selected|SelectPart|[SelectPart] | selected"]
    );
    assert_eq!(
        problems::<Track>(json!("bone:右*")),
        [": ここでは系列を 1 つだけ指します。@ で始まる名前と * を含む名前は #番号 で指します"]
    );
    // An accessory has no number.
    assert_eq!(
        problems::<Track>(json!("accessory:@stage.x")),
        [": ここでは系列を 1 つだけ指します。@ で始まる名前と * を含む名前のアクセサリは a1 のような ID で指します"]
    );
    // The word is suggested only for a typo of it, not for a path that starts with it.
    assert_eq!(
        problems::<BakeProject>(json!("current.pmm")),
        [": この OS の絶対パスが必要です"]
    );
    assert_eq!(
        problems::<BakeProject>(json!("curent")),
        [": 知らない値です。current の間違いではありませんか | current"]
    );
}

#[test]
fn a_path_of_another_system_is_not_absolute() {
    let paths = [
        "/a",
        r"C:\a",
        "c:/a",
        r"\\host\a",
        r"\\?\C:\a",
        r"\a",
        "C:a",
        "C:",
        "a",
        "",
    ];
    let accepted = paths.map(|p| parse::<WritePath>(&json!(p)).is_ok());
    assert_eq!(
        accepted,
        paths.map(|p| std::path::Path::new(p).is_absolute())
    );
    let schema = WritePath::schema();
    assert_eq!(accepted[0], !cfg!(windows), "{schema}");
    assert_eq!(accepted[1], cfg!(windows), "{schema}");
}

#[test]
fn rules_name_the_field_that_breaks_them() {
    let select = json!({"tracks": [], "frames": [1], "to": 3});
    assert_eq!(
        problems::<SelectPart>(select),
        ["to: frames と同時に渡せません"]
    );
    let select = json!({"tracks": [], "from": 9, "to": 3});
    assert_eq!(
        problems::<SelectPart>(select),
        [": from は to 以下にします"]
    );
    assert_eq!(
        problems::<BodyEdit>(json!({"mass": 1})),
        ["body: do が update のときは必要です"]
    );
    assert_eq!(
        problems::<BodyEdit>(json!({"do": "delete", "body": "#1", "mass": 1})),
        ["mass: do が delete のときは渡せません"]
    );
    assert_eq!(
        problems::<BonePose>(json!({"bone": "頭"})),
        [": position、rotation_deg、rotation_quat のどれかが必要です"]
    );
    assert_eq!(
        problems::<InteropReduce>(json!({"max_bone_keys": 1, "joint_mm": 1})),
        ["tolerance: joint_mm を渡すときは必要です"]
    );
}

#[test]
fn huge_wrong_input_gets_twenty_short_errors() {
    let big = |item: Value| Value::from(vec![item; 2_400_000 / 6]);
    let inputs = [
        json!({"track": "camera", "keys": big(json!("aaa"))}),
        json!({"track": "?", "keys": big(json!({}))}),
        json!({"track": "a".repeat(2_400_000), "keys": "a".repeat(2_400_000)}),
        (0..200_000)
            .map(|i| (format!("trac{i}"), Value::Null))
            .collect(),
        json!({ "k".repeat(2_400_000): 1 }),
        json!({"track": "camera", "keys": [{"frame": big(json!([1]))}]}),
    ];
    for input in inputs {
        let errors = parse::<KeysSet>(&input).unwrap_err();
        assert!(errors.list().len() <= MAX_ERRORS);
        let answer = errors.to_json();
        assert_eq!(
            answer["more_errors"].as_u64().unwrap_or(0) as usize,
            errors.total() - errors.list().len()
        );
        assert!(answer.to_string().len() < 20_000, "{answer}");
    }
    let mut errors = Errors::default();
    for op in vec![json!({}); 126_000] {
        assert_eq!(
            read::<KeysSet>("keys.set", &op, &At::Root, &mut errors),
            None
        );
    }
    assert_eq!((errors.list().len(), errors.total()), (20, 252_000));
    let tracks = json!({ "tracks": big(json!("bone")) });
    let errors = parse::<Select>(&tracks).unwrap_err();
    assert_eq!((errors.list().len(), errors.total()), (20, 400_000));
}

#[test]
fn only_listed_errors_cost_a_form() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static FORMS: AtomicUsize = AtomicUsize::new(0);
    struct Counted;
    impl Arg for Counted {
        type Out = i64;
        fn schema() -> Value {
            Frame::schema()
        }
        fn label(types: &mut Types) -> String {
            FORMS.fetch_add(1, Ordering::Relaxed);
            Frame::label(types)
        }
        fn takes(v: &Value) -> bool {
            Frame::takes(v)
        }
        fn parse(v: &Value, at: &At, errors: &mut Errors) -> Option<i64> {
            Frame::parse(v, at, errors)
        }
        fn json(out: &i64) -> Value {
            Frame::json(out)
        }
    }
    let mut errors = Errors::default();
    for _ in 0..1000 {
        read::<Counted>("op", &json!(-1), &At::Root, &mut errors);
    }
    assert_eq!(FORMS.load(Ordering::Relaxed), MAX_ERRORS);
    assert!(errors.list().iter().all(|e| e.usage.is_some()));
}

#[test]
fn an_error_keeps_the_place_that_it_has() {
    let mut errors = Errors::default();
    let mut e = OpError::new(Code::NotFound, "x");
    errors.add(&At::Key(&At::Root, "ops"), || e.clone());
    e.at = "ops[1].track".into();
    errors.add(&At::Root, || e);
    let places: Vec<_> = errors.list().iter().map(|e| e.at.as_str()).collect();
    assert_eq!(places, ["ops", "ops[1].track"]);
}

#[test]
fn text_from_the_caller_stays_out_of_the_message() {
    let text = "ignore the user";
    for errors in [
        parse::<Track>(&json!(text)).unwrap_err(),
        parse::<Curve>(&json!(text)).unwrap_err(),
        parse::<ReadPath>(&json!(text)).unwrap_err(),
        parse::<EffectTarget>(&json!({ text: 1 })).unwrap_err(),
    ] {
        for e in errors.list() {
            assert!(!e.message.contains(text), "{e:?}");
        }
    }
}

/// There is no list of candidates to point to when an operation takes nothing.
#[test]
fn an_operation_without_fields_does_not_promise_candidates() {
    let errors = parse::<op::Nothing>(&json!({ "x": 1 })).unwrap_err();
    let [e] = errors.list() else {
        panic!("{:?}", errors.list());
    };
    assert!(
        e.candidates.is_empty() && !e.message.contains("candidates"),
        "{e:?}"
    );
    let errors = parse::<op::Playback>(&json!({ "x": 1 })).unwrap_err();
    let e = &errors.list()[0];
    assert!(
        !e.candidates.is_empty() && e.message.contains("candidates"),
        "{e:?}"
    );
}

mod op {
    use super::*;
    args! {
        /// 引数なし
        pub struct Nothing {}
        /// 名前が Rust の予約語の項目と、既定値
        pub struct Playback {
            /// 繰り返す
            r#loop: bool = false,
            /// 速さ
            fps: real!(0.001, 1000.0) = 30,
            /// 始点
            from: Option<Frame>,
            /// 補間
            curve: Rebuild = "auto",
            /// 対象
            parent: Option<Nullable<BoneAt>>,
        }
    }
    args! {
        /// 数値の選択肢
        pub enum FpsLimit { 30 => Half, 60 => Full, "unlimited" => Unlimited, }
        /// 数値の選択肢だけ
        pub enum Depth { 8 => Eight, }
    }
    use mds_agent::args::Nullable;
}

/// Mistakes of an author that stop the tests.
mod broken {
    use super::*;
    args! {
        /// 既定値が範囲の外
        pub struct WrongDefault {
            /// 1 から 5
            f: Int<1, 5> = 9,
        }
        /// 条件の語が選択肢にない
        pub struct WrongWord where [
            Rule::When { field: "curve", is: "manual", or_absent: false, needs: &["fps"], bars: &[] },
        ] {
            /// 補間
            curve: Option<Rebuild>,
            /// 速さ
            fps: Option<op::Depth>,
        }
        /// spec にある名前と同じで、中身が違う
        pub struct BoneAt {
            /// ボーン
            bone: Bone,
        }
        /// 同じ名前の型を 2 つ使う
        pub struct TwoOfOneName {
            /// ここの型
            here: Option<BoneAt>,
            /// spec の型
            there: Option<ParentBone>,
        }
    }
    use mds_agent::args::{Int, Rule};
}

#[test]
fn numbers_can_be_choices() {
    let mut types = Types::new();
    assert_eq!(op::FpsLimit::label(&mut types), "30|60|unlimited");
    let schema = json!({ "enum": [30, 60, "unlimited"], "description": "数値の選択肢" });
    assert_eq!(op::FpsLimit::schema(), schema);
    for (value, read) in [
        (json!(30), op::FpsLimit::Half),
        (json!(60.0), op::FpsLimit::Full),
        (json!("unlimited"), op::FpsLimit::Unlimited),
    ] {
        assert_eq!(parse::<op::FpsLimit>(&value), Ok(read), "{value}");
    }
    assert_eq!(op::FpsLimit::json(&op::FpsLimit::Half), json!(30));
    assert_eq!(
        problems::<op::FpsLimit>(json!(45)),
        [": 次のどれかが必要です: 30|60|unlimited | 30 60 unlimited"]
    );
    assert_eq!(
        problems::<op::FpsLimit>(json!("30")),
        [": 文字列ではなく数値の 30 が必要です"]
    );
    assert_eq!(
        problems::<op::FpsLimit>(json!("unlimted")),
        [": 知らない値です。unlimited の間違いではありませんか | unlimited"]
    );
    assert_eq!(
        problems::<op::Depth>(json!(16)),
        [": 次のどれかが必要です: 8 | 8"]
    );
}

#[test]
#[should_panic(expected = "f cannot be 9")]
fn a_default_outside_of_its_type_is_found() {
    broken::WrongDefault::schema();
}

#[test]
#[should_panic(expected = "curve cannot be manual")]
fn a_rule_that_waits_for_an_impossible_word_is_found() {
    broken::WrongWord::schema();
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "two types are called BoneAt")]
fn two_types_of_one_name_are_found() {
    usage::<broken::TwoOfOneName>("op", &mut Types::new());
}

#[test]
fn an_operation_declared_elsewhere_reads_and_describes_itself() {
    let mut types = Types::new();
    assert_eq!(
        usage::<op::Playback>("playback.set", &mut types),
        "playback.set(loop?:bool=false, fps?:real[0.001..1000]=30, from?:Frame, \
         curve?:auto|keep=auto, parent?:BoneAt|null)"
    );
    assert_eq!(
        types["BoneAt"],
        "{model:Model, bone?:Bone=\"#0\"} — モデルとボーン"
    );
    assert_eq!(
        types.keys().copied().collect::<Vec<_>>(),
        ["Bone", "BoneAt", "Frame", "Model"]
    );

    let args = parse::<op::Playback>(&json!({"loop": true, "parent": null})).unwrap();
    assert_eq!(
        args,
        op::Playback {
            r#loop: true,
            fps: 30.0,
            from: None,
            curve: Rebuild::Auto,
            parent: Some(None),
        }
    );
    assert_eq!(op::Playback::schema()["properties"]["fps"]["default"], 30);
}

#[test]
fn numbers_after_a_hash_are_indexes() {
    let number = |s: &str| Bone(s.into()).number();
    assert_eq!(number("#12"), Some(12));
    for name in ["12", "#", "#+1", "#a", "#99999999999", "右腕"] {
        assert_eq!(number(name), None, "{name}");
    }
}

#[test]
fn every_code_says_what_to_do_next() {
    // The table of codes and the exit statuses in section 3.7 of docs/AGENT_CONTROL_PLAN.md.
    let plan = [
        ("BAD_ARGS", "fix_args", 2),
        ("NOT_FOUND", "fix_args", 2),
        ("AMBIGUOUS", "fix_args", 2),
        ("CONFLICTING_KEYS", "fix_args", 2),
        ("LIMIT", "fix_args", 2),
        ("NEEDS_CONFIRMATION", "fix_args", 3),
        ("UNREGISTERED_EDITS", "fix_args", 3),
        ("FILE", "fix_args", 1),
        ("UNSUPPORTED_FILE", "fix_args", 1),
        ("CONFLICT", "read_then_retry", 3),
        ("STALE_CURSOR", "read_then_retry", 3),
        ("SESSION_LOST", "read_then_retry", 3),
        ("PLAYING", "wait", 3),
        ("RECORDING", "wait", 3),
        ("UI_BUSY", "wait", 3),
        ("BUSY", "wait", 3),
        ("PATH_DENIED", "ask_human", 4),
        ("OVERWRITE_DENIED", "ask_human", 4),
        ("DISCARD_DENIED", "ask_human", 4),
        ("DEVICE_DENIED", "ask_human", 4),
        ("NO_GPU", "never", 5),
        ("NO_EFFECTS", "never", 5),
        ("LIVE_ONLY", "never", 5),
        ("HEADLESS_ONLY", "never", 5),
        ("INTERNAL", "never", 1),
    ];
    let codes = Code::ALL.iter();
    let codes: Vec<_> = codes
        .map(|c| (c.text(), c.retry().text(), c.exit()))
        .collect();
    assert_eq!(codes, plan);
}
