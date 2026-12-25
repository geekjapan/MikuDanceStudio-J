//! The argument types that operations share, as listed in `docs/AGENT_CONTROL_OPERATIONS.md`.
//!
//! What depends on the scene or on a file is left to the operation: whether a name exists,
//! whether a path is inside the allowed folders, Shift-JIS lengths.

use crate::args;
use crate::args::*;
use crate::error::{At, Code, Errors, OpError};
use crate::real;
use serde_json::{json, Map, Value};
use std::path::Path;

pub type Unit = real!(0.0, 1.0);
type FromZero = real!(0.0, REAL_MAX);
type AboveZero = real!(POSITIVE, REAL_MAX);
type ShadowRange = real!(0.0, 9999.0);
type Fov = Int<1, 125>;
type Count = Int<0, INT_MAX>;
type InteropFrame = Int<0, 3_999_999>;

/// Declares types that are a string with a rule of its own.
macro_rules! text {
    ($($(#[doc = $about:literal])+ $name:ident: $rule:expr;)+) => {$(
        $(#[doc = $about])+
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct $name(pub String);
        impl Arg for $name {
            type Out = Self;
            fn schema() -> Value {
                let mut schema = Text::schema(&$rule);
                schema["description"] = concat!($($about),+).trim().into();
                schema
            }
            fn label(types: &mut Types) -> String {
                named::<Self>(stringify!($name), concat!($($about),+), types)
            }
            fn define(_: &mut Types) -> String {
                "str".into()
            }
            fn takes(v: &Value) -> bool {
                v.is_string()
            }
            fn parse(v: &Value, at: &At, errors: &mut Errors) -> Option<Self> {
                Text::parse(&$rule, v, at, errors).map(Self)
            }
            fn json(out: &Self) -> Value {
                json!(out.0)
            }
        }
    )+};
}

enum Text {
    /// Not empty.
    Name,
    /// An absolute path of this system, with one of the extensions if there are any. Elsewhere
    /// `C:\a` would be the name of a file in the current folder.
    Path(&'static [&'static str]),
}
/// What [`Path::is_absolute`] accepts.
const ABSOLUTE: &str = if cfg!(windows) {
    r"^(?:[A-Za-z]:[\\/]|[\\/]{2}[^\\/]+[\\/][^\\/])"
} else {
    "^/"
};
impl Text {
    fn schema(&self) -> Value {
        let Text::Path(extensions) = self else {
            return json!({ "type": "string", "minLength": 1 });
        };
        let mut pattern = String::from(ABSOLUTE);
        if !extensions.is_empty() {
            let any_case = |e: &&str| {
                let letters = e
                    .chars()
                    .map(|c| format!("[{c}{}]", c.to_ascii_uppercase()));
                letters.collect::<String>()
            };
            let endings: Vec<_> = extensions.iter().map(any_case).collect();
            // `$` would also match before a final line break.
            pattern += &format!(r"[\s\S]*\.(?:{})(?![\s\S])", endings.join("|"));
        }
        json!({ "type": "string", "pattern": pattern })
    }
    fn parse(&self, v: &Value, at: &At, errors: &mut Errors) -> Option<String> {
        let problem = match (v.as_str(), self) {
            (None, _) => "文字列が必要です".into(),
            (Some(""), Text::Name) => "空の文字列は使えません".into(),
            (Some(path), Text::Path(_)) if !Path::new(path).is_absolute() => {
                "この OS の絶対パスが必要です".into()
            }
            (Some(path), Text::Path(extensions)) if !ends_with_any(path, extensions) => {
                format!("拡張子は .{} のどれかです", extensions.join("、."))
            }
            (Some(text), _) => return Some(text.into()),
        };
        errors.add(at, || OpError::new(Code::BadArgs, problem).got(v));
        None
    }
}

fn ends_with_any(path: &str, extensions: &[&str]) -> bool {
    let extension = path.rsplit_once('.').map(|(_, e)| e);
    extensions.is_empty()
        || extension.is_some_and(|e| extensions.iter().any(|x| e.eq_ignore_ascii_case(x)))
}

text! {
    /// モデル。"m1"、読込時の別名、一意な名前のどれか
    Model: Text::Name;
    /// アクセサリ。"a1"、読込時の別名、一意な名前のどれか
    Acc: Text::Name;
    /// ボーンの名前か "#番号"
    Bone: Text::Name;
    /// モーフの名前か "#番号"
    Morph: Text::Name;
    /// 剛体の名前か "#番号"。番号は呼出し前の一覧のもの
    Body: Text::Name;
    /// ジョイントの名前か "#番号"。番号は呼出し前の一覧のもの
    Joint: Text::Name;
    /// 読取りを許可したフォルダー内の絶対パス
    ReadPath: Text::Path(&[]);
    /// 書込みを許可したフォルダー内の絶対パス
    WritePath: Text::Path(&[]);
    /// アクセサリの絶対パス。拡張子は .x か .vac
    AccessoryPath: Text::Path(&["x", "vac"]);
    /// エフェクトの絶対パス。拡張子は .fx、.fxm、.fxsub
    EffectPath: Text::Path(&["fx", "fxm", "fxsub"]);
    /// 読み込む割当ファイルの絶対パス。拡張子は .emm か .emd
    MappingPath: Text::Path(&["emm", "emd"]);
    /// 書き出す割当ファイルの絶対パス。拡張子は .emm か .emd
    MappingOutPath: Text::Path(&["emm", "emd"]);
    /// OpenNI の記録の絶対パス。拡張子は .oni
    OniPath: Text::Path(&["oni"]);
}

/// The number of `"#12"`. A text such as `#a` is a name.
fn number(name: &str) -> Option<u32> {
    let digits = name.strip_prefix('#')?;
    let all = digits.bytes().all(|b| b.is_ascii_digit());
    digits.parse().ok().filter(|_| all)
}
macro_rules! numbered {
    ($($name:ident)+) => {$(
        impl $name {
            /// The number, if it is given by number.
            pub fn number(&self) -> Option<u32> {
                number(&self.0)
            }
        }
    )+};
}
numbered! { Bone Morph Body Joint }

/// At this size or below, a direction has no usable length as an `f32`.
fn is_zero(v: &Value) -> bool {
    v.as_f64().is_some_and(|n| n.abs() <= 1e-15)
}

const NOT_ZERO: Check = Check {
    schema: r#"{"not":{"items":{"minimum":-1e-15,"maximum":1e-15}}}"#,
    holds: |v| !v.as_array().is_some_and(|a| a.iter().all(is_zero)),
    message: "すべて 0 の向きは使えません",
};
const NOT_ALL_NULL: Check = Check {
    schema: r#"{"not":{"items":{"type":"null"}}}"#,
    holds: |v| !v.as_array().is_some_and(|a| a.iter().all(Value::is_null)),
    message: "変える値が 1 つもありません",
};
/// The numbers next to ±90 as an `f32`: anything closer is stored as 90.
const LIMIT_Y: Check = Check {
    schema: r#"{"prefixItems":[true,{"minimum":-89.99999,"maximum":89.99999}]}"#,
    holds: |v| v[1].as_f64().is_none_or(|y| y.abs() <= 89.99999),
    message: "Y は -90 より大きく 90 より小さい値にします",
};
const NOT_STILL: Check = Check {
    schema: r#"{"not":{"const":0}}"#,
    holds: |v| v.as_f64() != Some(0.0),
    message: "0 は使えません",
};
const FROM_TO: Rule = Rule::Check(Check {
    schema: "true",
    holds: |v| match (v["from"].as_f64(), v["to"].as_f64()) {
        (Some(from), Some(to)) => from <= to,
        _ => true,
    },
    message: "from は to 以下にします",
});
const VIEW_IS_FLAT: Rule = Rule::Check(Check {
    schema: r#"{"if":{"properties":{"space":{"const":"view"}},"required":["space"]},
        "then":{"properties":{"delta":{"prefixItems":[true,true,{"const":0}]}}}}"#,
    holds: |v| v["space"] != "view" || v["delta"][2].as_f64().is_none_or(|z| z == 0.0),
    message: "space が view のとき、delta の z は 0 にします",
});

args! {
    /// X, Y, Z
    pub type Vec3 = [Real; 3];
    /// X, Y, Z。null の軸は変えない。新しく作るものでは初期値
    pub type Vec3Part = [Nullable<Real>; 3];
    /// 内部の x, y, z, w。VMD と同じ
    pub type Quat = [Real; 4];
    /// R, G, B
    pub type Color = [Unit; 3];
    /// R, G, B。null の成分は変えない
    pub type ColorPart = [Nullable<Unit>; 3];
    /// 30 fps のフレーム番号。0 始まり
    pub type Frame = Int<0, 9_999_999>;
    /// 両端を含むフレームの範囲。from は to 以下
    pub struct FrameRange where [FROM_TO] {
        /// 始め
        from: InteropFrame,
        /// 終わり
        to: InteropFrame,
    }
    /// 幅と高さ、px
    pub type Size = [Int<1, 8192>; 2];

    /// モデルとボーン
    pub struct BoneAt {
        /// モデル
        model: Model,
        /// ボーン
        bone: Bone = "#0",
    }
    /// 地面かボーン
    pub enum ParentBone {
        "ground" => Ground,
        _ => Bone(BoneAt),
    }
    /// 外部親。null は「なし」、"ground" は「地面」
    pub type OutsideParent = Nullable<ParentBone>;
    /// 外部親を受けるボーン。"root" はモデル全体。名前が root のボーンは "#番号" で指す
    pub enum ChildBone {
        "root" => Root,
        _ => Bone(Bone),
    }
    /// 1 ボーンの外部親
    pub struct ParentLink {
        /// 外部親を受けるボーン
        bone: ChildBone,
        /// 付ける先
        parent: OutsideParent,
    }
    /// IK の入切
    pub struct IkSwitch {
        /// IK ボーン
        bone: Bone,
        /// 有効か
        enabled: bool,
        /// 同じ IK ボーンに鎖が 2 本以上あるときの番号
        chain: Option<Count>,
    }
}

args! {
    /// 補間曲線の制御点 x1, y1, x2, y2。y は上向き
    pub type CurvePoints = [Int<0, 127>; 4];
    /// 直前のキーからこのキーまでの補間曲線。auto は画面の「自動補間」と同じ計算で、回転では linear と同じ
    pub enum Curve {
        "linear" => Linear,
        "auto" => Auto,
        _ => Points(CurvePoints),
    }
    /// 制御点 x1, y1, x2, y2。null は各キーの元の値を残す。全部を null にはできない
    pub type CurvePointsPart = [Nullable<Int<0, 127>>; 4] where NOT_ALL_NULL;
    /// 既存キーの補間曲線の変更
    pub enum CurveEdit {
        "linear" => Linear,
        "auto" => Auto,
        _ => Points(CurvePointsPart),
    }
    /// 軸ごとの補間曲線。省いた軸は、既存キーなら変えず、新規キーなら linear
    pub struct BoneCurves {
        /// X
        x: Option<Curve>,
        /// Y
        y: Option<Curve>,
        /// Z
        z: Option<Curve>,
        /// 回転
        rotation: Option<Curve>,
    }
    /// 全軸に同じ曲線か、軸ごとの曲線
    pub enum BoneCurve {
        _ => All(Curve),
        _ => Each(BoneCurves),
    }
    /// 軸ごとの補間曲線。省いた軸は、既存キーなら変えず、新規キーなら linear
    pub struct CameraCurves {
        /// X
        x: Option<Curve>,
        /// Y
        y: Option<Curve>,
        /// Z
        z: Option<Curve>,
        /// 回転
        rotation: Option<Curve>,
        /// 距離
        distance: Option<Curve>,
        /// 視野角
        fov: Option<Curve>,
    }
    /// 全軸に同じ曲線か、軸ごとの曲線
    pub enum CameraCurve {
        _ => All(Curve),
        _ => Each(CameraCurves),
    }
    /// 消えたキーの隣の曲線を作り直すか(auto)、触れないか(keep)
    pub enum Rebuild {
        "auto" => Auto,
        "keep" => Keep,
    }
}

args! {
    /// ボーンのキー
    pub struct BoneKey where [Rule::Exclusive("rotation_deg", "rotation_quat")] {
        /// フレーム
        frame: Frame,
        /// 初期位置からの移動、MMD 単位
        position: Option<Vec3>,
        /// 画面と同じ X, Y, Z の度。rotation_quat と同時に渡せない
        rotation_deg: Option<Vec3>,
        /// 回転
        rotation_quat: Option<Quat>,
        /// true は物理 ON。剛体付きボーンだけ
        physics: Option<bool>,
        /// 補間曲線
        curve: Option<BoneCurve>,
    }
    /// モーフのキー
    pub struct MorphKey {
        /// フレーム
        frame: Frame,
        /// 値。1 が 100%
        value: Option<Real>,
    }
    /// 表示、IK、外部親のキー。ik と outside_parent は書いた項目だけを変える
    pub struct DisplayKey {
        /// フレーム
        frame: Frame,
        /// 表示
        visible: Option<bool>,
        /// IK
        ik: Option<Vec<IkSwitch>>,
        /// 外部親
        outside_parent: Option<Vec<ParentLink>>,
    }
    /// カメラのキー。distance は正で手前から見る
    pub struct CameraKey {
        /// フレーム
        frame: Frame,
        /// 注視点。親があるときは [右, 上, 距離]
        position: Option<Vec3>,
        /// 画面と同じ符号の度。360 度を超えてよい
        rotation_deg: Option<Vec3>,
        /// 距離。正で手前から見る
        distance: Option<Real>,
        /// 視野角、度
        fov_deg: Option<Fov>,
        /// 平行投影
        orthographic: Option<bool>,
        /// 追従するボーン。null で解除
        parent: Option<Nullable<BoneAt>>,
        /// 補間曲線
        curve: Option<CameraCurve>,
    }
    /// 照明のキー
    pub struct LightKey {
        /// フレーム
        frame: Frame,
        /// 色
        color: Option<Color>,
        /// 向き。正規化しない
        direction: Option<Vec3>,
    }
    /// セルフ影の種類
    pub enum ShadowMode {
        "off" => Off,
        "mode1" => Mode1,
        "mode2" => Mode2,
    }
    /// セルフ影のキー
    pub struct ShadowKey {
        /// フレーム
        frame: Frame,
        /// 種類
        mode: Option<ShadowMode>,
        /// 影範囲
        range: Option<ShadowRange>,
    }
    /// 重力の向き。すべて 0 にはできない
    pub type GravityDirection = Vec3 where NOT_ZERO;
    /// 重力のキー
    pub struct GravityKey {
        /// フレーム
        frame: Frame,
        /// 加速度。標準は 9.8
        acceleration: Option<Real>,
        /// 向き。標準は [0,-1,0]
        direction: Option<GravityDirection>,
        /// ノイズの大きさ。標準は 10
        noise: Option<Int<INT_MIN, INT_MAX>>,
        /// ノイズを足すか
        noise_enabled: Option<bool>,
    }
    /// アクセサリのキー
    pub struct AccessoryKey {
        /// フレーム
        frame: Frame,
        /// 表示
        visible: Option<bool>,
        /// 不透明度。0.01 刻みに丸める
        opacity: Option<Unit>,
        /// 地面影
        shadow: Option<bool>,
        /// 付ける先のボーン。null で解除
        parent: Option<Nullable<BoneAt>>,
        /// 位置
        position: Option<Vec3>,
        /// 度
        rotation_deg: Option<Vec3>,
        /// 大きさ
        scale: Option<Real>,
    }
}

/// One line of the timeline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Track {
    Camera,
    Light,
    Shadow,
    Gravity,
    Display,
    Bone(Bone),
    Morph(Morph),
    Accessory(Acc),
}

const LINES: &[&str] = &["camera", "light", "shadow", "gravity", "display"];
const FAMILIES: &[&str] = &["bone", "morph", "accessory"];
const TRACK_ABOUT: &str =
    "camera、light、shadow、gravity、display、bone:<名前か #番号>、morph:<名前か #番号>、\
     accessory:<アクセサリ> のどれか。@ で始まる名前と * を含む名前は、ボーンとモーフなら #番号、\
     アクセサリなら a1 のような ID で指す";

impl Track {
    /// The text before `:`, which decides the kind of its keys.
    fn head(&self) -> &'static str {
        match self {
            Track::Camera => "camera",
            Track::Light => "light",
            Track::Shadow => "shadow",
            Track::Gravity => "gravity",
            Track::Display => "display",
            Track::Bone(_) => "bone",
            Track::Morph(_) => "morph",
            Track::Accessory(_) => "accessory",
        }
    }
    /// Whether the track belongs to a model instead of to the scene.
    pub fn of_model(&self) -> bool {
        of_model(self.head())
    }
}

fn of_model(head: &str) -> bool {
    matches!(head, "display" | "bone" | "morph")
}

/// The kind of track that a text stands for, even if the track itself is wrong.
fn meant(text: &str) -> Option<&'static str> {
    let head = text.split_once(':').map_or(text, |(head, _)| head);
    near(head, LINES.iter().chain(FAMILIES).copied())
}

/// `@` and `*` never stand for a name in a track, so that one text means the same everywhere.
fn is_pattern(name: &str) -> bool {
    name.starts_with('@') || name.contains('*')
}

impl Arg for Track {
    type Out = Self;
    fn schema() -> Value {
        json!({ "description": TRACK_ABOUT, "anyOf": [
            { "type": "string", "enum": LINES },
            { "type": "string", "pattern": format!(
                r"^(?:{}):(?!@)(?![\s\S]*\*)[\s\S]", FAMILIES.join("|")) },
        ] })
    }
    fn label(types: &mut Types) -> String {
        named::<Self>("Track", TRACK_ABOUT, types)
    }
    fn define(_: &mut Types) -> String {
        "camera|light|shadow|gravity|display|bone:<Bone>|morph:<Morph>|accessory:<Acc>".into()
    }
    fn takes(v: &Value) -> bool {
        v.is_string()
    }
    fn parse(v: &Value, at: &At, errors: &mut Errors) -> Option<Self> {
        let text = v.as_str().unwrap_or_default();
        let (head, name) = text.split_once(':').unwrap_or((text, ""));
        let whole = head.len() == text.len();
        match head {
            "camera" if whole => return Some(Self::Camera),
            "light" if whole => return Some(Self::Light),
            "shadow" if whole => return Some(Self::Shadow),
            "gravity" if whole => return Some(Self::Gravity),
            "display" if whole => return Some(Self::Display),
            _ if name.is_empty() || is_pattern(name) => {}
            "bone" => return Some(Self::Bone(Bone(name.into()))),
            "morph" => return Some(Self::Morph(Morph(name.into()))),
            "accessory" => return Some(Self::Accessory(Acc(name.into()))),
            _ => {}
        }
        errors.add(at, || {
            let e = |message| OpError::new(Code::BadArgs, message).got(v);
            if FAMILIES.contains(&head) && is_pattern(name) {
                return e(match head {
                    "accessory" => "ここでは系列を 1 つだけ指します。@ で始まる名前と * を含む名前のアクセサリは a1 のような ID で指します",
                    _ => "ここでは系列を 1 つだけ指します。@ で始まる名前と * を含む名前は #番号 で指します",
                });
            }
            let forms = |head: &str| match FAMILIES.contains(&head) {
                true => format!("{head}:<名前>"),
                false => head.into(),
            };
            let e = e("系列の書き方が違います");
            match meant(text) {
                Some(head) => e.candidates([forms(head)]),
                None => e.candidates(LINES.iter().chain(FAMILIES).map(|head| forms(head))),
            }
        });
        None
    }
    fn json(out: &Self) -> Value {
        match out {
            Track::Bone(Bone(name)) | Track::Morph(Morph(name)) | Track::Accessory(Acc(name)) => {
                format!("{}:{name}", out.head()).into()
            }
            _ => out.head().into(),
        }
    }
}

args! {
    /// ボーンの集合。@physics は剛体付き、@root は親なし、@unregistered は未登録の値がある、
    /// @operable は画面の全選択と同じ
    pub enum BoneSet {
        "@physics" => Physics,
        "@root" => Root,
        "@unregistered" => Unregistered,
        "@operable" => Operable,
    }
    /// モーフの集合。@eyebrow @eye @lip @other はモデルの分類、@vertex @bone @uv は PMX の種類
    pub enum MorphSet {
        "@eyebrow" => Eyebrow,
        "@eye" => Eye,
        "@lip" => Lip,
        "@other" => Other,
        "@vertex" => Vertex,
        "@bone" => Bone,
        "@uv" => Uv,
    }
}

/// Several lines of the timeline: a set, or the names that match a text with `*`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TrackGlob {
    BoneSet(BoneSet),
    MorphSet(MorphSet),
    Bone(String),
    Morph(String),
    Accessory(String),
}

const GLOB_ABOUT: &str =
    "* を含む名前(例 bone:右*)か集合に合う系列。ボーンの集合は @physics @root \
     @unregistered @operable、モーフの集合は @eyebrow @eye @lip @other @vertex @bone @uv";

impl Arg for TrackGlob {
    type Out = Self;
    fn schema() -> Value {
        let sets = [("bone", BoneSet::schema()), ("morph", MorphSet::schema())];
        let sets: Vec<_> = sets
            .iter()
            .flat_map(|(head, set)| {
                let words = set["enum"].as_array().into_iter().flatten();
                words.filter_map(move |w| Some(format!("{head}:{}", w.as_str()?)))
            })
            .collect();
        json!({ "description": GLOB_ABOUT, "anyOf": [
            { "type": "string", "enum": sets },
            { "type": "string", "pattern": format!(
                r"^(?:{}):(?!@)[\s\S]*\*", FAMILIES.join("|")) },
        ] })
    }
    fn label(types: &mut Types) -> String {
        named::<Self>("TrackGlob", GLOB_ABOUT, types)
    }
    fn define(_: &mut Types) -> String {
        "bone:<型>|morph:<型>|accessory:<型>".into()
    }
    fn takes(v: &Value) -> bool {
        v.is_string()
    }
    fn parse(v: &Value, at: &At, errors: &mut Errors) -> Option<Self> {
        let (head, name) = v
            .as_str()
            .and_then(|s| s.split_once(':'))
            .unwrap_or_default();
        match head {
            "bone" if name.starts_with('@') => {
                return BoneSet::parse(&name.into(), at, errors).map(Self::BoneSet)
            }
            "morph" if name.starts_with('@') => {
                return MorphSet::parse(&name.into(), at, errors).map(Self::MorphSet)
            }
            _ if name.starts_with('@') || !name.contains('*') => {}
            "bone" => return Some(Self::Bone(name.into())),
            "morph" => return Some(Self::Morph(name.into())),
            "accessory" => return Some(Self::Accessory(name.into())),
            _ => {}
        }
        let message = "* を含む名前か集合が必要です。例 bone:右*、bone:@physics";
        errors.add(at, || OpError::new(Code::BadArgs, message).got(v));
        None
    }
    fn json(out: &Self) -> Value {
        let set = |v: Value| v.as_str().unwrap_or_default().to_owned();
        match out {
            Self::BoneSet(s) => format!("bone:{}", set(BoneSet::json(s))),
            Self::MorphSet(s) => format!("morph:{}", set(MorphSet::json(s))),
            Self::Bone(name) => format!("bone:{name}"),
            Self::Morph(name) => format!("morph:{name}"),
            Self::Accessory(name) => format!("accessory:{name}"),
        }
        .into()
    }
}

args! {
    /// 系列 1 つか、型に合う系列
    pub enum Tracks {
        _ => One(Track),
        _ => Matching(TrackGlob),
    }
    /// キーの範囲。from と to は両端を含み、to を省くと末尾まで。from は to 以下
    pub struct SelectPart where [
        Rule::Exclusive("frames", "from"),
        Rule::Exclusive("frames", "to"),
        FROM_TO,
    ] {
        /// 系列
        tracks: Vec<Tracks>,
        /// 始め
        from: Frame = 0,
        /// 終わり
        to: Option<Frame>,
        /// 個別のフレーム。from、to と同時に渡せない
        frames: Option<Vec<Frame>>,
        /// 物理 ON(true)か OFF(false)のボーンキーだけ
        physics: Option<bool>,
    }
    /// キーの選択。配列は和集合。selected は人がタイムラインで印を付けたキー
    pub enum Select {
        "selected" => Selected,
        _ => Part(SelectPart),
        _ => Parts(Vec<SelectPart>),
    }
    /// モデルの系列の全体
    pub enum RangeFamily {
        "bone:*" => Bone,
        "morph:*" => Morph,
        "display" => Display,
    }
    /// 補間のある系列とモーフの全体
    pub enum LineFamily {
        "bone:*" => Bone,
        "morph:*" => Morph,
        "camera" => Camera,
        "light" => Light,
    }
    /// 新しい値 = scale×画面の値 + add
    pub struct ScaleReal {
        /// 倍率
        scale: Real = 1,
        /// 足す値
        add: Real = 0,
    }
    /// 新しい値 = scale×画面の値 + add
    pub struct ScaleVec {
        /// 倍率
        scale: Vec3 = [1, 1, 1],
        /// 足す値
        add: Vec3 = [0, 0, 0],
    }
    /// 進めるフレーム数。0 は使えない
    pub type StepCount = Int<-1000, 1000> where NOT_STILL;
    /// フレームを相対で動かす
    pub struct SeekStep {
        /// 負は前へ
        step: StepCount,
    }
    /// どちらのキーへ動かすか
    pub enum SeekTo {
        "next" => Next,
        "previous" => Previous,
    }
    /// 画面で選んだ行か、系列の一覧
    pub enum SeekTracks {
        "selected_rows" => SelectedRows,
        _ => Tracks(Vec<Tracks>),
    }
    /// 隣のキーへ動かす
    pub struct SeekKey {
        /// 向き
        key: SeekTo,
        /// 探す系列
        tracks: SeekTracks,
    }
}

macro_rules! keys {
    ($first:literal => $First:ident($First_key:ident), $($head:literal => $kind:ident($key:ident),)+) => {
        keys! { @ $first => $First($First_key), $($head => $kind($key),)+ }
    };
    (@ $($head:literal => $kind:ident($key:ident),)+) => {
        /// The keys of one track, all of its kind.
        #[derive(Clone, Debug, PartialEq)]
        pub enum Keys { $($kind(Vec<$key>),)+ }
        impl Keys {
            const HEADS: &'static [&'static str] = &[$($head),+];
            fn parse(head: &str, v: &Value, at: &At, errors: &mut Errors) -> Option<Self> {
                match head {
                    $($head => Vec::<$key>::parse(v, at, errors).map(Self::$kind),)+
                    _ => None,
                }
            }
            fn json(&self) -> Value {
                match self { $(Self::$kind(keys) => Vec::<$key>::json(keys),)+ }
            }
            fn label(types: &mut Types) -> String {
                let kinds = [$($key::label(types)),+].join("|");
                types.insert("KeyValue", format!("{kinds} — track の種類で決まる"));
                "[KeyValue]".into()
            }
            /// The kind of the keys for each kind of track.
            fn schema_cases() -> Vec<Value> {
                vec![$(json!({
                    "if": { "properties": { "track": { "pattern": format!("^{}", $head) } } },
                    "then": { "properties": { "keys": Vec::<$key>::schema() } },
                })),+]
            }
        }
    };
}
keys! {
    "bone" => Bone(BoneKey),
    "morph" => Morph(MorphKey),
    "display" => Display(DisplayKey),
    "camera" => Camera(CameraKey),
    "light" => Light(LightKey),
    "shadow" => Shadow(ShadowKey),
    "gravity" => Gravity(GravityKey),
    "accessory" => Accessory(AccessoryKey),
}

/// The arguments of `keys.set`. Written by hand because the track decides what its keys are.
#[derive(Clone, Debug, PartialEq)]
pub struct KeysSet {
    pub model: Option<Model>,
    pub track: Track,
    pub keys: Keys,
}
const KEYS_SET_ABOUT: &str = "値を指定してキーを登録、更新する";
impl KeysSet {
    fn fields() -> [Field; 3] {
        let model = "モデルの系列のモデル。場面の系列では渡せない";
        [
            Field::of::<Option<Model>>("model", model, None),
            Field::of::<Track>("track", "系列", None),
            Field {
                name: "keys",
                doc: "キー。項目は track の種類で決まる",
                schema: || json!({ "type": "array" }),
                label: Keys::label,
                reads: Value::is_array,
                default: None,
                required: true,
            },
        ]
    }
}
impl Arg for KeysSet {
    type Out = Self;
    fn schema() -> Value {
        let mut schema = object_schema(KEYS_SET_ABOUT, &Self::fields(), &[]);
        let mut cases = Keys::schema_cases();
        cases.push(json!({
            "if": { "properties": { "track": { "pattern": "^(?:camera|light|shadow|gravity|accessory)" } } },
            "then": { "not": { "required": ["model"] } },
        }));
        schema["allOf"] = cases.into();
        schema
    }
    fn label(types: &mut Types) -> String {
        named::<Self>("KeysSet", KEYS_SET_ABOUT, types)
    }
    fn define(types: &mut Types) -> String {
        object_form(&Self::fields(), types)
    }
    fn takes(v: &Value) -> bool {
        v.is_object()
    }
    fn parse(v: &Value, at: &At, errors: &mut Errors) -> Option<Self> {
        let map = object::<Self>(v, at, &["model", "track", "keys"], errors)?;
        let model = member::<Option<Model>>(map, "model", None, at, errors);
        let track = member::<Track>(map, "track", None, at, errors);
        // A wrong track has its error already. What it was meant to be decides about the rest,
        // so that the other problems need no second request.
        let head = map.get("track").and_then(Value::as_str).and_then(meant);
        if map.contains_key("model") && head.is_some_and(|head| !of_model(head)) {
            errors.add(&At::Key(at, "model"), || {
                OpError::new(Code::BadArgs, "場面の系列には渡せません")
            });
        }
        let keys_at = At::Key(at, "keys");
        let mut frames = std::collections::HashSet::new();
        let list = map.get("keys").and_then(Value::as_array);
        for (i, key) in list.into_iter().flatten().enumerate() {
            let frame = &key["frame"];
            // As the key itself reads it: 10.0 is 10.
            let read = Frame::parse(frame, &keys_at, &mut errors.branch());
            if read.is_some_and(|frame| !frames.insert(frame)) {
                errors.add(&At::Key(&At::Index(&keys_at, i), "frame"), || {
                    let message = "同じフレームのキーが、この前にもあります";
                    OpError::new(Code::BadArgs, message).got(frame)
                });
            }
        }
        let keys = match (map.get("keys"), head) {
            (None, _) => missing(&keys_at, errors),
            (Some(keys), Some(head)) => Keys::parse(head, keys, &keys_at, errors),
            // Then the kind shows in how well the keys fit.
            (Some(keys), None) => {
                let mut best = None;
                for head in Keys::HEADS {
                    let mut tried = errors.branch();
                    Keys::parse(head, keys, &keys_at, &mut tried);
                    closer(&mut best, tried);
                }
                best.into_iter().for_each(|best| errors.absorb(best));
                None
            }
        };
        Some(Self {
            model: model?,
            track: track?,
            keys: keys?,
        })
    }
    fn json(out: &Self) -> Value {
        let mut map = Map::new();
        Option::<Model>::put(&out.model, "model", &mut map);
        Track::put(&out.track, "track", &mut map);
        map.insert("keys".into(), out.keys.json());
        map.into()
    }
}

args! {
    /// 1 ボーンの姿勢。bone のほかに 1 つ以上の項目が要る
    pub struct BonePose where [
        Rule::Exclusive("rotation_deg", "rotation_quat"),
        Rule::AnyOf(&["position", "rotation_deg", "rotation_quat"]),
    ] {
        /// ボーン
        bone: Bone,
        /// 初期位置からの移動、MMD 単位
        position: Option<Vec3Part>,
        /// 数値入力の画面と同じ度。rotation_quat と同時に渡せない
        rotation_deg: Option<Vec3Part>,
        /// 回転
        rotation_quat: Option<Quat>,
    }
    /// 軸
    pub enum Axis {
        "x" => X,
        "y" => Y,
        "z" => Z,
    }
    /// 回転の軸の基準。local はボーンの軸、view は画面の軸
    pub enum RotationSpace {
        "local" => Local,
        "view" => View,
    }
    /// 1 つの軸で回す
    pub struct Rotation where [
        Rule::When { field: "space", is: "view", or_absent: false, needs: &["view_deg"], bars: &[] },
        Rule::When { field: "space", is: "local", or_absent: true, needs: &[], bars: &["view_deg"] },
    ] {
        /// 軸。view の x は画面の横、y は縦、z は奥行き
        axis: Axis,
        /// 度。正は rotation_deg の同じ軸が増える向き
        angle_deg: Real,
        /// 軸の基準
        space: RotationSpace = "local",
        /// カメラパネルの角度。space が view のときだけ必須
        view_deg: Option<Vec3>,
    }
    /// 移動の軸の基準。local は中心のボーンの軸、view は画面の軸
    pub enum TranslationSpace {
        "local" => Local,
        "global" => Global,
        "view" => View,
    }
    /// まとめて動かす
    pub struct Translation where [
        Rule::When { field: "space", is: "view", or_absent: false, needs: &["view_deg"], bars: &[] },
        Rule::When { field: "space", is: "local", or_absent: false, needs: &[], bars: &["view_deg"] },
        Rule::When { field: "space", is: "global", or_absent: true, needs: &[], bars: &["view_deg"] },
        VIEW_IS_FLAT,
    ] {
        /// 移動、MMD 単位。view の x は画面の右、y は上で、z は 0 だけ
        delta: Vec3,
        /// 軸の基準
        space: TranslationSpace = "global",
        /// カメラパネルの角度。space が view のときだけ必須
        view_deg: Option<Vec3>,
    }
    /// 1 モーフの値
    pub struct MorphWeight {
        /// モーフ
        morph: Morph,
        /// 値。1 が 100%
        value: Real,
    }
    /// 重力。省いた項目は変えない
    pub struct Gravity {
        /// 加速度。標準は 9.8
        acceleration: Option<Real>,
        /// 向き。標準は [0,-1,0]
        direction: Option<Vec3Part>,
        /// ノイズの大きさ。標準は 10
        noise: Option<Int<INT_MIN, INT_MAX>>,
        /// ノイズを足すか
        noise_enabled: Option<bool>,
    }
}

args! {
    /// 見つからないモデルの扱い
    pub enum ModelFixAction {
        "fit" => Fit,
        "skip" => Skip,
    }
    /// 開けないモデル 1 体の扱い。file か action のどちらかが要る
    pub struct ModelFix where [
        Rule::AnyOf(&["file", "action"]),
        Rule::When { field: "action", is: "skip", or_absent: false, needs: &[], bars: &["file"] },
    ] {
        /// PMM に書かれた番号
        slot: Int<0, 254>,
        /// 代わりのモデル
        file: Option<ReadPath>,
        /// fit は名前で合わせて残りを捨てる。skip はモデルと動きを外す
        action: Option<ModelFixAction>,
    }
    /// ボーンの英名
    pub struct BoneName {
        /// ボーン
        bone: Bone,
        /// 英名
        name: String,
    }
    /// モーフの英名
    pub struct MorphName {
        /// モーフ
        morph: Morph,
        /// 英名
        name: String,
    }
    /// 枠の英名
    pub struct GroupName {
        /// 枠の日本語名か "#番号"
        group: String,
        /// 英名
        name: String,
    }
    /// モデルの英名。省いた項目は変えない
    pub struct EnglishNames {
        /// モデル名
        name: Option<String>,
        /// コメント。改行は \n
        comment: Option<String>,
        /// ボーン
        bones: Option<Vec<BoneName>>,
        /// モーフ
        morphs: Option<Vec<MorphName>>,
        /// 枠
        groups: Option<Vec<GroupName>>,
    }
    /// トゥーンの画像
    pub struct ToonFile {
        /// 番号
        slot: Int<1, 10>,
        /// PMD と同じフォルダーからの相対名。null は既定に戻す
        file: Nullable<String>,
    }
    /// 変更の種類
    pub enum EditKind {
        "update" => Update,
        "add" => Add,
        "delete" => Delete,
    }
    /// 剛体の形
    pub enum BodyShape {
        "sphere" => Sphere,
        "box" => Box,
        "capsule" => Capsule,
    }
    /// 剛体の動き。ボーン追従、物理演算、物理演算とボーン位置合せ
    pub enum BodyMode {
        "bone" => Bone,
        "physics" => Physics,
        "physics_aligned" => PhysicsAligned,
    }
    /// 剛体の変更。body は update と delete で必須、add では渡せない。delete はほかの項目を受けない
    pub struct BodyEdit where [
        Rule::When { field: "do", is: "update", or_absent: true, needs: &["body"], bars: &[] },
        Rule::When { field: "do", is: "add", or_absent: false, needs: &[], bars: &["body"] },
        Rule::When { field: "do", is: "delete", or_absent: false, needs: &["body"], bars: &[
            "copy_from", "name", "bone", "shape", "size", "position", "rotation_deg", "mode", "mass",
            "group", "no_collide_groups", "linear_damping", "angular_damping", "restitution",
            "friction",
        ] },
    ] {
        /// 変更の種類
        r#do: EditKind = "update",
        /// 対象
        body: Option<Body>,
        /// 値を写す元。後から個別の項目で上書きする
        copy_from: Option<Body>,
        /// 名前
        name: Option<String>,
        /// 関連ボーン。null はなし
        bone: Option<Nullable<Bone>>,
        /// 形
        shape: Option<BodyShape>,
        /// 大きさ。sphere は [半径]、box は [幅,高さ,奥行](各辺の半分)、capsule は [半径,円柱部の高さ]。null は変えない
        size: Option<List<Nullable<real!(0.1, REAL_MAX)>, 1, 3>>,
        /// 関連ボーンからの位置
        position: Option<Vec3Part>,
        /// 度
        rotation_deg: Option<Vec3Part>,
        /// 動き
        mode: Option<BodyMode>,
        /// 質量
        mass: Option<FromZero>,
        /// グループ
        group: Option<Int<1, 16>>,
        /// 衝突しないグループ
        no_collide_groups: Option<Vec<Int<1, 16>>>,
        /// 移動減衰
        linear_damping: Option<Real>,
        /// 回転減衰
        angular_damping: Option<Real>,
        /// 反発力
        restitution: Option<Real>,
        /// 摩擦力
        friction: Option<Real>,
    }
    /// 角度の制限、度。null の軸は変えない。Y は -90 より大きく 90 より小さい
    pub type JointAngle = Vec3Part where LIMIT_Y;
    /// ジョイントの変更。joint は update と delete で必須、add では渡せない。delete はほかの項目を受けない
    pub struct JointEdit where [
        Rule::When { field: "do", is: "update", or_absent: true, needs: &["joint"], bars: &[] },
        Rule::When { field: "do", is: "add", or_absent: false, needs: &[], bars: &["joint"] },
        Rule::When { field: "do", is: "delete", or_absent: false, needs: &["joint"], bars: &[
            "copy_from", "name", "body_a", "body_b", "position", "at_bone", "rotation_deg",
            "move_min", "move_max", "rotation_min_deg", "rotation_max_deg", "spring_move",
            "spring_rotation",
        ] },
        Rule::Exclusive("position", "at_bone"),
    ] {
        /// 変更の種類
        r#do: EditKind = "update",
        /// 対象
        joint: Option<Joint>,
        /// 値を写す元。後から個別の項目で上書きする
        copy_from: Option<Joint>,
        /// 名前
        name: Option<String>,
        /// 剛体 A
        body_a: Option<Body>,
        /// 剛体 B
        body_b: Option<Body>,
        /// モデル座標の位置
        position: Option<Vec3Part>,
        /// このボーンの初期位置に置く。position と同時に渡せない
        at_bone: Option<Bone>,
        /// 度
        rotation_deg: Option<Vec3Part>,
        /// 移動の下限
        move_min: Option<Vec3Part>,
        /// 移動の上限
        move_max: Option<Vec3Part>,
        /// 角度の下限
        rotation_min_deg: Option<JointAngle>,
        /// 角度の上限
        rotation_max_deg: Option<JointAngle>,
        /// 移動のばね。0 で無効
        spring_move: Option<Vec3Part>,
        /// 回転のばね。0 で無効
        spring_rotation: Option<Vec3Part>,
    }
}

args! {
    /// エフェクトを割り当てるモデル
    pub struct ModelObject {
        /// モデル
        model: Model,
    }
    /// エフェクトを割り当てるアクセサリ
    pub struct AccessoryObject {
        /// アクセサリ
        accessory: Acc,
    }
    /// エフェクトの対象
    pub enum EffectObject {
        _ => Model(ModelObject),
        _ => Accessory(AccessoryObject),
    }
    /// エフェクトを割り当てるモデルか、その材質
    pub struct ModelPart {
        /// モデル
        model: Model,
        /// 材質の番号。省くとモデル全体
        material: Option<Int<0, 65535>>,
    }
    /// エフェクトの対象。モデルは材質まで選べる
    pub enum EffectPart {
        _ => Model(ModelPart),
        _ => Accessory(AccessoryObject),
    }
    /// エフェクトの対象。default は個別の割当がない物の全体
    pub enum EffectTarget {
        "default" => Default,
        _ => Part(EffectPart),
    }
    /// 描画先と、それを持つエフェクト
    pub struct OffscreenOf {
        /// 描画先の名前
        name: String,
        /// effect.list の offscreen が返す値
        effect: String,
    }
    /// オフスクリーンの描画先。同名が複数のエフェクトにあれば effect も渡す
    pub enum Offscreen {
        _ => Name(String),
        _ => Of(OffscreenOf),
    }

    /// OpenNI の記録
    pub struct OniSource {
        /// 記録のファイル
        oni: OniPath,
    }
    /// 関節の位置を並べた JSON
    pub struct FramesSource {
        /// [[Vec3 を 23 個] か null] の JSON ファイル、単位 mm
        frames: ReadPath,
    }
    /// 動きの入力元
    pub enum MocapSource {
        "virtual" => Virtual,
        "device" => Device,
        _ => Oni(OniSource),
        _ => Frames(FramesSource),
    }

    /// 値で指定するカメラ。distance は正で手前から見る
    pub struct ShotView {
        /// 注視点
        position: Vec3,
        /// 画面と同じ符号の度
        rotation_deg: Vec3,
        /// 距離
        distance: Real,
        /// 視野角、度
        fov_deg: Fov,
        /// 平行投影
        orthographic: bool = false,
    }
    /// 撮るカメラ。track はカメラのキー、live は今の画面
    pub enum ShotCamera {
        "track" => Track,
        "live" => Live,
        "front" => Front,
        "back" => Back,
        "left" => Left,
        "right" => Right,
        "top" => Top,
        "bottom" => Bottom,
        "near_ground" => NearGround,
        _ => View(ShotView),
    }

    /// パネルの開閉。true で開く
    pub struct PanelStates {
        /// カメラ
        camera: Option<bool>,
        /// 照明
        light: Option<bool>,
        /// アクセサリ
        accessory: Option<bool>,
        /// ボーン
        bone: Option<bool>,
        /// 表情
        morph: Option<bool>,
        /// セルフ影
        self_shadow: Option<bool>,
    }
    /// タイムラインの枠の開閉。expanded か folded のどちらかが要る
    pub struct GroupState where [Rule::AnyOf(&["expanded", "folded"])] {
        /// モデル
        model: Option<Model>,
        /// 枠の名前、"表情"、"#番号" のどれか
        group: String,
        /// +/- の印。true で開く
        expanded: Option<bool>,
        /// 三角の印。true で閉じる
        folded: Option<bool>,
    }
    /// タイムラインの表示位置
    pub struct TimelineScroll {
        /// 一番上に出す系列
        track: Option<Track>,
        /// モデル
        model: Option<Model>,
        /// 一番左に出すフレーム
        first_frame: Option<Frame>,
    }
}

args! {
    /// 開いている文書か PMM
    pub enum BakeProject {
        "current" => Current,
        _ => File(ReadPath),
    }
    /// 物理を焼き込む。settle_steps と recording は同時に渡せない
    pub struct InteropBake where [Rule::Exclusive("settle_steps", "recording")] {
        /// モデル 1 体で、input とボーンの名前と順が同じ文書
        project: BakeProject,
        /// 終わりのフレーム。両端を含む
        end: InteropFrame,
        /// 始める前に静定させる回数。1/60 秒単位
        settle_steps: InteropFrame = 0,
        /// 記録したファイル
        recording: Option<ReadPath>,
    }
    /// 許す誤差
    pub struct ReduceTolerance {
        /// 位置、mm
        position_mm: AboveZero,
        /// 角度、度
        rotation_deg: real!(POSITIVE, 180.0),
    }
    /// 間引いた後の補間
    pub enum ReduceCurve {
        "linear" => Linear,
        "bezier" => Bezier,
    }
    /// キーの間引き。tolerance か max_bone_keys が要る。残りの項目には両方が要る
    pub struct InteropReduce where [
        Rule::AnyOf(&["tolerance", "max_bone_keys"]),
        Rule::Needs("keep_frames", &["tolerance", "max_bone_keys"]),
        Rule::Needs("joint_mm", &["tolerance", "max_bone_keys"]),
        Rule::Needs("joint_weight", &["tolerance", "max_bone_keys"]),
        Rule::Needs("interpolation", &["tolerance", "max_bone_keys"]),
    ] {
        /// 許す誤差
        tolerance: Option<ReduceTolerance>,
        /// ボーンのキーの上限。glTF と VRM の入力だけ
        max_bone_keys: Option<Int<1, 600_000>>,
        /// 必ず残す範囲。frames で切り出した後の番号
        keep_frames: Option<FrameRange>,
        /// 関節の位置の誤差、mm
        joint_mm: Option<AboveZero>,
        /// 関節の位置の重み
        joint_weight: FromZero = 0,
        /// 補間
        interpolation: ReduceCurve = "linear",
    }
}

/// One operation of a request. Its arguments are checked by the operation, not here.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub op: String,
    /// The object without its `op` field.
    pub args: Value,
}
impl Arg for Step {
    type Out = Self;
    fn schema() -> Value {
        json!({ "type": "object", "properties": { "op": { "type": "string" } }, "required": ["op"] })
    }
    fn label(_: &mut Types) -> String {
        "{op:str, …}".into()
    }
    fn takes(v: &Value) -> bool {
        v.is_object()
    }
    fn parse(v: &Value, at: &At, errors: &mut Errors) -> Option<Self> {
        let Some(map) = v.as_object() else {
            errors.add(at, || {
                OpError::new(Code::BadArgs, "{op:操作の名前, 引数…} が必要です").got(v)
            });
            return None;
        };
        let op = member::<String>(map, "op", None, at, errors)?;
        let mut args = map.clone();
        args.remove("op");
        let args = args.into();
        Some(Self { op, args })
    }
    fn json(out: &Self) -> Value {
        let mut all = out.args.clone();
        all["op"] = out.op.as_str().into();
        all
    }
}

args! {
    /// 場面を読む
    pub struct Read {
        /// 読取りの操作。省くと project.get
        reads: Option<Vec<Step>>,
    }

    /// 物理の計算。from_start は from から順に進める。settled は動きのない姿勢で落ち着かせる
    pub enum RenderPhysics {
        "from_start" => FromStart,
        "preroll" => Preroll,
        "settled" => Settled,
        "none" => None,
    }
    /// 描くときだけの表示
    pub struct RenderDisplay {
        /// モデルを隠す
        hide_models: Option<bool>,
        /// モデルを透かす
        transparent_models: Option<bool>,
        /// ワイヤーフレーム
        wireframe: Option<bool>,
        /// 剛体を出す
        rigid_bodies: Option<bool>,
    }
    /// 画面上の位置を調べるボーン
    pub struct Located {
        /// モデル
        model: Option<Model>,
        /// ボーン
        bone: Bone,
    }
    /// 場面を描く
    pub struct Render {
        /// 描くフレーム。省くと現在
        frames: Option<List<Frame, 1, 9>>,
        /// 物理と効果を計算し始めるフレーム
        from: Frame = 0,
        /// 撮るカメラ
        camera: ShotCamera = "track",
        /// 画像の大きさ、画素
        size: Int<64, 1536> = 768,
        /// 物理
        physics: RenderPhysics = "from_start",
        /// エフェクトを使う
        effects: bool = true,
        /// 描くときだけの表示
        display: Option<RenderDisplay>,
        /// 画像の中の位置も返すボーン
        locate: Option<Vec<Located>>,
    }

    /// 場面を編集する
    pub struct Edit {
        /// 上から順に実行する操作
        ops: Vec<Step>,
        /// 実行せず、変わるものだけを返す
        dry_run: bool = false,
        /// 編集した後の試写を付ける
        preview: Option<Render>,
        /// 読取りの応答の base。そこまで読んだものとして競合を調べる
        base: Option<String>,
    }
    /// ファイルに書き出す
    pub struct Export {
        /// 上から順に実行する操作
        ops: Vec<Step>,
        /// 読取りの応答の base。その後に別のプロジェクトへ替わっていれば断る
        base: Option<String>,
    }
    /// 時間のかかる仕事を調べるか止める
    pub struct Job where [PARTIAL_NEEDS_CANCEL] {
        /// 仕事の番号。省くと最後の仕事
        job: Option<String>,
        /// 終わるまで待つ秒数
        wait_s: Int<0, 25> = 0,
        /// 止めて、書きかけのファイルか録画を捨てる
        cancel: bool = false,
        /// cancel と一緒に渡すと、できた所までの動画か、MoCap のキーを残す
        keep_partial: bool = false,
    }
    /// 操作の引数と書式を調べる
    pub struct Help {
        /// 操作の名前
        ops: Option<Vec<String>>,
        /// 探す語
        search: Option<String>,
    }
}

const PARTIAL_NEEDS_CANCEL: Rule = Rule::Check(Check {
    schema: r#"{"if":{"properties":{"keep_partial":{"const":true}},"required":["keep_partial"]},
        "then":{"properties":{"cancel":{"not":{"const":false}}},"required":["cancel"]}}"#,
    holds: |v| v["keep_partial"] != true || v.get("cancel").is_some_and(|c| c != false),
    message: "keep_partial は cancel:true と一緒に渡します",
});
