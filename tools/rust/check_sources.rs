use std::process::{Command, ExitCode};

fn legacy(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let stem = name
        .rsplit_once('.')
        .filter(|(_, ext)| ext.eq_ignore_ascii_case("in"))
        .map_or(name, |(stem, _)| stem);
    if stem.ends_with(".C") || stem.ends_with(".H") {
        return true;
    }
    let lower = stem.to_ascii_lowercase();
    let file = lower.as_str();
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
                | "cppm"
                | "cxxm"
                | "ccm"
                | "c++m"
                | "mm"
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
        "generated/scene.C.in",
        "generated/scene.H.IN",
        "bindings/view.mm",
        "math.cppm",
        "a.cxxm.in",
        "x.ccm",
        "y.c++m",
        "x/y.cc",
        "x.hpp.in",
        "a.inc",
        "CMakeLists.txt",
        "cmake/a.cmake",
        "lib/conanfile.py",
    ] {
        assert!(legacy(path), "{path}");
    }
    for path in [
        "driver.c",
        "driver.c.in",
        "shim/api.h",
        "shim/api.h.in",
        "a.cpp.md",
        "a.rs",
        "Cargo.toml",
    ] {
        assert!(!legacy(path), "{path}");
    }
}
