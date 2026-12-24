//! `tools/agent_eval` の判定器。保存された PMM だけを条件式で調べ、モデルの申告は読まない。
//!
//! `agent_judge <課題> <配った素材のフォルダー> <作業したフォルダー>`。条件ごとに 1 行を書き、
//! 1 つでも満たさなければ終了コード 1、課題か素材が違えば 2 で終わる。

use mds_formats::pmm::{Model, Pmm};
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
        _ => Err(format!("課題 {task} はありません")),
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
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
    use mds_formats::pmm::Tail;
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
}
