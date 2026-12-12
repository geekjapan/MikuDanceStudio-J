mod common;

#[test]
fn d3dx_numeric_types_compile_without_creating_a_gpu() {
    let Some(vk) = common::vkd3d() else {
        return;
    };
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/effect-types.fx");
    mds_mmert::Effect::validate_file(&path, (1000, 600), &vk).unwrap();
}

#[test]
fn only_native_output_stops_at_the_missing_vertex_shader_dialog() {
    let Some(vk) = common::vkd3d() else { return };
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/effect-types.fx");
    let sas = mds_mmert::Effect::inspect_file(&path, (1000, 600), &vk).unwrap();
    assert!(!sas.has_errors);
    assert!(!sas.techniques[0].shader_mix_ok);
    let Err(mds_mmert::LoadError::Dialog(message)) =
        mds_mmert::Effect::inspect_for_output(&path, (1000, 600), &vk)
    else {
        panic!("ダイアログが出力を止めなかった")
    };
    assert!(message.ends_with("shader versions. (pass: P, technique: T)\n"));
}
