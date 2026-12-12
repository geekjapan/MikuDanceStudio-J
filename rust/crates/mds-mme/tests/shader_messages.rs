//! tests/mme_shader_message_test.cpp の VS/PS と、同じパス内での Script 失敗。
use mds_mme::fx::Fx;
use mds_mme::plan::select;
use mds_mme::sas::{parse_reporting, Location, Sas, BACKBUFFER};
use std::path::Path;

fn scan(input: &str, events: &mut Vec<String>) -> Result<Sas, String> {
    let source = format!(
        "float4 VS(float4 p:POSITION):POSITION {{return p;}}
         float4 PS():COLOR0 {{return float4(1,1,1,1);}}
         {input}"
    );
    let fx = mds_fx::Effect::parse_bytes(Path::new("a.fx"), source.as_bytes()).unwrap();
    let loc = Location {
        root: Path::new("."),
        dir: String::new(),
        backbuffer: BACKBUFFER,
    };
    parse_reporting(Fx::new(&fx), "a.fx", &loc, &mut |event| events.push(event))
}

fn error(technique: &str) -> String {
    format!("Error: vs_3_0 or ps_3_0 may not be used with any other shader versions. (pass: P, technique: {technique})\n")
}

#[test]
fn mixing_warns_without_rejecting_a_technique() {
    let mut events = Vec::new();
    let mut sas = scan("technique Mixed {pass P {VertexShader=compile vs_3_0 VS(); PixelShader=compile ps_2_0 PS();}}
                        technique Matched {pass P {VertexShader=compile vs_3_0 VS(); PixelShader=compile ps_3_0 PS();}}
                        technique Missing {pass P {VertexShader=compile vs_3_0 VS();}}", &mut events).unwrap();
    assert_eq!(events, [error("Mixed"), error("Missing")]);
    assert!(!sas.has_errors && sas.log.is_empty(), "{}", sas.log);
    assert_eq!(sas.techniques.len(), 3);
    for (tech, ok) in sas.techniques.iter().zip([false, true, false]) {
        assert_eq!(tech.shader_mix_ok, ok);
        assert_eq!(tech.passes[0].shader_mix_ok, ok);
        assert!(tech.shader_caps_ok);
    }
    let choose = |s: &Sas| select(s, 0, 0, false, false, false);
    assert_eq!(choose(&sas), (Some(0), true));
    sas.techniques[0].hardware_ok = false;
    assert_eq!(choose(&sas), (Some(1), true));
}

#[test]
fn the_dialog_precedes_a_fatal_script_error() {
    for annotation in ["int Script=1;", "string Script=\"invalid syntax\";"] {
        let mut events = Vec::new();
        let source = format!("technique Bad {{pass P <{annotation}> {{VertexShader=compile vs_3_0 VS(); PixelShader=compile ps_2_0 PS();}}}}");
        let Err(log) = scan(&source, &mut events) else {
            panic!("{annotation}")
        };
        assert_eq!(events, [error("Bad")]);
        assert!(!log.is_empty() && !log.contains("vs_3_0"), "{log}");
    }
}

#[test]
fn the_last_assignment_can_clear_or_restore_a_shader() {
    let mut events = Vec::new();
    let sas = scan(
        "technique Fixed {pass P {VertexShader=compile vs_3_0 VS(); vertexshader=NULL;}}
         technique Restored {pass P {PixelShader=NULL; pixelshader=compile ps_3_0 PS();}}",
        &mut events,
    )
    .unwrap();
    assert_eq!(events, [error("Restored")]);
    assert!(!sas.techniques[0].passes[0].custom_shaders);
    assert!(sas.techniques[1].passes[0].custom_shaders);
}

#[test]
fn skip_validation_uses_shader_caps_and_preserves_last_invalid_fallback() {
    let mut events = Vec::new();
    let mut sas=scan("technique New {pass P {VertexShader=compile vs_4_0 VS(); PixelShader=compile ps_4_0 PS();}}
                     technique Old {pass P {VertexShader=compile vs_3_0 VS(); PixelShader=compile ps_3_0 PS();}}",&mut events).unwrap();
    let choose =
        |s: &Sas, skip| mds_mme::plan::select_with_validation(s, 0, 0, false, false, false, skip);
    assert!(!sas.techniques[0].shader_caps_ok);
    assert!(sas.techniques[1].shader_caps_ok);
    assert_eq!(choose(&sas, false), (Some(0), true));
    assert_eq!(choose(&sas, true), (Some(1), true));
    sas.techniques[1].hardware_ok = false;
    assert_eq!(choose(&sas, true), (Some(1), true));
    sas.techniques[1].shader_caps_ok = false;
    assert_eq!(choose(&sas, true), (Some(1), false));
    for t in &mut sas.techniques {
        t.use_texture = 1;
    }
    assert_eq!(choose(&sas, true), (None, true));
}
