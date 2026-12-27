//! 製品の --mds-script を起動し、Windows 版が保存したファイルと manifest を照合する。
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};

#[path = "script_cli/commands.rs"]
mod commands;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/rust")
}

fn entries(dir: &Path) -> Vec<PathBuf> {
    let mut paths: Vec<_> = dir.read_dir().unwrap().map(|e| e.unwrap().path()).collect();
    paths.sort();
    paths
}

fn stage(dir: &Path, suite: &str) -> PathBuf {
    let root = fixtures();
    let mut sources = vec![root.clone(), root.join("script/inputs")];
    let extra = root.join(suite).join("inputs");
    if extra.is_dir() && suite != "script" {
        sources.push(extra);
    }
    match suite {
        "script2/pmm1" => sources.push(root.join("pmm1")),
        "script3" => sources.push(root.join("vsq")),
        "script4" => sources.extend([
            root.join("script3/inputs"),
            root.join("../../../rust/crates/mds-media/tests/fixtures/bgmovie"),
        ]),
        _ => {}
    }
    fs::create_dir_all(dir.join("Data")).unwrap();
    // 保存済みの messages.tsv は日本語版で採取した。
    fs::write(
        dir.join("Data/mmconfig.ini"),
        b"0\n0\n2560\n1410\n0\n640\n360\n250\n0\n",
    )
    .unwrap();
    for source in sources {
        for p in entries(&source) {
            if p.extension().and_then(|n| n.to_str()).is_some_and(|e| {
                matches!(
                    e,
                    "pmd"
                        | "pmx"
                        | "pmm"
                        | "vmd"
                        | "vpd"
                        | "x"
                        | "wav"
                        | "png"
                        | "bmp"
                        | "vsq"
                        | "vac"
                        | "avi"
                )
            }) {
                fs::copy(&p, dir.join(p.file_name().unwrap())).unwrap();
            }
        }
    }
    let image = Path::new(env!("CARGO_BIN_EXE_mds-app"));
    let exe = dir.join(image.file_name().unwrap());
    fs::hard_link(image, &exe)
        .or_else(|_| fs::copy(image, &exe).map(|_| ()))
        .unwrap();
    exe
}

fn launch(exe: &Path, script: &Path, out: &Path, cwd: &Path) -> std::process::Output {
    let mut command = Command::new(exe);
    command
        .args(["--mds-script".as_ref(), script.as_os_str(), out.as_os_str()])
        .current_dir(cwd);
    // 別ボリュームへのコピー中に他の試験が子プロセスを起動すると、書込用の
    // 記述子が exec まで残る。実行を開始できなかった場合だけ短時間待つ。
    for delay in [1, 2, 4, 8, 16, 32] {
        match command.output() {
            Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                std::thread::sleep(std::time::Duration::from_millis(delay));
            }
            result => return result.unwrap(),
        }
    }
    command.output().unwrap()
}

fn invoke(exe: &Path, script: &Path, out: &Path) -> std::process::Output {
    // スクリプト内の相対入力はプロセスの作業ディレクトリに依存しない。
    launch(exe, script, out, out)
}

fn assert_refused(status: ExitStatus, commands: &str, stderr: &str) {
    assert_eq!(status.code(), Some(1), "{commands}: {status}: {stderr}");
}

#[cfg(unix)]
#[test]
#[should_panic(expected = "signal: 15")]
fn refused_script_reports_the_signal() {
    use std::os::unix::process::ExitStatusExt;
    assert_refused(ExitStatus::from_raw(15), "stop", "");
}

fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

// EMM の絶対パスのうち、ホストごとに異なる exe の親ディレクトリだけを置換する。
// 元の改行・行順・パス末尾・各割り当てはすべて比較する。
fn normalize_emm(bytes: &[u8], input_dir: &Path, native: bool) -> Vec<u8> {
    let input = input_dir.to_str().unwrap().replace('/', "\\") + "\\";
    let mut out = Vec::new();
    for raw in bytes.split_inclusive(|&b| b == b'\n') {
        if let Some(eq) = raw.windows(3).position(|s| s == b" = ") {
            let value = &raw[eq + 3..];
            let prefix = if native {
                let marker = b"\\Release\\";
                value
                    .windows(marker.len())
                    .position(|p| p == marker)
                    .map(|n| n + marker.len())
            } else {
                let path: Vec<_> = value
                    .iter()
                    .map(|&b| if b == b'/' { b'\\' } else { b })
                    .collect();
                path.starts_with(input.as_bytes()).then_some(input.len())
            };
            if let Some(prefix) = prefix {
                out.extend_from_slice(&raw[..eq + 3]);
                out.extend_from_slice(b"<exe>/");
                out.extend_from_slice(&value[prefix..]);
                continue;
            }
        }
        out.extend_from_slice(raw);
    }
    out
}

fn check(out: &Path, expected: &Path, input_dir: &Path) {
    let names = |dir: &Path| -> BTreeSet<_> {
        entries(dir)
            .into_iter()
            .map(|p| p.file_name().unwrap().to_owned())
            .collect()
    };
    assert_eq!(names(out), names(expected), "{}", expected.display());
    let rows = |dir: &Path| fs::read_to_string(dir.join("manifest.tsv")).unwrap();
    let mut manifest = String::from("step\tfile\tsha256\n");
    for line in rows(expected).lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let [step, name, reference_hash] = fields.as_slice() else {
            panic!("{line}")
        };
        let wanted = fs::read(expected.join(name)).unwrap();
        let got = fs::read(out.join(name)).unwrap();
        assert_eq!(hash(&wanted), *reference_hash);
        let is_emm = name.ends_with(".emm");
        let (left, right) = if is_emm {
            (
                normalize_emm(&wanted, input_dir, true),
                normalize_emm(&got, input_dir, false),
            )
        } else {
            (wanted, got.clone())
        };
        assert!(
            left == right,
            "{} / {name} の最初の相違位置 {:?}, {} / {} bytes",
            expected.display(),
            left.iter().zip(&right).position(|(x, y)| x != y),
            left.len(),
            right.len()
        );
        manifest.push_str(&format!("{step}\t{name}\t{}\n", hash(&got)));
    }
    assert_eq!(rows(out), manifest, "{}", expected.display());
    if expected.join("messages.tsv").is_file() {
        assert_eq!(
            fs::read(out.join("messages.tsv")).unwrap(),
            fs::read(expected.join("messages.tsv")).unwrap(),
            "{}",
            expected.display()
        );
    }
}

#[test]
fn windows_script_outputs() {
    let root = std::env::temp_dir().join(format!("mds-script-cli-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let mut count = 0;
    for suite in [
        "script",
        "script2",
        "script3",
        "script4",
        "script2/pmm1",
        "physscen",
    ] {
        let work = root.join(suite.replace('/', "-"));
        let input = work.join("input");
        let exe = stage(&input, suite);
        let source = fixtures().join(suite);
        for script in entries(&source)
            .into_iter()
            .filter(|p| p.extension().is_some_and(|e| e == "txt"))
        {
            let name = script.file_stem().unwrap();
            let out = work.join(name);
            fs::create_dir(&out).unwrap();
            let result = invoke(&exe, &script, &out);
            assert!(
                result.status.success(),
                "{}: {}",
                script.display(),
                String::from_utf8_lossy(&result.stderr)
            );
            check(&out, &source.join("expected").join(name), &input);
            count += 1;
        }
    }
    assert_eq!(count, 54);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn invalid_script_has_no_side_effects_and_trace_survives_a_runtime_failure() {
    let dir = std::env::temp_dir().join(format!("mds-script-bad-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let exe = Path::new(env!("CARGO_BIN_EXE_mds-app"));
    let script = dir.join("input.txt");
    let out = dir.join("out");
    fs::create_dir(&out).unwrap();
    fs::write(&script, "save pmm early.pmm\nunknown op\n").unwrap();
    let result = invoke(exe, &script, &out);
    assert!(!result.status.success());
    assert!(entries(&out).is_empty());
    fs::write(&script, "trace partial.trace\nload model absent.pmx\n").unwrap();
    let result = invoke(exe, &script, &out);
    assert!(!result.status.success());
    assert_eq!(
        fs::read(out.join("partial.trace")).unwrap(),
        mds_pose::trace::HEADER.as_bytes()
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn reloads_saved_project_with_models_resolved_beside_the_executable() {
    let dir = std::env::temp_dir().join(format!("mds-script-reload-{}", std::process::id()));
    let exe = stage(&dir.join("input"), "script");
    let out = dir.join("out");
    fs::create_dir(&out).unwrap();
    let script = dir.join("load.txt");
    fs::write(
        &script,
        "load model chain8.pmx\nsave pmm source.pmm\nload pmm out/source.pmm\nsave pmm loaded.pmm",
    )
    .unwrap();
    let result = invoke(&exe, &script, &out);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    // x64 Release 67cdb8fe が同じスクリプトで保存した2つの PMM。
    let digest = "41d8061fd9d6435eca59e78cf9fea9620a99d20e10d1158fe79b011ab59b7f5a";
    for name in ["source.pmm", "loaded.pmm"] {
        assert_eq!(hash(&fs::read(out.join(name)).unwrap()), digest);
    }
    // 別のプロセスが前回の出力を開く場合も out/ は同じ場所を指す。
    fs::write(&script, "load pmm out/SOURCE.PMM\nsave pmm second.pmm").unwrap();
    assert!(invoke(&exe, &script, &out).status.success());
    assert_eq!(hash(&fs::read(out.join("second.pmm")).unwrap()), digest);
    // 0001 の欠損 PMD をファイル選択で指定し直した場合。上と同じ x64 Release で採取。
    let legacy = fixtures().join("pmm1");
    fs::copy(legacy.join("rig3.pmd"), exe.with_file_name("rig3.pmd")).unwrap();
    let mut data = fs::read(legacy.join("v1_rig.pmm")).unwrap();
    let i = data.windows(8).position(|p| p == b"rig3.pmd").unwrap();
    data[i..i + 8].copy_from_slice(b"lost.pmd");
    fs::write(exe.with_file_name("missing.pmm"), data).unwrap();
    fs::write(
        &script,
        "answer file .\\rig3.pmd\nload pmm missing.pmm\nsave pmm fixed.pmm",
    )
    .unwrap();
    let result = invoke(&exe, &script, &out);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        hash(&fs::read(out.join("fixed.pmm")).unwrap()),
        "fc19df716410bb5c334ce1a73ae151630f042de70b98b6136ad9f4971f411295"
    );
    assert_eq!(
        hash(&fs::read(out.join("messages.tsv")).unwrap()),
        "7edd11b62378639e3f3e53ed5aeabbd5411ea924acc6b17e8e2756d819825929"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn script_drag_uses_the_hidden_window_coordinates() {
    let input = fixtures().join("camera-drag");
    let dir = std::env::temp_dir().join(format!("mds-script-bounds-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let result = invoke(
        Path::new(env!("CARGO_BIN_EXE_mds-app")),
        &input.join("bounds.txt"),
        &dir,
    );
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let mut checked = 0;
    for line in fs::read_to_string(input.join("bounds.sha256"))
        .unwrap()
        .lines()
    {
        let (digest, file) = line.split_once("  ").unwrap();
        assert_eq!(hash(&fs::read(dir.join(file)).unwrap()), digest, "{file}");
        checked += 1;
    }
    assert_eq!(checked, 12);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn script_controls_follow_the_active_panel() {
    let dir = std::env::temp_dir().join(format!("mds-script-controls-{}", std::process::id()));
    let exe = stage(&dir.join("input"), "script");
    let script = dir.join("input.txt");
    let out = dir.join("out");
    fs::create_dir(&out).unwrap();
    // 旧 Windows 版で同じ操作をしたときの PMM。ボーンとカメラは座標欄を共用する。
    let empty = "6ef6a1e3963ce966f528d60ee5b7184d383a46aecba8c7484c52ccb0918c78db";
    let model = "41d8061fd9d6435eca59e78cf9fea9620a99d20e10d1158fe79b011ab59b7f5a";
    let bone = "2324d75e275c305acb6cd41cfa200a6bd2fa959368b3a6fa9c3fc9fd452f2e9e";
    for (commands, digest) in [
        ("register bone", empty),
        // 500 は Model() を通らず、カメラモードに切り替えても残るスロットを使う。
        ("load model chain8.pmx\nselect camera\nregister bone", "1ef2622bf22b5aea4536d9659bbbee23d56271a09549bdd5a5b2e5c8c54d09d7"),
        ("register accessory", empty),
        // StopPlayback の直後は空のクリップボードでも 250 のメニューは有効。
        ("play 0 120\nstop\npaste different", "0c9ae40670cca8bad60d378974edfba60b5ba1d3eb5124c156f274f566f27288"),
        ("load model chain8.pmx\nplay 0 120\nstop\npaste different", "d60ee0398a3a98372b2de864025230449de8786389166334632ed2ad2220a590"),
        ("load model chain8.pmx\ncamera distance 23", model),
        ("load model chain8.pmx\nframe 10\nselect bone センター\ncamera position 1 2 3\ncamera rotation 10 20 30\nregister bone", bone),
        ("load model chain8.pmx\nframe 10\nselect bone センター\nbone position 1 2 3\nbone rotation 10 20 30\nregister bone", bone),
    ] {
        fs::write(&script, format!("{commands}\nsave pmm got.pmm\n")).unwrap();
        let result = invoke(&exe, &script, &out);
        assert!(result.status.success(), "{commands}: {}", String::from_utf8_lossy(&result.stderr));
        assert_eq!(hash(&fs::read(out.join("got.pmm")).unwrap()), digest, "{commands}");
        fs::remove_file(out.join("got.pmm")).unwrap();
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn disabled_controls_and_oversized_dialog_inputs_stop_before_saving() {
    let dir = std::env::temp_dir().join(format!("mds-script-dialogs-{}", std::process::id()));
    let exe = stage(&dir.join("input"), "script");
    let script = dir.join("input.txt");
    let out = dir.join("out");
    fs::create_dir(&out).unwrap();
    for (commands, message) in [
        ("save vmd empty.vmd", "モーションデータ保存"),
        (
            "select all gravity\nsave vmd empty.vmd",
            "モーションデータ保存",
        ),
        (
            "load model chain8.pmx\nsave vmd empty.vmd",
            "モーションデータ保存",
        ),
        (
            "load model chain8.pmd\nsave vmd empty.vmd",
            "モーションデータ保存",
        ),
        (
            "accessory order open\ndialog cancel",
            "menu item 249 is disabled",
        ),
        (
            "model draw order open\ndialog cancel",
            "menu item 288 is disabled",
        ),
        (
            "model calc order open\ndialog cancel",
            "menu item 289 is disabled",
        ),
        (
            "load model chain8.pmx\ndrop camera3.pmm",
            "保存していない変更点",
        ),
        ("load model morph4.pmx\ndrop swing600.vmd", "chain8"),
        ("paste", "control 421 is disabled"),
        ("copy\npaste", "control 421 is disabled"),
        ("paste reverse", "control 422 is disabled"),
        ("save pmd refused test.pmd", "the handler showed no box"),
        ("shadow mode 3", "the self-shadow mode is 0, 1, or 2"),
        ("shadow mode 01", "the self-shadow mode is 0, 1, or 2"),
        ("bias 1.234567 -2 0.25", "longer than 7 characters"),
        (
            "scale range 0 300 1.234567 on on on",
            "longer than 7 characters",
        ),
        (
            "multiply camera 1.234567 1 1 0 0.5 -2 1 10 1 0 1 -5 0.5 0 1 5",
            "longer than 7 characters",
        ),
        (
            &format!("save pmm {}.pmm", "a".repeat(240)),
            "the output path is longer than the handler's buffer",
        ),
    ] {
        fs::write(&script, format!("{commands}\nsave pmm got.pmm\n")).unwrap();
        let result = invoke(&exe, &script, &out);
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_refused(result.status, commands, &stderr);
        assert!(stderr.contains(message), "{commands}: {stderr}");
        assert!(entries(&out).is_empty(), "{commands}");
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn script_reports_missing_project_media_and_unreadable_wave_files() {
    let dir = std::env::temp_dir().join(format!("mds-script-media-{}", std::process::id()));
    let input = dir.join("input");
    let exe = stage(&input, "script4");
    let script = dir.join("input.txt");
    let out = dir.join("out");
    fs::create_dir(&out).unwrap();
    fs::write(input.join("invalid.wav"), b"this is not an MMD file!").unwrap();
    let check = |command: &str, message: &str| {
        fs::write(&script, format!("{command}\nsave pmm got.pmm\n")).unwrap();
        let result = invoke(&exe, &script, &out);
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_refused(result.status, command, &stderr);
        assert!(stderr.contains(message), "{command}: {stderr}");
        assert!(entries(&out).is_empty(), "{command}");
    };
    check("load wav invalid.wav", "WAVE(PCM)");
    for (source, file, label) in [
        (
            "script/expected/accessory/accessory.pmm",
            "tone.wav",
            "WAVE",
        ),
        (
            "script4/expected/background/loaded.pmm",
            "raw24_bottomup.avi",
            "AVI",
        ),
        ("script4/expected/background/loaded.pmm", "toonx.bmp", "BMP"),
    ] {
        let mut bytes = fs::read(fixtures().join(source)).unwrap();
        let pos = bytes
            .windows(file.len())
            .position(|s| s == file.as_bytes())
            .unwrap();
        bytes[pos] = b'Z';
        fs::write(input.join("missing.pmm"), bytes).unwrap();
        check("load pmm missing.pmm", label);
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn script_messages_follow_the_language_in_mmconfig() {
    let dir = std::env::temp_dir().join(format!("mds-script-language-{}", std::process::id()));
    let input = dir.join("input");
    let exe = stage(&input, "script");
    let out = dir.join("out");
    fs::create_dir(&out).unwrap();
    let script = dir.join("language.txt");
    fs::write(
        &script,
        "load model chain8.pmx\nsave pmd refused test.pmd\nsave pmm got.pmm",
    )
    .unwrap();
    for (language, text) in [
        (0, "拡張モデル保存\tPMXモデルは拡張モデル保存できません"),
        (
            1,
            "save enhanced model\tA PMX model cannot be saved as a PMD.",
        ),
    ] {
        // 先頭の数値に続くモデル名や作業フォルダは CP932 の場合がある。
        let mut config =
            format!("0\r\n0\r\n2560\r\n1410\r\n0\r\n640\r\n360\r\n250\r\n{language}\r\n")
                .into_bytes();
        config.extend_from_slice(&[0x83, 0x65]);
        fs::write(input.join("Data/mmconfig.ini"), config).unwrap();
        let result = invoke(&exe, &script, &out);
        assert!(result.status.success(), "{result:?}");
        assert_eq!(
            fs::read_to_string(out.join("messages.tsv")).unwrap(),
            format!("step\tcaption\ttext\n2\t{text}\n")
        );
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn script_uses_the_handler_and_copy_paths_for_a_repeated_vsq_extension() {
    let dir = std::env::temp_dir().join(format!("mds-script-vsq-path-{}", std::process::id()));
    let input = dir.join("input");
    let exe = stage(&input, "script3");
    let out = dir.join("out");
    fs::create_dir(&out).unwrap();
    let script = dir.join("runner.txt");
    fs::copy(input.join("basic.vsq"), input.join("song.vsq.vsq")).unwrap();
    fs::write(
        &script,
        "load model lips.pmd\nload lip sync song.vsq.vsq\nsave pmm menu.pmm\n",
    )
    .unwrap();
    let result = invoke(&exe, &script, &out);
    assert!(result.status.success(), "{result:?}");
    let expected = fixtures().join("script3/expected/lipsync");
    assert_eq!(
        fs::read(input.join("song.txt.vsq")).unwrap(),
        fs::read(expected.join("basic.txt")).unwrap(),
    );
    assert!(!out.join("song.vsq.txt").exists());
    assert!(!out.join("song.txt.vsq").exists());
    assert_eq!(
        fs::read(out.join("menu.pmm")).unwrap(),
        fs::read(expected.join("menu.pmm")).unwrap(),
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn invalid_drops_report_the_original_dialog_without_a_host_path() {
    let dir = std::env::temp_dir().join(format!("mds-script-bad-drop-{}", std::process::id()));
    let input = dir.join("input");
    let exe = stage(&input, "script");
    let out = dir.join("out");
    fs::create_dir(&out).unwrap();
    let script = dir.join("drops.txt");
    for (ext, ja, en) in [
        ("pmx", "ファイル読込\tこのファイルはPloygon Movie Maker用モデルファイルではありません", "open file\tThis file is not for Ploygon Movie Maker !!"),
        ("pmm", "ファイル読込\tこのファイルはPolygon Movie Maker用ファイルではありません", "open file\tThis isn't the data for Polygon Movie Maker!"),
        ("x", "アクセサリ読込\t正しいｘファイルではありません", "load accessory\tThis is not x_file.\\n\\nIf Japanese font is included in the filename,please rewrite it in English font."),
        ("wav", "WAVE\tWAVE(PCM)ファイルではありません", "WAVE\tThis is not WAVE(PCM) file"),
        ("bmp", "BMPファイル読込\tBMPファイルを読み込めませんでした", "open BMP file\tCannot open BMP file"),
        ("avi", "AVIデータ読込\tAVIファイルが読み込めません", "open AVI file\tCannot open AVI file!!"),
        ("vmd", "モーションデータ読込\tこのファイルは Vocaloid Motion Data file ではありません", "load motion file\tThis is not Vocaloid Motion Data file !!"),
    ] {
        fs::write(input.join(format!("invalid.{ext}")), b"this is not an MMD file!").unwrap();
        fs::write(&script, format!("drop invalid.{ext}\nsave pmm got.pmm\n")).unwrap();
        for (language, message) in [(0,ja), (1,en)] {
            fs::write(input.join("Data/mmconfig.ini"), format!("0 0 2560 1410 0 640 360 250 {language}\n")).unwrap();
            let result = invoke(&exe, &script, &out);
            assert!(result.status.success(), "{ext} {result:?}");
            let log = out.join("messages.tsv");
            assert_eq!(fs::read_to_string(&log).unwrap(), format!("step\tcaption\ttext\n1\t{message}\n"), "{ext}");
            fs::remove_file(log).unwrap();
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn camera_mode_refuses_model_motion_at_the_menu_and_records_a_dropped_file() {
    let dir = std::env::temp_dir().join(format!("mds-script-motion-{}", std::process::id()));
    let exe = stage(&dir.join("input"), "script");
    let out = dir.join("out");
    fs::create_dir(&out).unwrap();
    let script = dir.join("motion.txt");
    let message = "このモーションデータには、カメラ・照明・セルフ影のデータは含まれません";
    fs::write(&script, "load vmd swing600.vmd\nsave pmm got.pmm").unwrap();
    let result = invoke(&exe, &script, &out);
    assert_eq!(result.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&result.stderr).contains(message));
    assert!(entries(&out).is_empty());
    fs::write(&script, "drop swing600.vmd\nsave pmm got.pmm").unwrap();
    let result = invoke(&exe, &script, &out);
    assert!(result.status.success(), "{result:?}");
    assert_eq!(
        fs::read_to_string(out.join("messages.tsv")).unwrap(),
        format!("step\tcaption\ttext\n1\tモーションデータ読込\t{message}\n")
    );
    assert_eq!(
        hash(&fs::read(out.join("got.pmm")).unwrap()),
        "6ef6a1e3963ce966f528d60ee5b7184d383a46aecba8c7484c52ccb0918c78db"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn output_aliases_use_windows_casing_and_keep_derived_logs_distinct() {
    let dir = std::env::temp_dir().join(format!("mds-script-alias-{}", std::process::id()));
    let exe = stage(&dir.join("input"), "script");
    let out = dir.join("out");
    fs::create_dir(&out).unwrap();
    let script = dir.join("outputs.txt");
    for commands in [
        "trace MANIFEST.tsv\nsave pmm got.pmm",
        "trace got.emm\npump 1 10\nsave pmm got.pmm",
        "save pmm got.pmm\ntrace GOT.Emm\n",
        "save vmd messages.TSV",
    ] {
        fs::write(&script, commands).unwrap();
        let result = invoke(&exe, &script, &out);
        assert_eq!(result.status.code(), Some(1), "{commands} {result:?}");
        assert!(entries(&out).is_empty(), "{commands}");
    }
    fs::write(&script, "save pmm GOT.PMM\nsave pmm got.pmm").unwrap();
    let result = invoke(&exe, &script, &out);
    assert!(result.status.success(), "{result:?}");
    let names: Vec<_> = entries(&out)
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["GOT.emm", "got.pmm", "manifest.tsv"]);
    let manifest = fs::read_to_string(out.join("manifest.tsv")).unwrap();
    let records: Vec<_> = manifest
        .lines()
        .skip(1)
        .map(|l| l.split('\t').nth(1).unwrap())
        .collect();
    assert_eq!(records, ["GOT.PMM", "GOT.emm", "got.pmm"]);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn trace_replaces_an_existing_name_without_truncating_other_files() {
    let dir = std::env::temp_dir().join(format!("mds-script-link-{}", std::process::id()));
    let exe = Path::new(env!("CARGO_BIN_EXE_mds-app"));
    let script = dir.join("input.txt");
    let out = dir.join("out");
    fs::create_dir_all(&out).unwrap();
    fs::write(&script, "trace result.txt\n").unwrap();
    fs::hard_link(&script, out.join("result.txt")).unwrap();
    let result = invoke(exe, &script, &out);
    assert!(result.status.success(), "{result:?}");
    assert_eq!(fs::read_to_string(script).unwrap(), "trace result.txt\n");
    assert_eq!(
        fs::read(out.join("result.txt")).unwrap(),
        mds_pose::trace::HEADER.as_bytes()
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_refused_lip_sync_preserves_the_input_and_its_neighbor() {
    let dir = std::env::temp_dir().join(format!("mds-script-vsq-keep-{}", std::process::id()));
    let input = dir.join("input");
    let exe = stage(&input, "script3");
    let script = dir.join("runner.txt");
    let out = dir.join("out");
    fs::create_dir(&out).unwrap();
    for name in ["notes.txt", "basic.txt"] {
        fs::write(input.join(name), b"unrelated").unwrap();
    }
    for name in ["notes.txt", "basic.vsq"] {
        fs::write(&script, format!("load lip sync {name}\n")).unwrap();
        let result = invoke(&exe, &script, &out);
        assert_eq!(result.status.code(), Some(1), "{result:?}");
        assert_eq!(fs::read(input.join("notes.txt")).unwrap(), b"unrelated");
        assert_eq!(fs::read(input.join("basic.txt")).unwrap(), b"unrelated");
        assert!(entries(&out).is_empty());
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn frame_state_script_uses_the_buttons_after_a_step() {
    let root = std::env::temp_dir().join(format!("mds-frame-state-{}", std::process::id()));
    let exe = stage(&root, "script");
    let out = root.join("out");
    let script = root.join("cmd.txt");
    fs::create_dir(&out).unwrap();
    fs::write(
        &script,
        concat!(
            "load model chain8.pmx\nstep back\nsave pmm first.pmm\n",
            "undo\nsave pmm second.pmm\nredo\nsave pmm third.pmm\n",
            "frame 24\nselect bone センター\nregister bone\nundo\n",
            "step forward\nsave pmm moved.pmm\nredo\nsave pmm after.pmm\n",
        ),
    )
    .unwrap();
    let res = invoke(&exe, &script, &out);
    let trace = String::from_utf8_lossy(&res.stderr);
    assert!(!res.status.success(), "{trace}");
    assert!(trace.contains("control 401 is disabled"), "{trace}");
    let first = fs::read(out.join("first.pmm")).unwrap();
    for name in ["second.pmm", "third.pmm"] {
        assert_eq!(first, fs::read(out.join(name)).unwrap());
    }
    assert!(out.join("moved.pmm").is_file());
    assert!(!out.join("after.pmm").exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn frame_state_disabled_script_controls_stop_before_the_next_save() {
    let root = std::env::temp_dir().join(format!("mds-frame-disabled-{}", std::process::id()));
    let exe = stage(&root, "script");
    let out = root.join("out");
    let script = root.join("cmd.txt");
    fs::create_dir(&out).unwrap();
    let saved = out.join("after.pmm");
    fs::write(&saved, b"unchanged").unwrap();
    // 400/401 が再生前に有効な場合も、再生中のクリックは受け付けない。
    let registered = "load model chain8.pmx\nframe 12\nselect bone センター\nregister bone";
    let undone = format!("{registered}\nundo");
    for (setup, action, id) in [
        ("select camera", "scale range 0 12 2 on off off", 424),
        (
            "load model chain8.pmx\nselect camera",
            "scale range 12 12 1 on off off",
            424,
        ),
        (registered, "play 0 120\nundo", 400),
        (undone.as_str(), "play 0 120\nredo", 401),
        (registered, "play 0 120\nframe 3", 417),
        (registered, "play 0 120\nstep back", 418),
        (registered, "play 0 120\nstep forward", 419),
        (registered, "play 0 120\nscale range 0 24 2 on off off", 424),
    ] {
        fs::write(&script, format!("{setup}\n{action}\nsave pmm after.pmm\n")).unwrap();
        let result = invoke(&exe, &script, &out);
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_refused(result.status, action, &stderr);
        assert!(
            stderr.contains(&format!("control {id} is disabled")),
            "{action}: {stderr}"
        );
        assert_eq!(fs::read(&saved).unwrap(), b"unchanged");
        assert_eq!(entries(&out).as_slice(), std::slice::from_ref(&saved));
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn direct_picture_loading_reports_the_dialog_and_stops_at_a_truncated_dds() {
    let dir = std::env::temp_dir().join(format!("mds-script-picture-{}", std::process::id()));
    let input = dir.join("input");
    let exe = stage(&input, "script");
    let script = dir.join("commands.txt");
    let mut hdr = b"#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y 1 +X 8\n".to_vec();
    hdr.extend([2, 2, 0, 8, 136, 128, 136, 80, 136, 32, 136, 128]);
    fs::write(input.join("planar.hdr"), hdr).unwrap();
    fs::write(input.join("bad.dds"), b"DDS \0\0\0\0").unwrap();
    fs::write(
        &script,
        concat!(
            "load background picture .\\planar.hdr\n",
            "save pmm one.pmm\n",
            "load background picture bad.dds\n",
            "save pmm two.pmm\n"
        ),
    )
    .unwrap();
    for (lang, text) in [
        (0, "BMPファイル読込: BMPファイルを読み込めませんでした"),
        (1, "open BMP file: Cannot open BMP file"),
    ] {
        fs::write(
            input.join("Data/mmconfig.ini"),
            format!("0 0 2552 1698 0 640 360 250 {lang}\n"),
        )
        .unwrap();
        let out = dir.join(format!("out-{lang}"));
        fs::create_dir(&out).unwrap();
        let run = invoke(&exe, &script, &out);
        assert_eq!(run.status.code(), Some(1), "{run:?}");
        let message = String::from_utf8_lossy(&run.stderr);
        assert!(
            message.contains(&format!(
                "line 3 (load background picture): message box: {text}"
            )),
            "{message}"
        );
        let saved = mds_formats::pmm::Pmm::read(&fs::read(out.join("one.pmm")).unwrap()).unwrap();
        assert_eq!(saved.picture.offset, [0, 499]);
        assert_eq!(saved.picture.scale, 160.);
        assert!(!out.join("two.pmm").exists());
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn background_movie_diagnostics_distinguish_opening_and_decoding() {
    let dir = std::env::temp_dir().join(format!("mds-script-movie-{}", std::process::id()));
    let input = dir.join("input");
    let exe = stage(&input, "script");
    let script = dir.join("commands.txt");
    let h264 =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../mds-media/tests/fixtures/bgmovie/h264.avi");
    fs::copy(h264, input.join("h264.avi")).unwrap();
    fs::write(input.join("invalid.avi"), b"invalid").unwrap();
    for (name, jp, en) in [
        (
            "invalid.avi",
            "AVIファイルが読み込めません",
            "Cannot open AVI file!!",
        ),
        (
            "h264.avi",
            "AVIファイルを読み込めません",
            "Cannot open AVI file",
        ),
    ] {
        fs::write(
            &script,
            format!("load background movie {name}\nsave pmm hidden.pmm\n"),
        )
        .unwrap();
        for (lang, caption, message) in [(0, "AVIデータ読込", jp), (1, "open AVI file", en)] {
            fs::write(
                input.join("Data/mmconfig.ini"),
                format!("0 0 2552 1698 0 640 360 250 {lang}\n"),
            )
            .unwrap();
            let out = dir.join(format!("out-{name}-{lang}"));
            fs::create_dir(&out).unwrap();
            let run = invoke(&exe, &script, &out);
            assert_eq!(run.status.code(), Some(1), "{run:?}");
            let message = format!(
                "mds-script: line 1 (load background movie): message box: {caption}: {message}"
            );
            assert!(
                String::from_utf8_lossy(&run.stderr)
                    .lines()
                    .any(|s| s == message),
                "{run:?}"
            );
            assert!(!out.join("hidden.pmm").exists());
        }
    }
    fs::remove_dir_all(dir).unwrap();
}
