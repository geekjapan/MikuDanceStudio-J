//! PMM 表示キーは EMM の割り当てやモデルの名前登録と独立している。
use super::*;
use mds_mmert::Gpu;
use mds_pose::model::Model;

pub(super) fn models(gpu: &Gpu) -> (Host, Pmm, Vec<Model>) {
    let fixtures = common::fixtures();
    let mut project =
        Pmm::read(&std::fs::read(fixtures.join("mmegold/control.pmm")).unwrap()).unwrap();
    project.view.ground_grid = 0;
    let mut host = Host::new((W, H));
    let mut poses = Vec::new();
    for (i, m) in project.models.iter().enumerate() {
        let name = &m.path.text;
        let pmx = Pmx::read(&std::fs::read(fixtures.join(name)).unwrap()).unwrap();
        host.add(gpu, name, Source::Pmx(&pmx), 0.0, |_| None)
            .unwrap();
        let mut pose = Model::from_pmx(m.slot, &pmx).unwrap();
        for b in &mut pose.bones {
            b.mat_init = Mat4::translation(i as f32 * 4.0, 0.0, 0.0);
        }
        poses.push(pose);
    }
    (host, project, poses)
}

fn parameter(host: &Host, index: usize, key: &str) -> f32 {
    let effect = &host.effects()[index].effect;
    effect.values[effect.sas.fx.param_by_name(key).unwrap()][0]
}

#[test]
fn hidden_model_keeps_controls_while_skipping_effect_and_host_geometry() {
    let Some(gpu) = common::gpu() else { return };
    let Some(vk) = common::vkd3d() else { return };
    let (mut host, pmm, mut poses) = models(&gpu);
    let mut assignments = [effect("../../mmegold/control.fx"), Assignment::default()];
    poses.reverse();
    for (owner, other, expected) in [(1, 1, true), (0, 0, false), (0, 1, true), (2, 0, true)] {
        poses[1].visible = owner;
        poses[0].visible = other;
        let value = 0.25 * f32::from(owner + other);
        for m in &mut poses[0].morphs {
            m.value = value;
        }
        let pixels = draw_scene(&gpu, &vk, &mut host, &pmm, &poses, &assignments);
        assert_eq!(covered(&pixels) > 0, expected, "{owner}, {other}");
        assert_eq!(host.effects().len(), 1);
        assert_eq!(parameter(&host, 0, "Visible"), f32::from(other));
        assert_eq!(parameter(&host, 0, "MorphA"), value);
    }
    assignments[1].shown = false;
    poses[1].visible = 0;
    poses[0].visible = 1;
    let pixels = draw_scene(&gpu, &vk, &mut host, &pmm, &poses, &assignments);
    assert_eq!(covered(&pixels), 0);
    assert_eq!(parameter(&host, 0, "Visible"), 1.0);
}

#[test]
fn a_hidden_post_owner_leaves_the_scene_unprocessed() {
    let Some(gpu) = common::gpu() else { return };
    let Some(vk) = common::vkd3d() else { return };
    let (mut host, pmm, mut poses) = models(&gpu);
    let assignments = [effect("../../mmegold/post.fx"), Assignment::default()];
    poses[0].visible = 0;
    let raw = draw_scene(&gpu, &vk, &mut host, &pmm, &poses, &[]);
    assert!(covered(&raw) > 0);
    let hidden = draw_scene(&gpu, &vk, &mut host, &pmm, &poses, &assignments);
    assert!(raw == hidden);
    assert_eq!(parameter(&host, 0, "ViewportSize"), 0.0);
    poses[0].visible = 1;
    let shown = draw_scene(&gpu, &vk, &mut host, &pmm, &poses, &assignments);
    assert_ne!(&raw[..3], &shown[..3]);
    assert_eq!(parameter(&host, 0, "ViewportSize"), W as f32);
    poses[0].visible = 0;
    assert!(raw == draw_scene(&gpu, &vk, &mut host, &pmm, &poses, &assignments));
}

#[test]
fn a_hidden_model_casts_no_shadow_in_the_map_display() {
    let Some(gpu) = common::gpu() else { return };
    let Some(vk) = common::vkd3d() else { return };
    let (mut host, mut pmm, mut poses) = models(&gpu);
    let shadow =
        Pmm::read(&std::fs::read(common::fixtures().join("golden2/selfshadow.pmm")).unwrap())
            .unwrap();
    pmm.self_shadow = shadow.self_shadow;
    pmm.self_shadow_mode = shadow.self_shadow_mode;
    let mut draw =
        |poses: &[Model]| draw_scene_with_map(&gpu, &vk, &mut host, &pmm, poses, &[], true);
    let shown = draw(&poses);
    poses.iter_mut().for_each(|m| m.visible = 0);
    let hidden = draw(&poses);
    assert!(covered(&shown) > 0);
    assert_eq!(covered(&hidden), 0);
}

#[test]
fn hidden_offscreen_owners_keep_their_tree_and_skip_clears_and_draws() {
    let Some(gpu) = common::gpu() else { return };
    let Some(vk) = common::vkd3d() else { return };
    let (mut host, pmm, mut poses) = models(&gpu);
    let dir = std::env::temp_dir().join(format!("mds-visibility-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for (file, mapping) in [
        ("owner.fx", "self=hide; morph4.pmx=child.fx; *=hide;"),
        ("child.fx", "*=hide;"),
    ] {
        let source = format!(
            r#"
            bool Visible : CONTROLOBJECT < string name="(self)"; >;
            bool Owner : CONTROLOBJECT < string name="(OffscreenOwner)"; >;
            float4x4 M : WORLDVIEWPROJECTION;
            texture Capture : OFFSCREENRENDERTARGET <
                int Width=160; int Height=90; string Format="A8R8G8B8";
                float4 ClearColor={{0,0,1,1}}; float ClearDepth=1;
                string DefaultEffect="{mapping}"; >;
            float4 VS(float4 p : POSITION) : POSITION {{return mul(p,M);}}
            float4 PS() : COLOR0 {{return float4(1,0,0,1);}}
            technique T < string MMDPass="object"; > {{
                pass P {{VertexShader=compile vs_3_0 VS(); PixelShader=compile ps_3_0 PS();}}
            }}
        "#
        );
        std::fs::write(dir.join(file), source).unwrap();
    }
    let assignments = [effect(&dir.join("owner.fx").to_string_lossy())];
    poses[0].visible = 0;
    draw_scene(&gpu, &vk, &mut host, &pmm, &poses, &assignments);
    assert_eq!(host.offscreen_targets().len(), 2);
    let [parent, child] = [0, 1].map(|i| {
        let r = host.effects()[i]
            .effect
            .created
            .iter()
            .flatten()
            .next()
            .unwrap();
        mds_mmert::Target {
            color: r.texture.clone().unwrap(),
            depth: r.depth.clone().unwrap(),
        }
    });
    for (a, b) in [(0, 1), (1, 0), (0, 0), (1, 1)] {
        poses[0].visible = a;
        poses[1].visible = b;
        for target in [&parent, &child] {
            target.clear_turn(&gpu, Some(0xff00_ff00), 1.0, true);
        }
        let marker = parent.read(&gpu).unwrap();
        draw_scene(&gpu, &vk, &mut host, &pmm, &poses, &assignments);
        assert_eq!(host.offscreen_targets().len(), 2);
        assert_eq!(parameter(&host, 1, "Owner"), f32::from(a));
        assert_eq!(parameter(&host, 1, "Visible"), f32::from(b));
        let pixels = parent.read(&gpu).unwrap();
        assert_eq!(pixels == marker, a == 0);
        assert_eq!(covered(&pixels) > 0, a == 1 && b == 1);
        assert_eq!(child.read(&gpu).unwrap() == marker, a == 0 || b == 0);
    }
    std::fs::remove_dir_all(dir).unwrap();
}
