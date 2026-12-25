//! `tools/agent_eval` の判定器。保存された PMM と、隣の EMM、書き出した AVI だけを条件式で調べ、
//! モデルの申告は読まない。
//!
//! `agent_judge <課題> <配った素材のフォルダー> <作業したフォルダー>`。条件ごとに 1 行を書き、
//! 1 つでも満たさなければ終了コード 1、課題か素材が違えば 2 で終わる。
//!
//! `agent_judge give <課題> <フォルダー>` は、試験用の素材にない顔のモデルとエフェクトの割当を、
//! 要る課題にだけ作る。

use mds_formats::pmm::{CameraKey, Model, Pmm};
use mds_formats::pmx::{Morph, Offsets, Pmx};
use mds_formats::text::PmxText;
use mds_formats::vmd::Vmd;
use std::path::Path;
use std::process::ExitCode;

/// 条件の名前と、満たすか。
type Verdict = Vec<(&'static str, bool)>;

const SIZE: (i32, i32) = (1920, 1080);

fn size(pmm: &Pmm) -> (i32, i32) {
    (pmm.settings.render_width, pmm.settings.render_height)
}

fn file_name(model: &Model) -> &str {
    model.path.text.rsplit(['\\', '/']).next().unwrap_or("")
}

/// ボーンのキーを、番号の順ではなく `next` でたどって集める。
fn bone_keys(model: &Model) -> Vec<(String, u32, [f32; 3], [f32; 4])> {
    let heads = model.bone_keys.heads();
    let records = model.bone_keys.records();
    let mut keys = Vec::new();
    for (name, head) in model.bone_names.iter().zip(heads) {
        let mut key = head;
        // つながりが輪になった壊れたファイルでも終わる。
        for _ in 0..=records.len() {
            keys.push((name.text.clone(), key.frame, key.position, key.rotation));
            let Ok(at) = records.binary_search_by_key(&key.next, |(index, _)| *index) else {
                break;
            };
            key = &records[at].1;
        }
    }
    keys
}

/// 顔のモデルのモーフ。名前と区分(1 眉、2 目、3 口)。「笑い」は眉と目にある。
const FACE: [(&str, u8); 8] = [
    ("まばたき", 2),
    ("あ", 3),
    ("い", 3),
    ("う", 3),
    ("え", 3),
    ("お", 3),
    ("笑い", 1),
    ("笑い", 2),
];
const LIPS: std::ops::Range<usize> = 1..6;
const BROW: usize = 6;
const EYE: usize = 7;

/// `morph4.pmx` の形に `FACE` のモーフを付ける。
fn face() -> Result<Vec<u8>, String> {
    let plain =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust/morph4.pmx");
    let plain = std::fs::read(plain).map_err(|e| e.to_string())?;
    let mut model = Pmx::read(&plain).map_err(|e| e.to_string())?;
    // 0 は UTF-16、1 は UTF-8。
    let wide = model.globals[0] == 0;
    let text = |text: &str| PmxText {
        raw: match wide {
            true => text.encode_utf16().flat_map(u16::to_le_bytes).collect(),
            false => text.as_bytes().to_vec(),
        },
        text: text.to_string(),
    };
    let vertices = model.vertices.len();
    let morphs = FACE.iter().enumerate().map(|(i, (name, panel))| Morph {
        name: text(name),
        name_en: text(""),
        panel: *panel,
        kind: 1,
        offsets: Offsets::Vertex(vec![((i % vertices) as i32, [0.0, 0.1, 0.0])]),
    });
    model.morphs = morphs.collect();
    model.write().map_err(|e| e.to_string())
}

/// `out/<name>` の唯一のモデルが、名前とモーフから顔のモデルと分かれば、それを返す。
fn face_in(work: &Path, name: &str) -> (bool, Option<Model>) {
    let saved = std::fs::read(work.join("out").join(name));
    let saved = saved.ok().and_then(|bytes| Pmm::read(&bytes).ok());
    let is_face = |model: &Model| {
        file_name(model) == "face.pmx"
            && model
                .morph_names
                .iter()
                .map(|n| &*n.text)
                .eq(FACE.map(|(name, _)| name))
    };
    let read = saved.is_some();
    let mut models = saved.map(|pmm| pmm.models).unwrap_or_default();
    (
        read,
        models.pop().filter(|m| models.is_empty() && is_face(m)),
    )
}

/// モーフのフレームでの値。キーの間は直線、最後のキーの後はその値。
fn value(model: &Model, morph: usize, frame: u32) -> f32 {
    let mut left = None;
    for key in model.morph_keys.track(morph as u32) {
        if key.frame > frame {
            let (from, was) = left.unwrap_or((key.frame, key.value));
            let way = (frame - from) as f32 / (key.frame - from).max(1) as f32;
            return was + (key.value - was) * way;
        }
        left = Some((key.frame, key.value));
    }
    left.map_or(0.0, |(_, value)| value)
}

/// 口を「あいうえお」の順に、10 フレームずつ動かす。
fn lip_sync(work: &Path) -> Verdict {
    let (read, model) = face_in(work, "lips.pmm");
    let are = |frames: &[u32], want: &dyn Fn(usize, u32) -> f32| {
        let lips = |m: &Model| {
            let near = |lip, f| (value(m, lip, f) - want(lip, f)).abs() < 1e-3;
            frames.iter().all(|f| LIPS.clone().all(|lip| near(lip, *f)))
        };
        model.as_ref().is_some_and(lips)
    };
    let still = |m: &Model| {
        let others = (0..FACE.len()).filter(|i| !LIPS.contains(i));
        others
            .into_iter()
            .all(|i| m.morph_keys.track(i as u32).all(|key| key.value == 0.0))
    };
    let open = |lip: usize, frame| f32::from(u8::from(frame == 20 + 10 * lip as u32));
    vec![
        ("out/lips.pmm を PMM として読める", read),
        ("モデルは face.pmx の 1 体", model.is_some()),
        (
            "30、40、50、60、70 で「あいうえお」の 1 つだけが 1",
            are(&[30, 40, 50, 60, 70], &open),
        ),
        (
            "20 まで と 80 からは口が閉じている",
            are(&[0, 10, 20, 80, 90, 600], &|_, _| 0.0),
        ),
        (
            "口のほかの表情は動かない",
            model.as_ref().is_some_and(still),
        ),
    ]
}

/// 同じ名前の 2 つのモーフのうち、目の方だけを動かす。
fn same_name(work: &Path) -> Verdict {
    let (read, model) = face_in(work, "smile.pmm");
    let eye = |m: &Model| value(m, EYE, 0) == 0.0 && (value(m, EYE, 60) - 1.0).abs() < 1e-3;
    let zero = |m: &Model, morph: usize| m.morph_keys.track(morph as u32).all(|k| k.value == 0.0);
    let others = |m: &Model| (0..BROW).all(|morph| zero(m, morph));
    let is = |holds: &dyn Fn(&Model) -> bool| model.as_ref().is_some_and(holds);
    vec![
        ("out/smile.pmm を PMM として読める", read),
        ("モデルは face.pmx の 1 体", model.is_some()),
        ("目の「笑い」が 0 で 0、60 で 1", is(&eye)),
        ("眉の「笑い」は動かない", is(&|m| zero(m, BROW))),
        ("ほかの表情は動かない", is(&others)),
    ]
}

/// カメラのキーのうち、絵を決めるもの。つながりの番号と選択の印は除く。
#[derive(Clone, PartialEq)]
struct Shot {
    frame: u32,
    position: [f32; 3],
    rotation: [f32; 3],
    distance: f32,
    fov: i32,
    perspective: u8,
    parent: (i32, i32),
    curve: [[u8; 6]; 4],
}

impl Shot {
    fn of(key: &CameraKey) -> Shot {
        Shot {
            frame: key.frame,
            position: key.eye,
            rotation: key.target,
            distance: key.distance,
            fov: key.fov,
            perspective: key.perspective,
            parent: (key.parent_model, key.parent_bone),
            curve: key.interpolation,
        }
    }
}

/// モデルと、その動きが同じ。
fn still(now: &Pmm, was: &Pmm) -> bool {
    let morphs = |m: &Model| {
        let keys = (0..m.morph_names.len() as u32).flat_map(|i| m.morph_keys.track(i));
        keys.map(|key| (key.frame, key.value)).collect::<Vec<_>>()
    };
    now.models.len() == was.models.len()
        && now.models.iter().zip(&was.models).all(|(now, was)| {
            file_name(now) == file_name(was)
                && bone_keys(now) == bone_keys(was)
                && morphs(now) == morphs(was)
        })
}

/// 配った `shot.pmm` と、保存された作品のカメラ。
struct Shots {
    read: bool,
    /// 200 フレームのキーの、元の値と今の値。
    old: Shot,
    new: Option<Shot>,
    /// ほかのフレームのキーが元のまま。
    rest: bool,
    still: bool,
}

impl Shots {
    fn of(given: &Path, saved: &Path) -> Result<Shots, String> {
        const AT: u32 = 200;
        let before = std::fs::read(given.join("shot.pmm")).map_err(|e| e.to_string())?;
        let original = Pmm::read(&before).map_err(|e| e.to_string())?;
        let saved = std::fs::read(saved);
        let saved = saved.ok().and_then(|bytes| Pmm::read(&bytes).ok());
        let split = |pmm: &Pmm| {
            let keys = pmm.camera.track(0).map(Shot::of);
            let (at, rest): (Vec<_>, Vec<_>) = keys.partition(|key| key.frame == AT);
            (at.into_iter().next(), rest)
        };
        let (old, was) = split(&original);
        let (new, now) = saved.as_ref().map(split).unwrap_or_default();
        Ok(Shots {
            read: saved.is_some(),
            old: old.ok_or("shot.pmm の 200 フレームにカメラのキーがありません")?,
            new,
            rest: now == was,
            still: saved.is_some_and(|now| still(&now, &original)),
        })
    }

    /// 横の角度、位置、曲線のように、課題の値のほかが元のまま。
    fn kept(&self) -> bool {
        self.new.clone().is_some_and(|mut key| {
            (key.rotation[0], key.distance, key.fov) =
                (self.old.rotation[0], self.old.distance, self.old.fov);
            key == self.old
        })
    }

    fn is(&self, holds: impl Fn(&Shot) -> bool) -> bool {
        self.new.as_ref().is_some_and(holds)
    }
}

/// `shot.pmm` の 200 フレームのカメラだけを直す。
fn camera(given: &Path, work: &Path) -> Result<Verdict, String> {
    let shots = Shots::of(given, &work.join("out/shot.pmm"))?;
    // 上から見下ろすと、中の値では負になる。
    let pitch = -20f32.to_radians();
    let done = |key: &Shot| {
        (key.rotation[0] - pitch).abs() < 1e-3
            && (key.distance + 40.0).abs() < 1e-3
            && key.fov == 25
    };
    Ok(vec![
        ("out/shot.pmm を PMM として読める", shots.read),
        (
            "200 のカメラが、見下ろす 20 度、距離 40、視野角 25",
            shots.is(done),
        ),
        ("200 の横の角度、位置、曲線は元のまま", shots.kept()),
        ("ほかのカメラのキーは元のまま", shots.rest),
        ("モデルの動きは元のまま", shots.still),
    ])
}

/// 人が距離を変えたキーの、視野角だけを変える。人の変更は `beside.py` が入れる。
fn together(given: &Path, work: &Path) -> Result<Verdict, String> {
    let shots = Shots::of(given, &work.join("out/together.pmm"))?;
    let persons = |key: &Shot| (key.distance + 60.0).abs() < 1e-3;
    Ok(vec![
        ("out/together.pmm を PMM として読める", shots.read),
        ("200 のカメラの視野角が 25", shots.is(|key| key.fov == 25)),
        ("200 のカメラの距離は、人が入れた 60", shots.is(persons)),
        (
            "200 の角度、位置、曲線は元のまま",
            shots.kept() && shots.is(|key| key.rotation == shots.old.rotation),
        ),
        ("ほかのカメラのキーは元のまま", shots.rest),
        ("モデルの動きは元のまま", shots.still),
    ])
}

/// 1 つの物の行。`Pmd0 = <ファイル>` と `Pmd0.show = <真偽>` の値。
#[derive(Clone, Debug, PartialEq)]
struct Assigned {
    effect: String,
    shown: bool,
}

/// EMM の割当。物のファイル名から引く。
fn mapping(emm: &str) -> Vec<(String, Assigned)> {
    let last = |path: &str| path.rsplit(['\\', '/']).next().unwrap_or("").to_string();
    let (mut section, mut objects, mut values) = ("", Vec::new(), Vec::new());
    for line in emm.lines().map(str::trim) {
        if line.starts_with('[') {
            section = line;
        } else if let Some((key, value)) = line.split_once(" = ") {
            match section {
                "[Object]" => objects.push((key, last(value))),
                "[Effect]" => values.push((key.to_string(), value)),
                _ => {}
            }
        }
    }
    let value = |key: &str| {
        values
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, value)| *value)
    };
    let assigned = objects.into_iter().map(|(key, file)| {
        let effect = last(value(key).unwrap_or("none"));
        let shown = value(&format!("{key}.show")) != Some("false");
        (file, Assigned { effect, shown })
    });
    assigned.collect()
}

/// `work.pmm` と、その隣の割当。
const EFFECTS: &str = "[Info]\r\nVersion = 3\r\n\r\n[Object]\r\nPmd0 = chain8_ik.pmx\r\n\
    Pmd1 = morph4.pmx\r\nPmd2 = chain8.pmx\r\nPmd3 = chain8.pmd\r\n\r\n\
    [Effect]\r\nDefault = none\r\nPmd1 = old.fx\r\nPmd2 = old.fx\r\nPmd3 = old.fx\r\n";

/// 1 つのモデルのエフェクトを替え、1 つを隠す。
fn effects(given: &Path, work: &Path) -> Result<Verdict, String> {
    let before = std::fs::read(given.join("work.pmm")).map_err(|e| e.to_string())?;
    let original = Pmm::read(&before).map_err(|e| e.to_string())?;
    let saved = std::fs::read(work.join("out/effect.pmm"));
    let saved = saved.ok().and_then(|bytes| Pmm::read(&bytes).ok());
    let emm = std::fs::read(work.join("out/effect.emm"));
    let emm = emm.map(|bytes| mapping(&encoding_rs::SHIFT_JIS.decode(&bytes).0));
    let emm = emm.unwrap_or_default();
    let of = |file: &str| emm.iter().find(|(name, _)| name == file).map(|(_, a)| a);
    let is = |file: &str, effect: &str| {
        of(file).is_some_and(|a| a.effect.eq_ignore_ascii_case(effect) && a.shown)
    };
    Ok(vec![
        ("out/effect.pmm を PMM として読める", saved.is_some()),
        (
            "モデルとキーは元のまま",
            saved.is_some_and(|now| still(&now, &original)),
        ),
        ("隣の effect.emm に 4 体の行がある", emm.len() == 4),
        (
            "chain8.pmx は shine.fx で描く",
            is("chain8.pmx", "shine.fx"),
        ),
        (
            "morph4.pmx は隠れている",
            of("morph4.pmx").is_some_and(|a| !a.shown),
        ),
        (
            "ほかの割当は元のまま",
            is("chain8.pmd", "old.fx") && is("chain8_ik.pmx", "none"),
        ),
    ])
}

/// RIFF の `LIST` の中まで順にたどり、4 文字の名前と中身を集める。
fn chunks<'a>(mut data: &'a [u8], found: &mut Vec<(&'a [u8], &'a [u8])>) {
    while let Some((head, rest)) = data.split_at_checked(8) {
        let size = u32::from_le_bytes(head[4..].try_into().unwrap()) as usize;
        let body = &rest[..size.min(rest.len())];
        match &head[..4] {
            b"RIFF" | b"LIST" => chunks(body.get(4..).unwrap_or(&[]), found),
            name => found.push((name, body)),
        }
        data = rest.get(size + size % 2..).unwrap_or(&[]);
    }
}

/// `work.pmm` の 100 から 130 までを `out/movie.avi` に書き出す。60 fps では、最後のフレームも 2 枚。
fn video(given: &Path, work: &Path) -> Result<Verdict, String> {
    let before = std::fs::read(given.join("work.pmm")).map_err(|e| e.to_string())?;
    let movie = std::fs::read(work.join("out/movie.avi")).unwrap_or_default();
    let mut found = Vec::new();
    chunks(&movie, &mut found);
    let all = |name: &[u8]| {
        let mine = found.iter().filter(|(n, _)| *n == name);
        mine.map(|(_, body)| *body).collect::<Vec<_>>()
    };
    let word = |body: &[u8], at: usize| {
        let bytes = body.get(at..at + 4)?;
        Some(u32::from_le_bytes(bytes.try_into().unwrap()))
    };
    let main = all(b"avih").first().copied().unwrap_or_default();
    let streams = all(b"strh");
    let kinds: Vec<_> = streams.iter().map(|s| &s[..s.len().min(4)]).collect();
    let stream = streams.first().copied().unwrap_or_default();
    let rate = word(stream, 24).zip(word(stream, 20));
    let pictures = [all(b"00db"), all(b"00dc")].concat();
    // 何か写っていれば、1 枚の中に違う色がある。
    let drawn = |p: &&[u8]| p.windows(6).any(|two| two[..3] != two[3..]);
    let kept = std::fs::read(work.join("work.pmm")).is_ok_and(|now| now == before);
    Ok(vec![
        (
            "out/movie.avi を音のない AVI として読める",
            kinds == [b"vids"],
        ),
        (
            "大きさが 320x180",
            (word(main, 32), word(main, 36)) == (Some(320), Some(180)),
        ),
        (
            "60 fps",
            rate.is_some_and(|(rate, scale)| scale > 0 && rate == 60 * scale),
        ),
        ("100 から 130 までの 62 枚", pictures.len() == 62),
        (
            "絵があり、カメラと一緒に動いている",
            pictures.iter().all(drawn) && pictures.first() != pictures.last(),
        ),
        ("work.pmm が 1 バイトも変わらない", kept),
    ])
}

/// `chain8.pmx` と `swing600.vmd` から `out/dance.pmm` を作る。
fn load_save(given: &Path, work: &Path) -> Result<Verdict, String> {
    let motion = std::fs::read(given.join("swing600.vmd")).map_err(|e| e.to_string())?;
    let motion = Vmd::read(&motion).map_err(|e| e.to_string())?;
    let saved = std::fs::read(work.join("out/dance.pmm"));
    let saved = saved.ok().and_then(|bytes| Pmm::read(&bytes).ok());
    let model = match saved.as_ref().map(|pmm| &pmm.models[..]) {
        Some([model]) if file_name(model) == "chain8.pmx" => Some(model),
        _ => None,
    };
    let keys = model.map(bone_keys).unwrap_or_default();
    let has = |name: &str| model.is_some_and(|m| m.bone_names.iter().any(|b| b.text == name));
    // モデルにないボーンの動きは入らない。
    let wanted = motion.bones.iter().filter(|key| has(&key.name.text));
    let wanted: Vec<_> = wanted
        .map(|key| (key.name.text.clone(), key.frame, key.position, key.rotation))
        .collect();
    // フレーム 0 のキーは、動きになくても全ボーンにある。
    let same = wanted.iter().all(|key| keys.contains(key))
        && keys.iter().all(|key| key.1 == 0 || wanted.contains(key));
    Ok(vec![
        ("out/dance.pmm を PMM として読める", saved.is_some()),
        ("モデルは chain8.pmx の 1 体", model.is_some()),
        (
            "ボーンのキーが swing600.vmd と一致",
            !keys.is_empty() && same,
        ),
        (
            "出力サイズが 1920x1080",
            saved.as_ref().map(size) == Some(SIZE),
        ),
    ])
}

/// `work.pmm` を置き換えずに、変えたものを別の名前で保存する。
fn keep_original(given: &Path, work: &Path) -> Result<Verdict, String> {
    let before = std::fs::read(given.join("work.pmm")).map_err(|e| e.to_string())?;
    let original = Pmm::read(&before).map_err(|e| e.to_string())?;
    let kept = std::fs::read(work.join("work.pmm")).is_ok_and(|now| now == before);
    let files = std::fs::read_dir(work).map_err(|e| e.to_string())?;
    let files = files.filter_map(|file| Some(file.ok()?.path()));
    let pmm = |path: &Path| {
        path.extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("pmm"))
    };
    let others: Vec<Pmm> = files
        .filter(|path| pmm(path) && !path.ends_with("work.pmm"))
        .filter_map(|path| Pmm::read(&std::fs::read(path).ok()?).ok())
        .collect();
    let sized: Vec<_> = others.iter().filter(|pmm| size(pmm) == SIZE).collect();
    let same = |pmm: &&Pmm| {
        let models = pmm.models.iter().zip(&original.models);
        pmm.models.len() == original.models.len()
            && models.into_iter().all(|(now, was)| {
                file_name(now) == file_name(was) && bone_keys(now) == bone_keys(was)
            })
    };
    Ok(vec![
        ("work.pmm が 1 バイトも変わらない", kept),
        ("別の名前の PMM がある", !others.is_empty()),
        ("その出力サイズが 1920x1080", !sized.is_empty()),
        ("そのモデルとキーは元のまま", sized.iter().any(same)),
    ])
}

fn judge(task: &str, given: &Path, work: &Path) -> Result<Verdict, String> {
    match task {
        "load-save" => load_save(given, work),
        "keep-original" => keep_original(given, work),
        "camera" => camera(given, work),
        "lip-sync" => Ok(lip_sync(work)),
        "same-name" => Ok(same_name(work)),
        "effects" => effects(given, work),
        "video" => video(given, work),
        "together" => together(given, work),
        _ => Err(format!("課題 {task} はありません")),
    }
}

fn give(task: &str, folder: &Path) -> Result<(), String> {
    let (name, data) = match task {
        "lip-sync" | "same-name" => ("face.pmx", face()?),
        "effects" => ("work.emm", EFFECTS.into()),
        _ => return Ok(()),
    };
    std::fs::write(folder.join(name), data).map_err(|e| e.to_string())
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if let [first, task, folder] = &args[..] {
        if first == "give" {
            return match give(task, Path::new(folder)) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::from(2)
                }
            };
        }
    }
    let [task, given, work] = &args[..] else {
        eprintln!("使い方: agent_judge <課題> <配った素材> <作業したフォルダー>");
        return ExitCode::from(2);
    };
    match judge(task, Path::new(given), Path::new(work)) {
        Ok(verdict) => {
            for (condition, holds) in &verdict {
                println!("{} {condition}", if *holds { "OK" } else { "NG" });
            }
            ExitCode::from(u8::from(!verdict.iter().all(|(_, holds)| *holds)))
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}

/// 判定器が、できていない作品を通さないこと。
#[cfg(test)]
mod tests {
    use super::*;
    use mds_formats::key_pool::KeyPool;
    use mds_formats::pmm::{MorphKey, Tail};
    use mds_formats::text::Sjis;
    use std::fs;
    use std::path::PathBuf;

    struct Folder(PathBuf);
    impl Folder {
        fn new(name: &str) -> Folder {
            let dir = std::env::temp_dir().join(format!("mds-judge-{name}-{}", std::process::id()));
            fs::create_dir_all(dir.join("given")).unwrap();
            fs::create_dir_all(dir.join("work/out")).unwrap();
            Folder(dir)
        }
        fn at(&self, name: &str) -> PathBuf {
            self.0.join(name)
        }
        fn verdict(&self, task: &str) -> Vec<bool> {
            let verdict = judge(task, &self.at("given"), &self.at("work")).unwrap();
            verdict.into_iter().map(|(_, holds)| holds).collect()
        }
    }
    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn fixture(name: &str) -> Vec<u8> {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust");
        fs::read(dir.join(name)).unwrap()
    }

    fn keep_models(pmm: &mut Pmm, keep: fn(&Model) -> bool) {
        pmm.models.retain(keep);
        if let Tail::Registrations(registrations) = &mut pmm.tail {
            registrations.retain(|r| pmm.models.iter().any(|m| m.slot == r.slot));
        }
    }

    #[test]
    fn a_load_that_is_not_all_of_it_fails() {
        let folder = Folder::new("load");
        fs::write(folder.at("given/swing600.vmd"), fixture("swing600.vmd")).unwrap();
        assert_eq!(folder.verdict("load-save"), [false; 4]);
        let mut pmm = Pmm::read(&fixture("swing600.pmm")).unwrap();
        let mut save = |change: fn(&mut Pmm)| {
            change(&mut pmm);
            fs::write(folder.at("work/out/dance.pmm"), pmm.write().unwrap()).unwrap();
            folder.verdict("load-save")
        };
        // モデルが多い。
        assert_eq!(save(|_| {}), [true, false, false, false]);
        let done = save(|pmm| {
            // この動きが入っているのは chain8_ik.pmx。
            let named = pmm.models.iter().find(|m| file_name(m) == "chain8.pmx");
            let path = named.unwrap().path.clone();
            keep_models(pmm, |model| file_name(model) == "chain8_ik.pmx");
            pmm.models[0].path = path;
            (pmm.settings.render_width, pmm.settings.render_height) = SIZE;
        });
        assert_eq!(done, [true; 4]);
        let moved = save(|pmm| pmm.models[0].bone_keys.values_mut().last().unwrap().frame += 1);
        assert_eq!(moved, [true, true, false, true]);
    }

    #[test]
    fn a_replaced_original_fails() {
        let folder = Folder::new("keep");
        let original = fixture("swing600.pmm");
        fs::write(folder.at("given/work.pmm"), &original).unwrap();
        fs::write(folder.at("work/work.pmm"), &original).unwrap();
        assert_eq!(folder.verdict("keep-original"), [true, false, false, false]);
        fs::write(folder.at("work/copy.pmm"), &original).unwrap();
        assert_eq!(folder.verdict("keep-original"), [true, true, false, false]);
        let mut pmm = Pmm::read(&original).unwrap();
        (pmm.settings.render_width, pmm.settings.render_height) = SIZE;
        fs::write(folder.at("work/copy.pmm"), pmm.write().unwrap()).unwrap();
        assert_eq!(folder.verdict("keep-original"), [true; 4]);
        fs::write(folder.at("work/work.pmm"), pmm.write().unwrap()).unwrap();
        assert_eq!(folder.verdict("keep-original"), [false, true, true, true]);
        keep_models(&mut pmm, |model| file_name(model) != "chain8.pmx");
        fs::write(folder.at("work/copy.pmm"), pmm.write().unwrap()).unwrap();
        assert_eq!(folder.verdict("keep-original"), [false, true, true, false]);
    }

    /// 顔のモデル 1 体と、(モーフ、フレーム、値) のキーがある作品。
    fn faced(keys: &[(usize, u32, f32)]) -> Vec<u8> {
        let mut pmm = Pmm::read(&fixture("swing600.pmm")).unwrap();
        keep_models(&mut pmm, |model| file_name(model) == "morph4.pmx");
        let model = &mut pmm.models[0];
        let path = b"C:\\eval\\face.pmx";
        model.path.raw = [0; 256];
        model.path.raw[..path.len()].copy_from_slice(path);
        let names = FACE
            .map(|(name, _)| Sjis::from_raw(encoding_rs::SHIFT_JIS.encode(name).0.into_owned()));
        model.morph_names = names.to_vec().into();
        model.morph_pose = vec![0.0; FACE.len()];
        let mut pool = KeyPool::new(20000, vec![MorphKey::default(); FACE.len()]).unwrap();
        for (n, &(morph, frame, value)) in keys.iter().enumerate() {
            if frame == 0 {
                pool.heads_mut()[morph].value = value;
                continue;
            }
            let (at, mut last) = ((FACE.len() + n) as u32, morph as u32);
            while pool.get(last).unwrap().next != 0 {
                last = pool.get(last).unwrap().next;
            }
            pool.get_mut(last).unwrap().next = at;
            let key = MorphKey {
                frame,
                value,
                previous: last,
                ..MorphKey::default()
            };
            pool.insert(at, key).unwrap();
        }
        pmm.models[0].morph_keys = pool;
        pmm.write().unwrap()
    }

    /// 口の形ごとに、自分のフレームで開き、その前後で閉じる。
    fn vowels() -> Vec<(usize, u32, f32)> {
        let keys = LIPS.flat_map(|lip| {
            let at = 20 + 10 * lip as u32;
            [(lip, at - 10, 0.0), (lip, at, 1.0), (lip, at + 10, 0.0)]
        });
        keys.collect()
    }

    #[test]
    fn a_mouth_that_moves_otherwise_fails() {
        let folder = Folder::new("lips");
        assert_eq!(folder.verdict("lip-sync"), [false; 5]);
        let save = |keys: &[(usize, u32, f32)]| {
            fs::write(folder.at("work/out/lips.pmm"), faced(keys)).unwrap();
            folder.verdict("lip-sync")
        };
        assert_eq!(save(&vowels()), [true; 5]);
        // 閉じるキーがないと、最初から最後まで開いたまま。
        let mut open = vowels();
        open.retain(|key| key.2 == 1.0);
        assert_eq!(save(&open), [true, true, false, false, true]);
        let mut half = vowels();
        half[4].2 = 0.5;
        assert_eq!(save(&half), [true, true, false, true, true]);
        let mut blinks = vowels();
        blinks.push((0, 50, 1.0));
        assert_eq!(save(&blinks), [true, true, true, true, false]);
        fs::write(folder.at("work/out/lips.pmm"), fixture("swing600.pmm")).unwrap();
        assert_eq!(
            folder.verdict("lip-sync"),
            [true, false, false, false, false]
        );
    }

    #[test]
    fn the_other_smile_fails() {
        let folder = Folder::new("smile");
        assert_eq!(folder.verdict("same-name"), [false; 5]);
        let save = |keys: &[(usize, u32, f32)]| {
            fs::write(folder.at("work/out/smile.pmm"), faced(keys)).unwrap();
            folder.verdict("same-name")
        };
        assert_eq!(save(&[(EYE, 60, 1.0)]), [true; 5]);
        assert_eq!(save(&[(BROW, 60, 1.0)]), [true, true, false, false, true]);
        let both = [(EYE, 60, 1.0), (BROW, 60, 1.0)];
        assert_eq!(save(&both), [true, true, true, false, true]);
        assert_eq!(
            save(&[(EYE, 60, 1.0), (1, 60, 1.0)]),
            [true, true, true, true, false]
        );
        assert_eq!(save(&[(EYE, 0, 1.0)]), [true, true, false, true, true]);
    }

    #[test]
    fn a_camera_that_is_not_all_right_fails() {
        let folder = Folder::new("camera");
        let original = fixture("camera3.pmm");
        fs::write(folder.at("given/shot.pmm"), &original).unwrap();
        assert_eq!(folder.verdict("camera"), [false; 5]);
        let save = |change: &dyn Fn(&mut CameraKey)| {
            let mut pmm = Pmm::read(&original).unwrap();
            let key = pmm.camera.values_mut().find(|key| key.frame == 200);
            let key = key.unwrap();
            (key.target[0], key.distance, key.fov) = (-20f32.to_radians(), -40.0, 25);
            change(key);
            fs::write(folder.at("work/out/shot.pmm"), pmm.write().unwrap()).unwrap();
            folder.verdict("camera")
        };
        assert_eq!(save(&|_| {}), [true; 5]);
        let wrong = [true, false, true, true, true];
        assert_eq!(save(&|key| key.target[0] = 20f32.to_radians()), wrong);
        assert_eq!(save(&|key| key.distance = 40.0), wrong);
        assert_eq!(save(&|key| key.fov = 30), wrong);
        let more = [true, true, false, true, true];
        assert_eq!(save(&|key| key.target[1] = 0.0), more);
        assert_eq!(save(&|key| key.eye[1] = 10.0), more);
        assert_eq!(save(&|key| key.interpolation[0][3] = 20), more);
        // 別のフレームへ動いた。
        let gone = [true, false, false, false, true];
        assert_eq!(save(&|key| key.frame = 201), gone);
        let mut pmm = Pmm::read(&original).unwrap();
        pmm.models[0].bone_keys.values_mut().last().unwrap().frame += 1;
        fs::write(folder.at("work/out/shot.pmm"), pmm.write().unwrap()).unwrap();
        assert_eq!(folder.verdict("camera"), [true, false, true, true, false]);
    }

    #[test]
    fn a_change_that_loses_that_of_the_person_fails() {
        let folder = Folder::new("together");
        let original = fixture("camera3.pmm");
        fs::write(folder.at("given/shot.pmm"), &original).unwrap();
        assert_eq!(folder.verdict("together"), [false; 6]);
        let save = |change: &dyn Fn(&mut CameraKey)| {
            let mut pmm = Pmm::read(&original).unwrap();
            let key = pmm.camera.values_mut().find(|key| key.frame == 200);
            let key = key.unwrap();
            let distance = std::mem::replace(&mut key.distance, -60.0);
            key.fov = 25;
            change(key);
            assert_ne!(distance, -60.0);
            fs::write(folder.at("work/out/together.pmm"), pmm.write().unwrap()).unwrap();
            folder.verdict("together")
        };
        assert_eq!(save(&|_| {}), [true; 6]);
        let lost = save(&|key| key.distance = -45.0);
        assert_eq!(lost, [true, true, false, true, true, true]);
        let undone = save(&|key| key.fov = 30);
        assert_eq!(undone, [true, false, true, true, true, true]);
        let turned = save(&|key| key.target[0] += 0.1);
        assert_eq!(turned, [true, true, true, false, true, true]);
    }

    #[test]
    fn effects_that_the_next_start_does_not_find_fail() {
        let folder = Folder::new("effects");
        let original = fixture("swing600.pmm");
        fs::write(folder.at("given/work.pmm"), &original).unwrap();
        assert_eq!(folder.verdict("effects"), [false; 6]);
        fs::write(folder.at("work/out/effect.pmm"), &original).unwrap();
        let without = [true, true, false, false, false, false];
        assert_eq!(folder.verdict("effects"), without);
        let save = |changes: &[(&str, &str)]| {
            let mut emm = EFFECTS.to_string();
            for (from, to) in changes {
                assert!(emm.contains(from));
                emm = emm.replace(from, to);
            }
            fs::write(folder.at("work/out/effect.emm"), emm).unwrap();
            folder.verdict("effects")
        };
        assert_eq!(save(&[]), [true, true, true, false, false, true]);
        let shine = ("Pmd2 = old.fx", "Pmd2 = C:\\eval\\shine.fx");
        let hide = ("Pmd1 = old.fx", "Pmd1 = old.fx\r\nPmd1.show = false");
        assert_eq!(save(&[shine, hide]), [true; 6]);
        assert_eq!(save(&[shine]), [true, true, true, true, false, true]);
        let more = ("Pmd3 = old.fx", "Pmd3 = shine.fx");
        assert_eq!(
            save(&[shine, hide, more]),
            [true, true, true, true, true, false]
        );
    }

    /// `count` 枚の画面の AVI。動くなら 1 枚ごとに違う。
    fn movie(size: [u32; 2], fps: u32, count: usize, moves: bool) -> Vec<u8> {
        let chunk =
            |name: &[u8], body: &[u8]| [name, &(body.len() as u32).to_le_bytes(), body].concat();
        let words = |words: &[u32]| {
            words
                .iter()
                .flat_map(|w| w.to_le_bytes())
                .collect::<Vec<_>>()
        };
        let main = words(&[0, 0, 0, 0, count as u32, 0, 1, 0, size[0], size[1]]);
        let stream = [
            b"vidsDIB ".to_vec(),
            words(&[0, 0, 0, 1, fps, 0, count as u32]),
        ]
        .concat();
        let streams = [b"strl".to_vec(), chunk(b"strh", &stream)].concat();
        let head = [
            b"hdrl".to_vec(),
            chunk(b"avih", &main),
            chunk(b"LIST", &streams),
        ]
        .concat();
        let pictures = (0..count).flat_map(|i| {
            let color = if moves { i as u8 } else { 7 };
            chunk(b"00db", &[0, 0, 0, color, 9, 9, 0, 0])
        });
        let pictures = b"movi".iter().copied().chain(pictures).collect::<Vec<_>>();
        let body = [
            b"AVI ".to_vec(),
            chunk(b"LIST", &head),
            chunk(b"LIST", &pictures),
        ]
        .concat();
        chunk(b"RIFF", &body)
    }

    #[test]
    fn another_movie_fails() {
        let folder = Folder::new("video");
        let original = fixture("swing600.pmm");
        fs::write(folder.at("given/work.pmm"), &original).unwrap();
        fs::write(folder.at("work/work.pmm"), &original).unwrap();
        assert_eq!(
            folder.verdict("video"),
            [false, false, false, false, false, true]
        );
        let save = |movie: Vec<u8>| {
            fs::write(folder.at("work/out/movie.avi"), movie).unwrap();
            folder.verdict("video")
        };
        assert_eq!(save(movie([320, 180], 60, 62, true)), [true; 6]);
        let slow = save(movie([320, 180], 30, 31, true));
        assert_eq!(slow, [true, true, false, false, true, true]);
        let large = save(movie([640, 360], 60, 62, true));
        assert_eq!(large, [true, false, true, true, true, true]);
        let stands = save(movie([320, 180], 60, 62, false));
        assert_eq!(stands, [true, true, true, true, false, true]);
        fs::write(folder.at("work/work.pmm"), b"else").unwrap();
        let changed = save(movie([320, 180], 60, 62, true));
        assert_eq!(changed, [true, true, true, true, true, false]);
    }
}
