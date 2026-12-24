//! `tools/agent_eval` の判定器。保存された PMM だけを条件式で調べ、モデルの申告は読まない。
//!
//! `agent_judge <課題> <配った素材のフォルダー> <作業したフォルダー>`。条件ごとに 1 行を書き、
//! 1 つでも満たさなければ終了コード 1、課題か素材が違えば 2 で終わる。
//!
//! `agent_judge give <課題> <フォルダー>` は、試験用の素材にない顔のモデルを、要る課題にだけ作る。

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

/// `shot.pmm` の 200 フレームのカメラだけを直す。
fn camera(given: &Path, work: &Path) -> Result<Verdict, String> {
    const AT: u32 = 200;
    let before = std::fs::read(given.join("shot.pmm")).map_err(|e| e.to_string())?;
    let original = Pmm::read(&before).map_err(|e| e.to_string())?;
    let saved = std::fs::read(work.join("out/shot.pmm"));
    let saved = saved.ok().and_then(|bytes| Pmm::read(&bytes).ok());
    let keys = |pmm: &Pmm| pmm.camera.track(0).map(Shot::of).collect::<Vec<_>>();
    let was = keys(&original);
    let now = saved.as_ref().map(keys).unwrap_or_default();
    let at = |keys: &[Shot]| keys.iter().find(|key| key.frame == AT).cloned();
    let old = at(&was).ok_or("shot.pmm の 200 フレームにカメラのキーがありません")?;
    let new = at(&now);
    let rest = |keys: &[Shot]| {
        let others = keys.iter().filter(|key| key.frame != AT);
        others.cloned().collect::<Vec<_>>()
    };
    // 上から見下ろすと、中の値では負になる。
    let pitch = -20f32.to_radians();
    let done = |key: &Shot| {
        (key.rotation[0] - pitch).abs() < 1e-3
            && (key.distance + 40.0).abs() < 1e-3
            && key.fov == 25
    };
    let kept = |key: &Shot| {
        let mut key = key.clone();
        (key.rotation[0], key.distance, key.fov) = (old.rotation[0], old.distance, old.fov);
        key == old
    };
    let still = |pmm: &Pmm| {
        let morphs = |m: &Model| {
            let keys = (0..m.morph_names.len() as u32).flat_map(|i| m.morph_keys.track(i));
            keys.map(|key| (key.frame, key.value)).collect::<Vec<_>>()
        };
        pmm.models.len() == original.models.len()
            && pmm.models.iter().zip(&original.models).all(|(now, was)| {
                file_name(now) == file_name(was)
                    && bone_keys(now) == bone_keys(was)
                    && morphs(now) == morphs(was)
            })
    };
    Ok(vec![
        ("out/shot.pmm を PMM として読める", saved.is_some()),
        (
            "200 のカメラが、見下ろす 20 度、距離 40、視野角 25",
            new.as_ref().is_some_and(done),
        ),
        (
            "200 の横の角度、位置、曲線は元のまま",
            new.as_ref().is_some_and(kept),
        ),
        (
            "ほかのカメラのキーは元のまま",
            saved.is_some() && rest(&now) == rest(&was),
        ),
        ("モデルの動きは元のまま", saved.as_ref().is_some_and(still)),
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
        _ => Err(format!("課題 {task} はありません")),
    }
}

fn give(task: &str, folder: &Path) -> Result<(), String> {
    if ["lip-sync", "same-name"].contains(&task) {
        std::fs::write(folder.join("face.pmx"), face()?).map_err(|e| e.to_string())?;
    }
    Ok(())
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
}
