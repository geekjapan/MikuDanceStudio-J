use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn tool(name: &str) -> Command {
    let exe = std::env::current_exe().unwrap();
    Command::new(
        exe.parent()
            .unwrap()
            .parent()
            .unwrap()
            .join(format!("{name}.exe")),
    )
}

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("fx {name} {}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn reflect_usage_and_empty_list() {
    let dir = temp("empty");
    fs::write(dir.join("empty.txt"), b"\xef\xbb\xbf\r\n  \r\n").unwrap();
    for args in [
        vec![],
        vec!["--list", "empty.txt"],
        vec!["--list", "missing.txt"],
    ] {
        let out = tool("fx_reflect")
            .current_dir(&dir)
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
        assert!(!out.stderr.is_empty());
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn reflect_collects_native_descriptors_and_errors() {
    let dir = temp("reflect");
    fs::create_dir_all(dir.join("sub")).unwrap();
    fs::write(dir.join("sub/defs.fxh"), b"struct Pair { float v : PARAM; int k; }; Pair pair;\n#ifdef MME_MIPMAP\nfloat mip;\n#endif\n").unwrap();
    fs::write(dir.join("sub/item.fx"), b"#include \"defs.fxh\"\nfloat v <float x = -1.5; int y = 42; string z = \"\x82\xa0\";>; technique T { pass P {} }").unwrap();
    fs::write(dir.join("bad.fx"), b"broken syntax();").unwrap();
    fs::write(
        dir.join("items.txt"),
        b"\xef\xbb\xbfsub/item.fx  \r\n\r\nbad.fx\0ignored\n",
    )
    .unwrap();
    for no_mips in [false, true] {
        let mut command = tool("fx_reflect");
        if no_mips {
            command.args(["--no-mipmap", "--software-noopt"]);
        }
        let out = command
            .current_dir(&dir)
            .args(["--list", "items.txt", "missing.fx"])
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let text = String::from_utf8(out.stdout).unwrap();
        assert!(!text.contains('\r'));
        let lines: Vec<_> = text.lines().collect();
        assert_eq!(lines.len(), 4);
        assert!(lines[0].contains(if no_mips {
            r#""flags":"0x000010c0","mipmap":false"#
        } else {
            r#""flags":"0x00001000","mipmap":true"#
        }));
        assert!(
            lines[1].contains(r#""file":"sub/item.fx","result":"ok""#),
            "{}",
            lines[1]
        );
        assert_eq!(lines[1].contains(r#""name":"mip""#), !no_mips);
        for field in [
            r#""members":[{"name":"v","semantic":"PARAM""#,
            r#""value":["0xbfc00000"]"#,
            r#""value":[42]"#,
            r#""value":"\u0082\u00a0""#,
            r#""vs":false,"ps":false"#,
        ] {
            assert!(lines[1].contains(field), "{field}\n{}", lines[1]);
        }
        assert!(lines[2].contains(r#""file":"bad.fx","result":"error""#));
        assert!(lines[2].contains("X3000"));
        assert!(lines[3].contains(r#""file":"missing.fx","result":"error""#));
    }
    fs::remove_dir_all(dir).unwrap();
}

fn run_plan(dir: &std::path::Path, name: &str) -> Vec<u8> {
    let output = dir.join(format!("{name}.plan.txt"));
    let result = tool("mme_passplan")
        .current_dir(dir)
        .arg(name)
        .arg("--root")
        .arg(dir)
        .arg("--out")
        .arg(&output)
        .output()
        .unwrap();
    assert!(result.status.success(), "{name} {result:?}");
    assert!(result.stdout.is_empty());
    fs::read(output).unwrap()
}

#[test]
fn passplan_matches_recorded_hal_plans() {
    let dir = temp("plans");
    macro_rules! compare {
        ($key:literal) => {{
            let file = concat!($key, ".fx");
            let source = include_bytes!(concat!(
                "../../../../tests/fixtures/rust/mme/effects/",
                $key,
                ".fx"
            ));
            let expected = include_str!(concat!(
                "../../../../tests/fixtures/rust/mme/extra/",
                $key,
                ".fx.plan.txt"
            ));
            fs::write(dir.join(file), source).unwrap();
            assert_eq!(
                String::from_utf8(run_plan(&dir, file)).unwrap(),
                expected.replace("\r\n", "\n")
            );
        }};
    }
    compare!("objects");
    compare!("post");
    compare!("offscreen");
    compare!("reject_script");
    compare!("reject_version");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn passplan_file_errors_and_compiler_diagnostics() {
    let dir = temp("errors");
    for args in [
        vec![],
        vec!["--root", ".", "--out", "out.txt", "absent.fx"],
        vec!["one.fx", "two.fx", "--root", ".", "--out", "out.txt"],
    ] {
        let result = tool("mme_passplan")
            .current_dir(&dir)
            .args(args)
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(2));
        assert!(!result.stderr.is_empty());
        assert!(!dir.join("out.txt").exists());
    }
    let trailing = tool("mme_passplan")
        .current_dir(&dir)
        .args(["--root", ".", "--out", "out.txt", "--root"])
        .output()
        .unwrap();
    assert_eq!(trailing.status.code(), Some(2));
    assert_eq!(
        trailing.stderr,
        b"cannot resolve the root or the effect path\r\n"
    );
    fs::write(dir.join("bad.fx"), b"broken syntax();").unwrap();
    let text = String::from_utf8(run_plan(&dir, "bad.fx")).unwrap();
    assert!(text.contains("load rejected\n"));
    assert!(text.contains("error \"<root>/bad.fx(1,1): error X3000"));
    assert!(text.ends_with("enginelog \"Loading effect file: <root>/bad.fx\"\nend\n"));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn passplan_animated_texture_checks_legacy_png_terminator() {
    let dir = temp("png");
    fs::write(
        dir.join("image.fx"),
        br#"texture X : ANIMATEDTEXTURE <string ResourceName="image.png";>;
            technique T { pass A {} }"#,
    )
    .unwrap();
    let mut png = include_bytes!("../../../../res/assets/toon01.png").to_vec();
    let end = png.len() - 8;
    assert_eq!(&png[end..end + 4], b"IEND");
    for (marker, reason) in [(b"IEND", ""), (b"INED", ": source image must be animated")] {
        png[end..end + 4].copy_from_slice(marker);
        fs::write(dir.join("image.png"), &png).unwrap();
        let text = String::from_utf8(run_plan(&dir, "image.fx")).unwrap();
        assert!(
            text.contains(&format!(
                "  error \"failed to open '<root>/image.png'{reason}\"\n"
            )),
            "{text}"
        );
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn passplan_keeps_selection_order_and_reports_a_resumed_script_failure() {
    let dir = temp("resume");
    fs::write(
        dir.join("failure.fx"),
        br#"float Script : STANDARDSGLOBAL <string Script="Technique=T;Technique=T;";> = 0.8;
            texture Target : RENDERCOLORTARGET <int Width=64; int Height=32;>;
            technique T <string Script="ScriptExternal=Color;RenderColorTarget=Target[1];Pass=A;";> {
                pass A {}
            }"#,
    ).unwrap();
    let text = String::from_utf8(run_plan(&dir, "failure.fx")).unwrap();
    for entry in [
        "technique_order \"T\" \"T\"\ntechniques 1\n",
        "    suspend rt0=main rt1=none rt2=none rt3=none ds=main.depth viewport=1000x600+0+0\n",
        "    result suspended=1 draws=0 hr=0x00000001 runfailed=1\n",
        "script command, command 1 (RenderColorTarget0), hr=0x00000001  <root>/failure.fx",
    ] {
        assert!(text.contains(entry), "{entry}\n{text}");
    }
    assert_eq!(text.matches("  run \"T\"\n").count(), 1);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn passplan_reads_shader_inputs_and_diagnoses_incompatible_profiles() {
    let dir = temp("shaders");
    fs::write(
        dir.join("mix.fx"),
        br#"float4 VS(float4 p : POSITION, float idx : _INDEX) : POSITION {return p * idx;}
            float4 PS() : COLOR0 {return 1;}
            technique T {
                pass A {VertexShader = compile vs_3_0 VS(); PixelShader = compile ps_2_0 PS();}
            }"#,
    )
    .unwrap();
    let text = String::from_utf8(run_plan(&dir, "mix.fx")).unwrap();
    assert!(
        text.contains("pass 0 \"A\" script=0 custom=1 psize15=1 shadermix=0"),
        "{text}"
    );
    assert!(text.contains("messagebox \"<root>/mix.fx\"\n"), "{text}");
    assert_eq!(
        text.matches("vs_3_0 or ps_3_0 may not be used with any other shader versions.")
            .count(),
        2
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn passplan_preserves_leading_space_in_errors_and_accepts_vertical_tabs() {
    let dir = temp("script spaces");
    fs::write(
        dir.join("spaces.fx"),
        b"technique T < string Script = \"    wrong key=Bad; Pass=P;\"; > { pass P {} }",
    )
    .unwrap();
    let plan = String::from_utf8(run_plan(&dir, "spaces.fx")).unwrap();
    assert!(
        plan.contains("Error: script syntax error:     wrong key=Bad  (technique: T)"),
        "{plan}"
    );
    fs::write(dir.join("tabs.fx"), b"float Script : STANDARDSGLOBAL < string Script=\"Technique=\x0bT;\"; > = 0.8;\ntechnique T < string Subset=\"0,\x0b2-4\"; string Script=\"Pass=P\x0b;\"; > { pass P < string Script=\"Draw=\x0bGeometry;\"; > {} }").unwrap();
    let plan = String::from_utf8(run_plan(&dir, "tabs.fx")).unwrap();
    assert!(
        plan.contains("load ok\n") && plan.contains("drawsgeometry=1"),
        "{plan}"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn passplan_truncated_sas_message_joins_the_following_warning() {
    let dir = temp("long message");
    let script = format!(
        r#"technique T < string Script="x={}; z=abc; Pass=P;"; > {{ pass P < string Script="Draw=Buffer;"; > {{}} }}"#,
        "a".repeat(1030)
    );
    fs::write(dir.join("long.fx"), script).unwrap();
    let plan = String::from_utf8(run_plan(&dir, "long.fx")).unwrap();
    let mut warnings = plan
        .lines()
        .filter_map(|line| line.strip_prefix("enginelog \"Warning: "));
    let first = warnings.next().expect("first warning");
    let joined = "Warning: unsupported script command: z=abc";
    assert_eq!(first.find(joined), Some(1023 - "Warning: ".len()));
    assert!(warnings.next().is_none());
    fs::remove_dir_all(dir).unwrap();
}
