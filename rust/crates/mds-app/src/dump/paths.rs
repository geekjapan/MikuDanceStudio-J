//! PrepareTraceRequest と同じく、絶対パスを UTF-16 のコード単位で数える。
use std::path::{absolute, Component, Path, PathBuf};

const INPUT_LIMIT: usize = 256;
const OUTPUT_LIMIT: usize = 4 * 260;

pub(super) enum Output {
    Report,
    Images,
    Meshes,
}

fn full(path: &Path) -> Result<PathBuf, String> {
    let absolute = absolute(path).map_err(|e| format!("{}: {e}", path.display()))?;
    // GetFullPathNameW はファイルの有無やシンボリックリンクを調べずに .. を取り除く。
    let mut full = PathBuf::new();
    for part in absolute.components() {
        if part == Component::ParentDir {
            full.pop();
        } else {
            full.push(part);
        }
    }
    Ok(full)
}

fn wide_len(p: &Path) -> usize {
    p.to_string_lossy().encode_utf16().count()
}

pub(super) fn input(name: &Path) -> Result<PathBuf, String> {
    let path = full(name)?;
    if wide_len(&path) >= INPUT_LIMIT {
        return Err(format!("input path too long: {}", path.display()));
    }
    if !path.is_file() {
        return Err(format!("invalid input file: {}", path.display()));
    }
    Ok(path)
}

pub(super) fn mesh_name(out: &Path, file: &Path) -> Result<PathBuf, String> {
    let name = file.file_name().ok_or("missing mesh file name")?;
    if wide_len(out) + wide_len(Path::new(name)) + 10 >= OUTPUT_LIMIT {
        return Err("mesh dump output path too long".into());
    }
    let mut target = name.to_owned();
    target.push(".txt");
    Ok(out.join(target))
}

fn check_length(pmm: &Path, out: &Path, kind: &Output) -> Result<(), String> {
    // 画像と効果のログには PMM 名、フレーム番号、拡張子を含める。全モードで .tmp を予約。
    let image_name = if matches!(kind, Output::Images) {
        wide_len(pmm) + 20
    } else {
        0
    };
    if wide_len(out) + 4 + image_name >= OUTPUT_LIMIT {
        return Err(format!("output path too long: {}", out.display()));
    }
    Ok(())
}

pub(super) fn prepare(pmm: &Path, out: &Path, kind: Output) -> Result<(PathBuf, PathBuf), String> {
    let pmm = input(pmm)?;
    let out = full(out)?;
    check_length(&pmm, &out, &kind)?;
    if matches!(kind, Output::Report) {
        if pmm
            .to_string_lossy()
            .eq_ignore_ascii_case(&out.to_string_lossy())
            || out
                .canonicalize()
                .is_ok_and(|target| pmm.canonicalize().is_ok_and(|source| target == source))
        {
            return Err("input PMM and output report are the same file".into());
        }
    } else if !out.is_dir() {
        return Err(format!(
            "{}: expected an existing output directory",
            out.display()
        ));
    }
    Ok((pmm, out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_utf16_and_reserves_the_full_output_suffix() {
        let pmm = Path::new("星🌟.pmm");
        assert_eq!(wide_len(pmm), 7);
        for (kind, limit) in [(Output::Report, 1036), (Output::Images, 1009)] {
            let path = |n: usize| PathBuf::from(format!("{}🌟", "a".repeat(n - 2)));
            assert!(check_length(pmm, &path(limit - 1), &kind).is_ok());
            assert!(check_length(pmm, &path(limit), &kind).is_err());
        }
        let file = Path::new("星🌟.x");
        assert!(mesh_name(Path::new(&"a".repeat(1024)), file).is_ok());
        assert!(mesh_name(Path::new(&"a".repeat(1025)), file).is_err());
    }
}
