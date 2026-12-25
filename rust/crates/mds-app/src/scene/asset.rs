//! PMM の読み込みで使うファイルの探索。旧版が作業ディレクトリを変更する箇所は
//! 実行ファイルの親を明示し、ほかのウィンドウや並行読み込みの基準を変えない。

use mds_formats::path::{is_file, resolve_ci, resolve_path_ci, search, unrecorded};
use std::path::{Component, Path, PathBuf};

/// PMM 内の文字列を変えず、モデル・アクセサリ・背景・音声が実際にある場所を返す。
pub fn resolve(project: &Path, stored: &str) -> PathBuf {
    let exe = std::env::current_exe().ok();
    locate(
        project,
        stored,
        exe.as_deref().and_then(Path::parent),
        false,
    )
}

/// 旧診断では実行ファイルの隣から読めた相対名が FX の名前と列挙順にも使われる。
pub(crate) fn effect_source(project: &Path, stored: &str, diagnostic: Option<&Path>) -> PathBuf {
    if let Some(app) = diagnostic {
        return locate(project, stored, Some(app), true);
    }
    let path = resolve(project, stored);
    std::path::absolute(&path).unwrap_or(path)
}

fn direct(base: &Path, stored: &str) -> Option<PathBuf> {
    let native = stored.replace('\\', std::path::MAIN_SEPARATOR_STR);
    let paths = [base.join(stored), base.join(native)];
    if paths[1].is_absolute() && !paths[0].is_absolute() {
        // Unix で `\tmp\...` を起動ディレクトリ内の一つのファイル名として探さない。
        return resolve_path_ci(&paths[1]);
    }
    // `\` のない名前では 2 つが同じになる。ないファイルを探す費用は、フォルダーの大きさで増える。
    let paths = &paths[usize::from(paths[0] == paths[1])..];
    let there = paths.iter().find(|p| is_file(p)).cloned();
    there.or_else(|| paths.iter().find_map(|p| resolve_path_ci(p)))
}

/// 実行ファイルの下を探す。読取りを断られても、ファイルがなければ記録に残さない。`..` などで
/// 外へ出る名前は、あっても残さない。外のファイルの有無が、PMM を書いた相手に伝わるため。
fn beside_program(app: &Path, stored: &str) -> Option<PathBuf> {
    unrecorded(|| direct(app, stored)).or_else(|| {
        let native = PathBuf::from(stored.replace('\\', std::path::MAIN_SEPARATOR_STR));
        let below = |part| matches!(part, Component::Normal(_) | Component::CurDir);
        let file = app.join(&native);
        let there = native.components().all(below) && file.is_file();
        (there && is_file(&file)).then_some(file)
    })
}

fn project_userfile(project: &Path, suffix: &str) -> Option<PathBuf> {
    // PathToProjectDir は PMM パスの最初の UserFile より前だけを残す。
    let dir = if project.as_os_str().is_empty() {
        Path::new(".")
    } else {
        project
    };
    let absolute = std::path::absolute(dir).ok()?;
    let (prefix, _) = absolute.to_str()?.split_once("UserFile")?;
    direct(Path::new(""), &format!("{prefix}{suffix}"))
}

fn locate(project: &Path, stored: &str, app: Option<&Path>, keep_relative: bool) -> PathBuf {
    let name = stored.rsplit(['\\', '/']).next().unwrap_or(stored);
    search(|| find(project, stored, app, keep_relative).or_else(|| resolve_ci(project, name)))
        .unwrap_or_else(|_| project.join(name))
}

fn find(project: &Path, stored: &str, app: Option<&Path>, keep_relative: bool) -> Option<PathBuf> {
    let suffix = stored.find("UserFile").map(|i| &stored[i..]);
    if let Some(suffix) = suffix {
        if let Some(file) = app
            .and_then(|root| beside_program(root, suffix))
            .or_else(|| project_userfile(project, suffix))
        {
            return Some(file);
        }
    }

    let native = stored.replace('\\', std::path::MAIN_SEPARATOR_STR);
    let absolute = Path::new(&native).is_absolute();
    let drive = stored.as_bytes().get(1) == Some(&b':');
    if absolute {
        if let Some(file) = direct(Path::new(""), stored) {
            return Some(file);
        }
    } else if !drive {
        if let Some(file) = app.and_then(|root| beside_program(root, stored)) {
            return Some(if keep_relative { stored.into() } else { file });
        }
    }

    let name = stored.rsplit(['\\', '/']).next().unwrap_or(stored);
    if let Some(app) = app.filter(|_| stored.contains('\\')) {
        let folder = match name.rsplit_once('.').map(|(_, ext)| ext) {
            Some("pmd" | "PMD") => Some("Model"),
            Some("wav" | "WAV") => Some("Wave"),
            Some("vac" | "VAC") => Some("Accessory"),
            _ => None,
        };
        if let Some(file) = folder.and_then(|d| beside_program(&app.join("UserFile").join(d), name))
        {
            return Some(file);
        }
    }

    // 別の OS に移したプロジェクトは PMM からの相対名と同じファイル名でも開ける。
    if let Some(file) = suffix.and_then(|name| direct(project, name)) {
        return Some(file);
    }
    if !absolute && !drive {
        return direct(project, stored);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use mds_formats::path::Access;
    use std::fs;

    fn put(root: &Path, name: &str) -> PathBuf {
        let file = root.join(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, b"asset").unwrap();
        file
    }

    #[test]
    fn userfile_prefers_the_app_then_a_shared_userfile_tree_then_the_original() {
        let dir = std::env::temp_dir().join(format!("mds-userfile-{}", std::process::id()));
        let app = dir.join("app");
        let project = dir.join("project");
        let name = "UserFile/Model/A.pmx";
        let original = put(&dir.join("old"), name);
        let stored = original.to_str().unwrap();
        let a = put(&app, name);
        let b = put(&project, name);
        let nested = project.join("UserFile/Project");
        fs::create_dir_all(&nested).unwrap();
        assert_eq!(locate(&project, stored, Some(&app), true), a);
        assert_eq!(locate(&nested, stored, Some(&app), true), a);
        fs::remove_file(a).unwrap();
        assert_eq!(locate(&nested, stored, Some(&app), false), b);
        assert_eq!(
            locate(&project.join("userfile/Project"), stored, Some(&app), false),
            original
        );
        assert_eq!(locate(&project, stored, Some(&app), false), original);
        fs::remove_file(&original).unwrap();
        assert_eq!(locate(&project, stored, Some(&app), false), b);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn legacy_folders_are_selected_by_extension_and_portable_paths_keep_their_subfolders() {
        let dir = std::env::temp_dir().join(format!("mds-legacy-{}", std::process::id()));
        let app = dir.join("app");
        let project = dir.join("project");
        let find = |name: &str| locate(&project, name, Some(&app), false);
        for (folder, name) in [
            ("Model", "a.pmd"),
            ("Wave", "a.WAV"),
            ("Accessory", "a.vac"),
        ] {
            let full = put(&app.join("UserFile").join(folder), name);
            put(&project, name);
            assert_eq!(find(&format!(r"C:\Old\{name}")), full);
        }
        let portable = put(&project, "sub/chain.pmx");
        let plain = put(&project, "chain.pmx");
        put(&app, "UserFile/Model/chain.pmx");
        assert_eq!(find(r"sub\chain.pmx"), portable);
        assert_eq!(find(r"C:\Old\chain.pmx"), plain);
        let local = put(&app, "sub/chain.pmx");
        assert_eq!(find(r"sub\chain.pmx"), local);
        assert_eq!(
            effect_source(&project, r"sub\chain.pmx", Some(&app)),
            Path::new(r"sub\chain.pmx")
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_refusal_beside_the_program_counts_only_for_a_file_below_it() {
        let dir = std::env::temp_dir().join(format!("mds-beside-{}", std::process::id()));
        let (app, project) = (dir.join("home/app"), dir.join("project"));
        fs::create_dir_all(&app).unwrap();
        fs::create_dir_all(&project).unwrap();
        let access = Access::within([&project]).unwrap();
        let refused = |name: &str| -> Vec<PathBuf> {
            let find = || locate(&project, name, Some(&app), false);
            assert!(!access.enter(find).exists());
            let refused = access.take_refused().into_iter();
            refused.map(|r| r.path).collect()
        };
        assert!(refused(r"sub\a.pmd").is_empty());
        let sub = put(&app, "sub/a.pmd");
        assert_eq!(refused(r"sub\a.pmd"), [sub]);
        let model = put(&app, "UserFile/Model/b.pmd");
        assert_eq!(refused(r"C:\Old\b.pmd"), [model]);
        // Above the program, whether there is a file or not, only the one beside the project counts.
        let beside = [dir.join("c.pmd")];
        assert_eq!(refused(r"..\c.pmd"), beside);
        put(&dir, "home/c.pmd");
        assert_eq!(refused(r"..\c.pmd"), beside);
        fs::remove_dir_all(dir).unwrap();
    }

    /// `\` を含む名前では、その名前そのもののファイル、フォルダーの中のファイルの順に探す。
    #[cfg(target_os = "linux")]
    #[test]
    fn a_name_is_looked_for_as_it_is_and_then_as_a_path() {
        let dir = std::env::temp_dir().join(format!("mds-direct-{}", std::process::id()));
        let whole = put(&dir, r"Sub\a.pmd");
        let below = put(&dir, "Sub/a.pmd");
        let plain = put(&dir, "B.pmd");
        assert_eq!(direct(&dir, r"Sub\a.pmd"), Some(whole.clone()));
        fs::remove_file(whole).unwrap();
        for (stored, there) in [
            (r"Sub\a.pmd", Some(&below)),
            (r"sub\A.pmd", Some(&below)),
            ("sub/A.pmd", Some(&below)),
            ("B.pmd", Some(&plain)),
            ("b.PMD", Some(&plain)),
            ("none.pmd", None),
        ] {
            assert_eq!(direct(&dir, stored).as_ref(), there, "{stored}");
        }
        fs::remove_dir_all(dir).unwrap();
    }
}
