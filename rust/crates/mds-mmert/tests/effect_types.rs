mod common;

#[test]
fn d3dx_numeric_types_compile_without_creating_a_gpu() {
    let Some(vk) = common::vkd3d() else {
        return;
    };
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/effect-types.fx");
    mds_mmert::Effect::validate_file(&path, (1000, 600), &vk).unwrap();
}
