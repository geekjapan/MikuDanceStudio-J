//! 再配布可能な合成モデルだけで行う往復試験。
use super::*;

fn model() -> Pmx {
    Pmx::read(include_bytes!("../../../../tests/fixtures/rust/morph4.pmx")).unwrap()
}

fn sample() -> Motion {
    let mut m = Motion::default();
    m.bones.insert(
        "センター".into(),
        vec![
            (
                0,
                Pose {
                    pos: Vec3::ZERO,
                    rot: Quat::IDENTITY,
                },
            ),
            (
                10,
                Pose {
                    pos: Vec3::new(1., 2., -3.),
                    rot: Quat::from_rotation_y(1.2),
                },
            ),
        ],
    );
    m.morphs.insert("まばたき".into(), vec![(0, 0.), (10, 1.)]);
    m
}

#[test]
fn model_roundtrip() -> Result<()> {
    let m = model();
    let bytes = export::encode(&m, &Motion::default(), Path::new("."), 0.08, None)?;
    let json = container::unpack(&bytes)?;
    let packed = container::pack(Path::new("model.gltf"), &json)?;
    let (p, _, _) = import::decode(&packed, 0.08, 0, true, false)?;
    let p = Pmx::read(&p.write()?)?;
    assert_eq!(p.indices, m.indices);
    assert_eq!(p.vertices.len(), m.vertices.len());
    assert_eq!(p.morphs.len(), 4);
    assert_eq!(p.bones[1].parent, 0);
    for (a, b) in p.vertices.iter().zip(m.vertices) {
        assert!(Vec3::from(a.position).abs_diff_eq(b.position.into(), 1e-5));
        assert_eq!(a.uv, b.uv);
        assert!(Vec3::from(a.normal).abs_diff_eq(b.normal.into(), 1e-5));
    }
    Ok(())
}

#[test]
fn original_and_edit() -> Result<()> {
    let mut v = Vmd::read(&to_vmd(sample(), None)?)?;
    v.bones[1].interpolation[0] = 6;
    v.trailing = vec![1, 2, 3];
    let src = v.write()?;
    let tmp = std::env::temp_dir().join(format!("mds-interop-{}.vmd", std::process::id()));
    save(&tmp, &src)?;
    let path = tmp.to_str();
    assert!(save(&tmp, &[]).is_err());
    let m = model();
    let glb = export::encode(&m, &from_vmd(&m, &v)?, Path::new("."), 0.08, None)?;
    let (_, mut t, _) = import::decode(&glb, 0.08, 0, false, false)?;
    assert_eq!(t.bones["センター"].len(), 11);
    assert_eq!(to_vmd(t, path)?, src);
    t = import::decode(&glb, 0.08, 0, false, false)?.1;
    t.morphs.get_mut("まばたき").unwrap()[1].1 = 0.4;
    let result = to_vmd(t, path)?;
    fs::remove_file(tmp)?;
    v.morphs[1].value = 0.4;
    assert_eq!(result, v.write()?);
    Ok(())
}

#[test]
fn bvh_axis_order_and_timing() -> Result<()> {
    let b = bvh::encode(&model(), &sample(), 0.08)?;
    let t = bvh::decode(std::str::from_utf8(&b)?, 0.08)?;
    let end = t.bones["センター"][10].1;
    assert!(end.pos.abs_diff_eq(Vec3::new(1., 2., -3.), 1e-5));
    assert!(end.rot.abs_diff_eq(Quat::from_rotation_y(1.2), 1e-5));
    let data="HIERARCHY ROOT A { OFFSET 0 0 0 CHANNELS 3 Yrotation Xrotation Zrotation } MOTION Frames: 2 Frame Time: 0.066666667 0 0 0 90 30 20";
    let t = bvh::decode(data, 1.)?;
    assert_eq!(t.bones["A"].len(), 3);
    let q = Quat::from_rotation_y(-90f32.to_radians())
        * Quat::from_rotation_x(-30f32.to_radians())
        * Quat::from_rotation_z(20f32.to_radians());
    assert!(t.bones["A"][2].1.rot.abs_diff_eq(q, 1e-5));
    assert!(bvh::decode(&data.replace("Frames: 2", "Frames: 3"), 1.).is_err());
    Ok(())
}

#[test]
fn vrm_humanoid() -> Result<()> {
    let mut m = model();
    assert!(vrm::attach(&mut json!({}), &m, "Test").is_err());
    for (name, parent) in [
        ("頭", 1),
        ("左足", 0),
        ("左ひざ", 3),
        ("左足首", 4),
        ("右足", 0),
        ("右ひざ", 6),
        ("右足首", 7),
        ("左腕", 1),
        ("左ひじ", 9),
        ("左手首", 10),
        ("右腕", 1),
        ("右ひじ", 12),
        ("右手首", 13),
    ] {
        let mut b = m.bones[1].clone();
        b.name = text(name);
        b.parent = parent;
        m.bones.push(b);
    }
    let bytes = export::encode(&m, &Motion::default(), Path::new("."), 0.08, Some("Test"))?;
    let (p, _, _) = import::decode(&bytes, 0.08, 0, true, true)?;
    assert_eq!(p.bones[14].name.text, "右手首");
    Ok(())
}

#[test]
fn reject_invalid_data() {
    let mut m = model();
    m.bones[0].parent = 1;
    assert!(verify(&m).is_err());
    assert!(container::pack(Path::new("x"), br#"{"buffers":[]}"#).is_err());
    let mut t = sample();
    t.bones
        .insert("長すぎるボーンの名前".into(), t.bones["センター"].clone());
    assert!(to_vmd(t, None).is_err());
}

#[test]
fn restore_model_and_reject_mismatch() -> Result<()> {
    let m = model();
    let original = m.write()?;
    let bytes = export::encode(&m, &Motion::default(), Path::new("."), 0.08, None)?;
    let (mut p, t, _) = import::decode(&bytes, 0.08, 0, true, false)?;
    assert!(import::decode(&bytes, 1., 0, true, false).is_err());
    assert_eq!(
        import::restore(model(), &p, t.source.clone())?.write()?,
        original
    );
    p.vertices[1].position[1] += 0.5;
    let mut expected = model();
    expected.vertices[1].position = p.vertices[1].position;
    assert_eq!(
        import::restore(model(), &p, t.source.clone())?.write()?,
        expected.write()?
    );
    assert!(import::restore(expected, &p, t.source.clone()).is_err());
    p.indices.swap(1, 2);
    assert!(import::restore(model(), &p, t.source).is_err());
    Ok(())
}

#[test]
fn compact_constant_morph_spans() -> Result<()> {
    let mut t = sample();
    t.morphs.insert(
        "あ".into(),
        (0..30000)
            .map(|i| (i, if i == 1000 { 1. } else { 0. }))
            .collect(),
    );
    let v = Vmd::read(&to_vmd(t, None)?)?;
    assert_eq!(
        v.morphs
            .iter()
            .filter(|k| k.name.text == "あ")
            .map(|k| k.frame)
            .collect::<Vec<_>>(),
        [0, 999, 1000, 1001, 29999]
    );
    Ok(())
}
