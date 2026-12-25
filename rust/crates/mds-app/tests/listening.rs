//! A window that lets agents in has its shaders compiled by a child, so an effect that crashes the
//! compiler does not take the window down. The child is this program again, as in `main.rs`, which
//! is why it has no test harness.

use mds_app::agent::{Allowed, Gpu, Live};
use mds_app::editor::Editor;
use mds_formats::path::Access;
use std::path::PathBuf;

const GOOD: &str = "float4x4 m : WORLDVIEWPROJECTION;\n\
    float4 VS(float4 p : POSITION) : POSITION { return mul(p, m); }\n\
    technique T { pass P { VertexShader = compile vs_3_0 VS(); } }\n";

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.first().is_some_and(|a| a == "--vkd3d-worker") {
        return mds_shader::apart::serve(args[1].as_ref()).unwrap();
    }
    let lib = match std::env::var_os("MDS_VKD3D_LIB") {
        Some(lib) => PathBuf::from(lib),
        None => std::env::temp_dir().join("mds-vkd3d/linux-amd64/lib/libvkd3d-shader.so.1"),
    };
    if !lib.is_file() {
        eprintln!("SKIP: no vkd3d-shader at {} (not a pass)", lib.display());
        return;
    }
    let dir = std::env::temp_dir().join(format!("mds-listening-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut editor = Editor::empty();
    editor.mme.vkd3d = Some(lib);
    let allowed = Allowed {
        grants: Access::default().into(),
        discard: false,
        device: false,
    };
    let gpu = Gpu {
        name: "none".into(),
        max_texture_size: 8192,
        max_buffer_size: 1 << 28,
        antialias: false,
    };
    let egui = egui::Context::default();
    let live = Live::listen(allowed, &mut editor, &egui, gpu, dir.join("sessions")).unwrap();

    let assembly = |name: &str, text: &str| {
        let file = dir.join(name);
        std::fs::write(&file, text).unwrap();
        let stored = file.to_str().unwrap();
        editor.mme.disassemble(stored, &Access::default())
    };
    assert!(assembly("good.fx", GOOD).contains("vs_3_0"));
    let bad = GOOD.replace("mul(p, m)", "mul(p == m)");
    assert_eq!(assembly("bad.fx", &bad), "");
    let log = editor.mme.log.borrow().concat();
    assert!(log.contains("vkd3d-shader crashed"), "{log}");
    assert!(assembly("again.fx", GOOD).contains("vs_3_0"));
    drop(live);
    std::fs::remove_dir_all(dir).unwrap();
    println!("a window that lets agents in outlives the compiler: ok");
}
