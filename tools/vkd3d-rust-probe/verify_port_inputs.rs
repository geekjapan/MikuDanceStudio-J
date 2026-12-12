//! Linux GNU / Rust 1.95 の release ビルド直後に、配布クレートの入力を検証する。
//! 引数はクレートのルートと、新規に作成した専用の CARGO_TARGET_DIR。
//! Cargo の集約記録と rustc の各規則を独立に照合する。レジストリ由来の
//! クレートは Cargo.lock と cargo build --locked による検証の範囲とする。
use std::collections::BTreeSet;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
type Names = BTreeSet<String>;

// 配布物と同時に一覧を書き換えても通らないよう、検証器側で固定する。
const MANIFEST: &str = "4f9b9ba77f0db5d4d3d2acd09c13dca0e9676faf015cfa0cd155ace2d04d54d8";

fn read(path: &Path) -> Result<Vec<u8>> {
    if !path.symlink_metadata()?.is_file() {
        return Err(format!("通常ファイルではありません: {}", path.display()).into());
    }
    Ok(fs::read(path)?)
}

fn directory(path: &Path) -> Result<PathBuf> {
    if !path.symlink_metadata()?.is_dir() {
        return Err(format!("実ディレクトリではありません: {}", path.display()).into());
    }
    Ok(path.canonicalize()?)
}

fn inventory(root: &Path, dir: &Path, files: &mut Names) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let kind = entry.file_type()?;
        if kind.is_dir() {
            // 利用者の通常の Cargo 出力は今回の専用ビルドに含めない。
            if path != root.join("target") {
                inventory(root, &path, files)?;
            }
        } else if kind.is_file() {
            files.insert(
                path.strip_prefix(root)?
                    .to_str()
                    .ok_or("非 UTF-8 パス")?
                    .into(),
            );
        } else {
            return Err(format!(
                "配布物にリンクまたは特殊ファイルがあります: {}",
                path.display()
            )
            .into());
        }
    }
    Ok(())
}

fn compare(label: &str, actual: &Names, expected: &Names) -> Result<()> {
    if actual != expected {
        return Err(format!(
            "{label} の欠落 {:?}、想定外 {:?}",
            expected.difference(actual),
            actual.difference(expected)
        )
        .into());
    }
    Ok(())
}

fn verify_sources(root: &Path) -> Result<Names> {
    let data = read(&root.join("SOURCE-SHA256SUMS"))?;
    if sha256(&data) != MANIFEST {
        return Err("配布ファイル一覧の SHA-256 が異なります".into());
    }
    let mut files = Names::new();
    inventory(root, root, &mut files)?;
    files.remove("SOURCE-SHA256SUMS");
    let mut expected = Names::new();
    for line in std::str::from_utf8(&data)?.lines() {
        let (digest, name) = line.split_once("  ").ok_or("不正なファイル一覧")?;
        if !expected.insert(name.to_string()) || sha256(&read(&root.join(name))?) != digest {
            return Err(format!("配布入力の重複または改変: {name}").into());
        }
    }
    compare("配布物", &files, &expected)?;
    expected.retain(|s| s.ends_with(".rs"));
    if expected.len() != 28 || expected.iter().filter(|s| s.starts_with("src/")).count() != 24 {
        return Err("配布単位数が異なります".into());
    }
    Ok(expected)
}

// 1.95 の規則は単一行。配布物の相対名に空白はない。Cargo はルート中の
// 空白をバックスラッシュでエスケープする。重複、追加規則、継続行も拒否する。
fn check_rule(line: &str, target: &Path, root: Option<&Path>, expected: &Names) -> Result<()> {
    let prefix = format!("{}: ", target.display());
    let rhs = line
        .strip_prefix(&prefix)
        .ok_or_else(|| format!("依存先が異なります: {prefix}"))?;
    let base = root
        .map(|p| format!("{}/", p.display()).replace(' ', "\\ "))
        .unwrap_or_default();
    let mut seen = Names::new();
    let mut rest = rhs;
    loop {
        let relative = rest.strip_prefix(&base).ok_or("依存元ルートが異なります")?;
        let (name, tail) = relative.split_once(' ').unwrap_or((relative, ""));
        if !seen.insert(name.to_string()) || name.is_empty() || relative.ends_with(' ') {
            return Err(format!("重複または空の依存元: {name}").into());
        }
        if tail.is_empty() {
            break;
        }
        rest = tail;
    }
    compare(&prefix, &seen, expected)
}

fn verify_crate(deps: &Path, name: &str, outputs: &[&str], expected: &Names) -> Result<PathBuf> {
    let prefix = format!("{name}-");
    let mut records = Vec::new();
    for entry in fs::read_dir(deps)? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "d")
            && path
                .file_name()
                .and_then(|s| s.to_str())
                .is_some_and(|s| s.starts_with(&prefix))
        {
            records.push(path);
        }
    }
    let [record] = records.as_slice() else {
        return Err(format!("{name} の rustc 依存記録が一意に決まりません").into());
    };
    let stem = record
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or("不正な依存記録名")?;
    let id = &stem[prefix.len()..];
    if id.len() != 16 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("不正なクレート識別子".into());
    }
    let data = String::from_utf8(read(record)?)?;
    let mut lines = data.lines();
    let library = deps.join(format!("lib{stem}"));
    let mut targets = vec![record.clone()];
    targets.extend(outputs.iter().map(|ext| library.with_extension(ext)));
    for target in &targets {
        if !target.symlink_metadata()?.is_file() {
            return Err(format!("不正な成果物: {}", target.display()).into());
        }
        check_rule(
            lines.next().ok_or("rustc 規則がありません")?,
            target,
            None,
            expected,
        )?;
        if lines.next() != Some("") {
            return Err("rustc 規則の区切りが異なります".into());
        }
    }
    let mut phony = Names::new();
    for line in lines {
        let input = line.strip_suffix(':').ok_or("不明な rustc 規則")?;
        if !phony.insert(input.to_string()) {
            return Err("rustc 入力規則の重複".into());
        }
    }
    compare(name, &phony, expected)?;
    Ok(library)
}

fn verify(root: &Path, target: &Path) -> Result<()> {
    let root = directory(root)?;
    let release = directory(&directory(target)?.join("release"))?;
    let deps = directory(&release.join("deps"))?;
    let mut sources = verify_sources(&root)?;
    let archive = release.join("libvkd3d_shader.a");
    let cargo = String::from_utf8(read(&archive.with_extension("d"))?)?;
    check_rule(
        cargo
            .strip_suffix('\n')
            .ok_or("Cargo 規則が途中で終了しています")?,
        &archive,
        Some(&root),
        &sources,
    )?;
    for (name, outputs) in [
        ("c2rust-bitfields", &["rlib", "rmeta"][..]),
        ("c2rust-bitfields-derive", &["so"][..]),
    ] {
        let source = format!("vendor/{name}/src/lib.rs");
        if !sources.remove(&source) {
            return Err(format!("同梱入力がありません: {source}").into());
        }
        verify_crate(
            &deps,
            &name.replace('-', "_"),
            outputs,
            &Names::from([source]),
        )?;
    }
    let lib = verify_crate(&deps, "vkd3d_shader", &["a"], &sources)?.with_extension("a");
    let bytes = read(&archive)?;
    if !bytes.starts_with(b"!<arch>\n") || bytes != read(&lib)? {
        return Err("Cargo と rustc の静的ライブラリが一致しません".into());
    }
    println!(
        "24単位、補助2件、同梱2件の依存を確認。manifest={MANIFEST} archive={}",
        sha256(&bytes)
    );
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [root, target] = args.as_slice() else {
        return Err("使い方: verify_port_inputs <クレート> <CARGO_TARGET_DIR>".into());
    };
    verify(Path::new(root), Path::new(target))
}

// 単体の rustc で実行するため、外部コマンドや配布対象の依存を使わずに
// FIPS 180-4 §6.2 の SHA-256 を計算する。
fn sha256(bytes: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0xfc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x6ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut hash: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut padded = bytes.to_vec();
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&((bytes.len() as u64) * 8).to_be_bytes());
    for chunk in padded.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (word, src) in w.iter_mut().zip(chunk.chunks_exact(4)) {
            *word = u32::from_be_bytes(src.try_into().unwrap());
        }
        for i in 16..64 {
            let x = w[i - 15];
            let y = w[i - 2];
            let s0 = x.rotate_right(7) ^ x.rotate_right(18) ^ (x >> 3);
            let s1 = y.rotate_right(17) ^ y.rotate_right(19) ^ (y >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut state = hash;
        for (constant, word) in K.into_iter().zip(w) {
            let [a, b, c, d, e, f, g, h] = state;
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let t1 = h
                .wrapping_add(s1)
                .wrapping_add((e & f) ^ (!e & g))
                .wrapping_add(constant)
                .wrapping_add(word);
            let t2 = s0.wrapping_add((a & b) ^ (a & c) ^ (b & c));
            state = [t1.wrapping_add(t2), a, b, c, d.wrapping_add(t1), e, f, g];
        }
        for (value, extra) in hash.iter_mut().zip(state) {
            *value = value.wrapping_add(extra);
        }
    }
    hash.iter().map(|v| format!("{v:08x}")).collect()
}

#[test]
fn digest_vectors() {
    assert_eq!(
        sha256(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256(&vec![b'a'; 1_000_000]),
        "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
    );
}

#[test]
fn exact_dependency_set() {
    let target = Path::new("lib.a");
    let names = Names::from(["a.rs".into(), "b.rs".into()]);
    assert!(check_rule("lib.a: b.rs a.rs", target, None, &names).is_ok());
    for rule in [
        "lib.a: a.rs",
        "lib.a: b.rs b.rs a.rs",
        "lib.a: a.rs b.rs c.rs",
        "lib.a: a.rs b.rs\nx:",
        "other.a: a.rs b.rs",
        "lib.a: a.rs ../b.rs",
    ] {
        assert!(check_rule(rule, target, None, &names).is_err(), "{rule}");
    }
}

#[test]
fn aggregate_binds_source_root() {
    let root = Some(Path::new("/tmp/a b"));
    let target = Path::new("lib.a");
    let names = Names::from(["lib.rs".into()]);
    assert!(check_rule(r"lib.a: /tmp/a\ b/lib.rs", target, root, &names).is_ok());
    assert!(check_rule(r"lib.a: /tmp/c/lib.rs", target, root, &names).is_err());
}
