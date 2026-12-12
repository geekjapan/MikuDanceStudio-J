use super::rig::Rig;
use mds_app::ui::{help, view::window::WindowConfig};
use std::fs;
use std::path::Path;

fn start(dir: &Path) -> (Rig, WindowConfig) {
    let rig = Rig::new();
    let ctx = rig.egui.as_ref().unwrap();
    help::set_english(ctx, help::startup_english(dir));
    let config = WindowConfig::load(dir, ctx, &rig.editor);
    (rig, config)
}

#[test]
fn restarting_restores_both_switches_independently() {
    let dir = std::env::temp_dir().join(format!("mds-window-{}", std::process::id()));
    let path = dir.join("Data/mmconfig.ini");
    for (action, open, top) in [
        (None, false, false),
        (Some("menu:281"), false, true),
        (Some("menu:280"), true, true),
        (Some("menu:281"), true, false),
        (Some("menu:280"), false, false),
    ] {
        let (mut rig, config) = start(&dir);
        if let Some(id) = action {
            rig.run(id).unwrap();
        }
        config.save(&rig.editor).unwrap();
        assert_eq!(path.exists(), action.is_some());
        let (next, _) = start(&dir);
        let o = next.options();
        assert_eq!((o.separate_window, o.on_top), (open, top));
        assert!(!next.editor.modified);
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn mmconfig_preserves_legacy_paths_and_other_fields() {
    let dir = std::env::temp_dir().join(format!("mds-window-legacy-{}", std::process::id()));
    fs::create_dir_all(dir.join("Data")).unwrap();
    let path = dir.join("Data/mmconfig.ini");
    let legacy = b"5 4 1200 830 0 800 450 290 1 1 1 -25 71 812 490 1 1\r\n\
                   C:\\\x83\x65 data\r\na\r\nb\r\nc\r\nd\r\ne\r\n1\r\n1\r\n63\r\n1\r\n0.24\r\n1\r\nbackground\r\n1\r\n1\r\n1\r\n0\r\nextra\r\n";
    fs::write(&path, legacy).unwrap();
    let (mut rig, config) = start(&dir);
    assert!(rig.options().separate_window && rig.options().on_top);
    rig.run("menu:281").unwrap();
    config.save(&rig.editor).unwrap();
    let bytes = fs::read(&path).unwrap();
    assert!(help::startup_english(&dir));
    assert!(bytes.starts_with(b"5\r\n4\r\n1200\r\n830\r\n0\r\n800\r\n450\r\n290\r\n1\r\n1\r\n1\r\n-25\r\n71\r\n812\r\n490\r\n1\r\n1\r\n"));
    assert!(bytes.ends_with(b"C:\\\x83\x65 data\r\na\r\nb\r\nc\r\nd\r\ne\r\n1\r\n1\r\n63\r\n1\r\n0.24\r\n1\r\nbackground\r\n1\r\n0\r\n1\r\n0\r\nextra\r\n"));

    fs::write(&path, b"0 0 1280 720 0 640 360 250 0\n").unwrap();
    let (mut rig, config) = start(&dir);
    assert!(!rig.options().separate_window && !rig.options().on_top);
    rig.run("menu:281").unwrap();
    config.save(&rig.editor).unwrap();
    assert!(!help::startup_english(&dir));
    assert!(start(&dir).0.options().on_top);

    fs::write(&path, b"broken header").unwrap();
    let (rig, config) = start(&dir);
    assert!(config.save(&rig.editor).is_err());
    assert_eq!(fs::read(&path).unwrap(), b"broken header");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn wav_volume_survives_restart_without_a_separate_window() {
    use mds_app::ui::view;
    let dir = std::env::temp_dir().join(format!("mds-volume-{}", std::process::id()));
    let path = dir.join("Data/mmconfig.ini");
    let (mut rig, config) = start(&dir);
    for position in [27, 100, 1, 0] {
        rig.with_ctx(|ctx| view::set_frame_volume(ctx, position))
            .unwrap();
        config.save(&rig.editor).unwrap();
        let bytes = fs::read_to_string(&path).unwrap();
        let value = 100 - position;
        assert_eq!(bytes.lines().nth(25).unwrap(), value.to_string());
        let (again, _) = start(&dir);
        assert_eq!(again.options().frame_normalization, value);
        assert!(!again.options().separate_window && !again.options().low_power);
    }
    fs::remove_dir_all(dir).unwrap();
}
