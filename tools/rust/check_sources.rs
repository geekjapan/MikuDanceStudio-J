use std::process::{Command, ExitCode};

fn legacy(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    if name.ends_with(".C") || name.ends_with(".H") {
        return true;
    }
    let lower = name.to_ascii_lowercase();
    let file = lower.strip_suffix(".in").unwrap_or(&lower);
    matches!(
        file,
        "cmakelists.txt" | "conanfile.py" | "conanfile.txt" | "conan.lock"
    ) || matches!(
        file.rsplit_once('.').map(|(_, suffix)| suffix),
        Some(
            "cpp"
                | "cxx"
                | "cc"
                | "c++"
                | "hpp"
                | "hxx"
                | "hh"
                | "h++"
                | "inc"
                | "ipp"
                | "inl"
                | "ixx"
                | "tpp"
                | "cmake"
        )
    )
}

fn main() -> Result<ExitCode, Box<dyn std::error::Error>> {
    let files = Command::new("git")
        .args(["ls-files", "-z", "--full-name", "--", ":/"])
        .output()?;
    if !files.status.success() || files.stdout.is_empty() {
        return Err("Git の管理対象を読み取れません".into());
    }
    let mut status = ExitCode::SUCCESS;
    for path in std::str::from_utf8(&files.stdout)?.split_terminator('\0') {
        if legacy(path) {
            eprintln!("旧 C++ ソースまたはビルド設定が残っています {path:?}");
            status = ExitCode::FAILURE;
        }
    }
    Ok(status)
}

#[test]
fn detects_old_sources_and_templates() {
    for path in [
        "a.C",
        "app/main.CPP",
        "x/y.cc",
        "x.hpp.in",
        "a.inc",
        "CMakeLists.txt",
        "cmake/a.cmake",
        "lib/conanfile.py",
    ] {
        assert!(legacy(path), "{path}");
    }
    for path in ["driver.c", "shim/api.h", "a.cpp.md", "a.rs", "Cargo.toml"] {
        assert!(!legacy(path), "{path}");
    }
}
