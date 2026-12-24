//! 再配布可能な合成モデルだけで行う往復試験。
use super::*;
use import::Contents;

fn model() -> Pmx {
    Pmx::read(include_bytes!("../../../../tests/fixtures/rust/morph4.pmx")).unwrap()
}

#[test]
fn pmx_texture_compatibility_preserves_the_original_and_rounds_alpha() -> Result<()> {
    let root = std::env::temp_dir().join(format!("mds-png8-{}", std::process::id()));
    fs::create_dir_all(root.join("Textures"))?;
    let rgba = image::ImageBuffer::from_pixel(2, 2, image::Rgba([0u16, 128, 129, 32768]));
    let original = root.join("Textures/mask.png");
    rgba.save(&original)?;
    let source = load(&original)?;
    image::GrayImage::from_pixel(2, 2, image::Luma([42])).save(root.join("gray.png"))?;
    let mut m = model();
    m.textures = vec![text(r"Textures\mask.png"), text("gray.png")];
    m.materials[0].texture = 0;
    m.globals[0] = 0;
    let file = root.join("in.pmx");
    save(&file, &m.write()?)?;
    let convert = |dst: &str, option: &[&str]| {
        let mut args = vec![
            file.display().to_string(),
            root.join(dst).display().to_string(),
        ];
        args.extend(option.iter().map(|v| v.to_string()));
        run(&args)
    };
    let flag = ["--png-depth", "8"];
    assert!(convert("fail.pmx", &[]).is_err());
    assert!(convert("fail.pmx", &["--png-depth", "16"]).is_err());
    assert!(convert("fail.glb", &flag).is_err());
    assert!(convert("Textures/fail.pmx", &flag).is_err());
    assert!(convert("fail.pmx", &["--png-depth", "8", "--scale", "3"]).is_err());
    convert("copy.pmx", &flag)?;
    assert!(convert("copy.pmx", &flag).is_err());
    let mut copy = Pmx::read(&load(&root.join("copy.pmx"))?)?;
    let path = root.join(&copy.textures[0].text);
    assert_eq!(
        copy.textures[0].text,
        format!("mds-{}.png", fingerprint(&load(&path)?)?)
    );
    let pixels = image::open(&path)?;
    assert_eq!(pixels.color(), image::ColorType::Rgba8);
    assert!(pixels.to_rgba8().pixels().all(|p| p.0 == [0, 0, 1, 128]));
    assert_eq!(load(&original)?, source);
    copy.textures[0] = m.textures[0].clone();
    assert_eq!(copy.write()?, load(&file)?);
    convert("again.pmx", &flag)?;
    assert_eq!(
        load(&root.join("again.pmx"))?,
        load(&root.join("copy.pmx"))?
    );
    // 生成する画像名が使用済みで内容が違う場合は既存のファイルを変更しない。
    fs::write(&path, b"occupied")?;
    assert!(convert("fail.pmx", &flag).is_err());
    assert!(!root.join("fail.pmx").exists());
    assert_eq!(load(&path)?, b"occupied");
    fs::remove_dir_all(&root)?;
    Ok(())
}

#[test]
fn png_compatibility_for_embedded_and_utf8_textures_is_opt_in() -> Result<()> {
    let root = std::env::temp_dir().join(format!("mds-png-import-{}", std::process::id()));
    fs::create_dir(&root)?;
    let pic = image::ImageBuffer::from_pixel(3, 1, image::Rgb([65535u16, 32767, 257]));
    pic.save(root.join("face.png"))?;
    let source = load(&root.join("face.png"))?;
    let mut m = model();
    m.textures = vec![text("face.png")];
    m.materials[0].texture = 0;
    let glb = export::encode(&m, &Motion::default(), &root, 0.08, None)?;
    let input = root.join("input.glb");
    save(&input, &glb)?;
    let output = |name: &str, flags: &[&str]| -> Result<Pmx> {
        let dst = root.join(name);
        let mut args = vec![input.display().to_string(), dst.display().to_string()];
        args.extend(flags.iter().map(|v| v.to_string()));
        run(&args)?;
        Ok(Pmx::read(&load(&dst)?)?)
    };
    let unchanged = output("unchanged.pmx", &[])?;
    assert_eq!(load(&root.join(&unchanged.textures[0].text))?, source);
    let compact = output("compact.pmx", &["--png-depth", "8"])?;
    let file = &compact.textures[0].text;
    let img = image::open(root.join(file))?;
    assert_eq!(img.color(), image::ColorType::Rgb8);
    assert!(img.to_rgb8().pixels().all(|p| p.0 == [255, 127, 1]));
    m.globals[0] = 1;
    m.textures[0].raw = b"face.png".to_vec();
    let (bytes, ..) = texture::pmx(m.clone(), &root.join("utf8.pmx"), None, true)?;
    let saved = Pmx::read(&bytes)?;
    assert_eq!(saved.textures[0].raw, file.as_bytes());
    // 参照先が実在しても、出力フォルダー外の画像は取り込まない。
    let child = root.join("child");
    fs::create_dir(&child)?;
    m.textures[0] = text("../face.png");
    let err = texture::pmx(m, &child.join("bad.pmx"), None, true).unwrap_err();
    assert!(err.to_string().contains("許可されない PNG 参照"));
    assert!(fs::read_dir(&child)?.next().is_none());
    fs::remove_dir_all(&root)?;
    Ok(())
}

#[test]
fn pmm_bake_preserves_skinned_joint_positions() -> Result<()> {
    let mut scene = mds_formats::pmm::Pmm::read(include_bytes!(
        "../../../../tests/fixtures/rust/swing600.pmm"
    ))?;
    scene.models.truncate(1);
    let bytes = include_bytes!("../../../../tests/fixtures/rust/chain8_ik.pmx");
    let m = Pmx::read(bytes)?;
    let motion = bake_scene(&m, &scene, 12, 0)?;
    assert!(bake_scene(&m, &scene, 1, u32::MAX).is_err());
    let settled = bake_scene(&m, &scene, 12, 10)?;
    for track in settled.bones.values() {
        assert_eq!(track.len(), 13);
        assert_eq!((track[0].0, track[12].0), (0, 12));
    }
    let mut sim = mds_physics::PhysicsScene::new(&scene, |_| Ok(bytes.to_vec()))
        .map_err(anyhow::Error::msg)?;
    for f in 0..=12 {
        if f > 0 {
            sim.step().map_err(anyhow::Error::msg)?;
        }
        for (i, bone) in m.bones.iter().enumerate() {
            let mut world = Mat4::IDENTITY;
            let mut at = Some(bone);
            while let Some(b) = at {
                let p = pose(&motion.bones[&b.name.text], f);
                let tr = Vec3::from(b.position) - parent_pos(&m, b) + p.pos;
                world = Mat4::from_rotation_translation(p.rot, tr) * world;
                at = m.bones.get(b.parent as usize);
            }
            let skin = Mat4::from_cols_array(&sim.scene.models[0].bones[i].mat_init.0);
            let rest = Vec3::from(bone.position);
            for delta in [Vec3::ZERO, Vec3::X, Vec3::Y] {
                let expected = skin.transform_point3(rest + delta);
                let actual = world.transform_point3(delta);
                assert!(
                    actual.abs_diff_eq(expected, 1e-4),
                    "frame {f}, bone {i}: {actual:?} / {expected:?}"
                );
            }
        }
    }
    Ok(())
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
fn new_vmd_keeps_pmx_target_when_representable() -> Result<()> {
    for (name, expected) in [
        ("初音ミク", "初音ミク"),
        ("モデル名１２３４５６", "モデル名１２３４５６"),
        ("モデル名１２３４５６７", ""),
        ("試験🦀", ""),
        ("カメラ・照明", ""),
    ] {
        let mut m = model();
        m.name = text(name);
        let bytes = export::encode(&m, &sample(), Path::new("."), 0.08, None)?;
        let (_, t, _) = import::decode(&bytes, 0.08, 0, Contents::Animation, false)?;
        let v = Vmd::read(&to_vmd(t, None, None)?)?;
        assert_eq!(v.model_name.raw.len(), 20);
        assert_eq!(v.model_name.text, expected);
    }
    Ok(())
}

#[test]
fn model_roundtrip() -> Result<()> {
    let m = model();
    let bytes = export::encode(&m, &Motion::default(), Path::new("."), 0.08, None)?;
    let json = container::unpack(&bytes)?;
    let packed = container::pack(Path::new("model.gltf"), &json)?;
    let (p, _, _) = import::decode(&packed, 0.08, 0, Contents::Geometry, false)?;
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

/// 数 MB ごとに区切っても、BIN の base64 と、壊れた base64 のエラーは、一度に処理したときと同じ。
#[test]
fn a_large_buffer_is_the_same_text_as_a_whole() -> Result<()> {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let bin: Vec<u8> = (0..2 * PIECE as u32 + 5).map(|i| (i >> 3) as u8).collect();
    // 名前の中に uri と同じ文字があっても、足す所を間違えない。
    let name = r#""uri":"data:application/octet-stream;base64,"#;
    let doc = json!({"asset":{"generator":name},"buffers":[{"byteLength":bin.len()}]});
    let glb = gltf::binary::Glb {
        header: gltf::binary::Header {
            magic: *b"glTF",
            version: 2,
            length: 0,
        },
        json: serde_json::to_vec(&doc)?.into(),
        bin: Some(bin[..].into()),
    };
    let file = container::unpack(&glb.to_vec()?)?;
    let mut root: Value = serde_json::from_slice(&file)?;
    assert_eq!(root["asset"]["generator"], name);
    let uri = root["buffers"][0]["uri"].as_str().unwrap().to_owned();
    let (prefix, payload) = uri.split_once(',').unwrap();
    assert!(payload == STANDARD.encode(&bin));
    let packed = container::pack(Path::new("x.gltf"), &file)?;
    assert!(gltf::binary::Glb::from_slice(&packed)?.bin.unwrap()[..bin.len()] == bin);

    let piece = PIECE / 3 * 4;
    for (at, broken) in [
        (piece + 7, "!"),
        (piece - 2, "A="),
        (payload.len() - 3, "!"),
    ] {
        let mut payload = payload.to_owned();
        payload.replace_range(at..at + broken.len(), broken);
        let expected = STANDARD.decode(&payload).map(drop).unwrap_err();
        root["buffers"][0]["uri"] = json!(format!("{prefix},{payload}"));
        let error = container::pack(Path::new("x.gltf"), &serde_json::to_vec(&root)?);
        let error = error.map(drop).unwrap_err();
        assert_eq!(error.to_string(), expected.to_string());
    }
    Ok(())
}

/// 途中で調べられない処理は、中断のときに終わりを待たない。
#[test]
fn what_cannot_be_stopped_is_left_behind() {
    struct Stopping;
    impl Watch for Stopping {
        fn note(&self, _: Note) {}
        fn step(&self, _: u32) -> bool {
            true
        }
    }
    let (_open, never) = std::sync::mpsc::channel::<()>();
    let long = std::time::Duration::from_secs(20);
    let made = watch::enter(Rc::new(Stopping), || {
        aside(move || never.recv_timeout(long))
    });
    assert!(made.is_err());
}

/// 頂点数×モーフ数、要素数×アクセサー数には上限がないので、1 つごとに中断を調べる。
#[test]
fn many_morphs_and_accessors_can_be_stopped_one_by_one() -> Result<()> {
    struct Counting(std::cell::Cell<usize>);
    impl Watch for Counting {
        fn note(&self, _: Note) {}
        fn step(&self, _: u32) -> bool {
            self.0.set(self.0.get() + 1);
            false
        }
    }
    let mut m = model();
    m.indices.truncate(3);
    m.materials.truncate(1);
    m.materials[0].face_vertex_count = 3;
    let bytes = export::encode(&m, &Motion::default(), Path::new("."), 0.08, None)?;
    let root: Value = serde_json::from_slice(&container::unpack(&bytes)?)?;
    let asked = |morphs: usize, accessors: usize| -> Result<usize> {
        let mut root = root.clone();
        let mesh = &mut root["meshes"][0];
        mesh["extras"]["targetNames"] = Value::Null;
        let targets = mesh["primitives"][0]["targets"].as_array_mut().unwrap();
        *targets = vec![targets[0].clone(); morphs];
        let all = root["accessors"].as_array_mut().unwrap();
        all.extend(vec![all[0].clone(); accessors]);
        let glb = container::pack(Path::new("many.gltf"), &serde_json::to_vec(&root)?)?;
        let count = Rc::new(Counting(Default::default()));
        let model = watch::enter(count.clone(), || {
            import::decode(&glb, 0.08, 0, Contents::Geometry, false)
        })?;
        assert_eq!(model.0.morphs.len(), morphs);
        Ok(count.0.get())
    };
    let few = asked(1, 0)?;
    // モーフは、名前の重複の検査と差分の読取りで 1 回ずつ。`aside` を待つ間にも調べるので、
    // 混んだ機械で `few` が増える分の余裕を残す。
    assert!(asked(81, 0)? >= few + 120);
    assert!(asked(1, 80)? >= few + 40);
    Ok(())
}

#[test]
fn omitted_zero_morph_data_does_not_change_other_views() -> Result<()> {
    let bytes = export::encode(&model(), &Motion::default(), Path::new("."), 0.08, None)?;
    let mut root: Value = serde_json::from_slice(&container::unpack(&bytes)?)?;
    let index = root["meshes"][0]["primitives"][0]["targets"][0]["POSITION"]
        .as_u64()
        .unwrap() as usize;
    let a = &mut root["accessors"][index];
    a.as_object_mut().unwrap().remove("bufferView");
    a.as_object_mut().unwrap().remove("byteOffset");
    a["min"] = json!([0, 0, 0]);
    a["max"] = json!([0, 0, 0]);
    let read = |r: &Value| -> Result<Pmx> {
        let glb = container::pack(Path::new("zero.gltf"), &serde_json::to_vec(r)?)?;
        Ok(import::decode(&glb, 0.08, 0, Contents::Geometry, false)?.0)
    };
    let pmx = read(&root)?;
    assert_eq!(pmx.indices, model().indices);
    assert!(matches!(&pmx.morphs[0].offsets, Offsets::Vertex(v) if v.is_empty()));
    assert!(matches!(&pmx.morphs[1].offsets, Offsets::Vertex(v) if !v.is_empty()));
    let mut bad = root.clone();
    bad["accessors"][index]["byteOffset"] = json!(4);
    assert!(read(&bad).is_err());
    root["bufferViews"][0]["byteOffset"] = root["buffers"][0]["byteLength"].clone();
    assert!(read(&root).is_err());
    Ok(())
}

#[test]
fn bdef4_combines_repeated_bones_and_preserves_the_original_sum() -> Result<()> {
    let mut m = model();
    let v = &mut m.vertices[0];
    v.weight_kind = 2;
    v.bones = [0, 1, 1, 1];
    v.weights = [0.5, 0.25, 0.125, 0.124];
    let bytes = export::encode(&m, &Motion::default(), Path::new("."), 0.08, None)?;
    let (restored, _, _) = import::decode(&bytes, 0.08, 0, Contents::Geometry, false)?;
    let v = &restored.vertices[0];
    assert_eq!(v.bones[..2], [0, 1]);
    assert_eq!(v.weight_kind, 2);
    assert!((v.weights[0] - 0.5).abs() < 1e-6);
    assert!((v.weights[1] - 0.499).abs() < 1e-6);
    assert_eq!(v.weights[2..], [0., 0.]);

    let glb = gltf::binary::Glb::from_slice(&bytes)?;
    let root: Value = serde_json::from_slice(&glb.json)?;
    let attr = &root["meshes"][0]["primitives"][0]["attributes"];
    let start = |name: &str| {
        let a = &root["accessors"][attr[name].as_u64().unwrap() as usize];
        let view = &root["bufferViews"][a["bufferView"].as_u64().unwrap() as usize];
        bytes.len() - glb.bin.as_ref().unwrap().len()
            + view["byteOffset"].as_u64().unwrap() as usize
    };
    let i = start("WEIGHTS_0");
    let sum: f32 = bytes[i..i + 16]
        .chunks_exact(4)
        .map(|v| f32::from_le_bytes(v.try_into().unwrap()))
        .sum();
    assert!((sum - 1.).abs() < 1e-6);
    let i = start("_MDS_BDEF_SUM");
    for invalid in [0., -0.1, f32::INFINITY, f32::NAN] {
        let mut bad = bytes.clone();
        bad[i..i + 4].copy_from_slice(&invalid.to_le_bytes());
        assert!(import::decode(&bad, 0.08, 0, Contents::Geometry, false).is_err());
    }
    // 重複の合算で負の値を隠さない。
    m.vertices[0].weights = [0.5, 0.25, 0.35, -0.1];
    assert!(export::encode(&m, &Motion::default(), Path::new("."), 0.08, None).is_err());
    Ok(())
}

#[test]
fn png_embedding_only_removes_named_srgb_chunk_before_pixels() {
    // チャンク境界を検査する。IDAT 内のバイト列や別のプロファイルには触れない。
    fn chunk(tag: &[u8; 4], content: &[u8]) -> Vec<u8> {
        let mut result = (content.len() as u32).to_be_bytes().to_vec();
        result.extend(tag);
        result.extend(content);
        result.extend([0; 4]);
        result
    }
    let signature = b"\x89PNG\r\n\x1a\n".to_vec();
    let icc = chunk(b"iCCP", b"sRGB IEC61966-2.1\0\0compressed");
    let text = chunk(b"tEXt", b"Author\0Author name");
    let pixels = chunk(b"IDAT", &icc);
    let plain = [signature.clone(), text.clone(), pixels.clone()].concat();
    let mut file = [signature.clone(), text, icc.clone(), pixels].concat();
    assert!(export::embedded_png(&mut file));
    assert_eq!(file, plain);
    for mut file in [
        plain,
        [
            signature.clone(),
            chunk(b"iCCP", b"Display P3\0\0compressed"),
        ]
        .concat(),
        [signature.clone(), icc[..icc.len() - 1].to_vec()].concat(),
        [signature, vec![255; 8]].concat(),
    ] {
        let before = file.clone();
        assert!(!export::embedded_png(&mut file));
        assert_eq!(file, before);
    }
}

#[test]
fn repeated_sdef_joint_has_one_influence_but_keeps_both_slots() -> Result<()> {
    let m = model();
    let v = &m.vertices[3];
    assert_eq!((v.weight_kind, v.bones[0], v.bones[1]), (3, 1, 1));
    let bytes = export::encode(&m, &Motion::default(), Path::new("."), 0.08, None)?;
    let glb = gltf::Gltf::from_slice(&bytes)?;
    let mesh = glb.meshes().next().unwrap();
    let primitive = mesh.primitives().next().unwrap();
    let reader = primitive.reader(|_| glb.blob.as_deref());
    let weights = reader.read_weights(0).unwrap().into_f32().nth(3).unwrap();
    assert_eq!(weights, [1., 0., 0., 0.]);
    let (r, _, _) = import::decode(&bytes, 0.08, 0, Contents::Geometry, false)?;
    assert_eq!(r.vertices[3].weight_kind, 3);
    assert_eq!(r.vertices[3].bones[..2], v.bones[..2]);
    assert_eq!(r.vertices[3].weights[0], v.weights[0]);
    Ok(())
}

#[test]
fn sdef_settings_survive_gltf_without_original() -> Result<()> {
    let mut m = model();
    let v = &mut m.vertices[0];
    v.weight_kind = 3;
    v.bones = [1, 0, 0, 0];
    v.weights = [0.25, 0., 0., 0.];
    v.sdef = [[1., 2., -3.], [-4., 5., 0.], [-2., 1., 0.5]];
    let bytes = export::encode(&m, &Motion::default(), Path::new("."), 0.02, None)?;
    let (p, _, _) = import::decode(&bytes, 0.02, 0, Contents::Geometry, false)?;
    let p = Pmx::read(&p.write()?)?;
    let a = &m.vertices[0];
    let b = &p.vertices[0];
    assert_eq!(b.weight_kind, 3);
    assert_eq!(a.bones[..2], b.bones[..2]);
    assert_eq!(a.weights[0], b.weights[0]);
    for (x, y) in a.sdef.iter().zip(b.sdef) {
        assert!(Vec3::from(*x).abs_diff_eq(y.into(), 1e-5));
    }
    assert_ne!(p.vertices[1].weight_kind, 3);
    // 外部ツールがウェイトを編集した場合はそちらを優先する。
    let mut edited = bytes.clone();
    let glb = gltf::binary::Glb::from_slice(&bytes)?;
    let json: Value = serde_json::from_slice(&glb.json)?;
    let bin = bytes.len() - glb.bin.unwrap().len();
    let offset = |name: &str| {
        let attr = &json["meshes"][0]["primitives"][0]["attributes"][name];
        let a = &json["accessors"][attr.as_u64().unwrap() as usize];
        let view = &json["bufferViews"][a["bufferView"].as_u64().unwrap() as usize];
        bin + view["byteOffset"].as_u64().unwrap() as usize
    };
    let i = offset("WEIGHTS_0");
    edited[i..i + 4].copy_from_slice(&0.75f32.to_le_bytes());
    let (edited, _, _) = import::decode(&edited, 0.02, 0, Contents::Geometry, false)?;
    assert_eq!(edited.vertices[0].weight_kind, 2);
    assert_eq!(edited.vertices[0].weights[0], 0.5);
    let mut bad = bytes;
    let i = offset("_MDS_SDEF");
    bad[i..i + 4].copy_from_slice(&f32::NAN.to_le_bytes());
    assert!(import::decode(&bad, 0.02, 0, Contents::Geometry, false).is_err());
    Ok(())
}

#[test]
fn original_and_edit() -> Result<()> {
    let mut v = Vmd::read(&to_vmd(sample(), None, None)?)?;
    v.bones[1].interpolation[0] = 6;
    v.trailing = vec![1, 2, 3];
    let src = v.write()?;
    let tmp = std::env::temp_dir().join(format!("mds-interop-{}.vmd", std::process::id()));
    save(&tmp, &src)?;
    let path = Some(tmp.as_path());
    assert!(save(&tmp, &[]).is_err());
    let m = model();
    let glb = export::encode(&m, &from_vmd(&m, &v)?, Path::new("."), 0.08, None)?;
    let (_, mut t, _) = import::decode(&glb, 0.08, 0, Contents::Animation, false)?;
    assert_eq!(t.bones["センター"].len(), 11);
    assert_eq!(to_vmd(t, path, None)?, src);
    t = import::decode(&glb, 0.08, 0, Contents::Animation, false)?.1;
    t.morphs.get_mut("まばたき").unwrap()[1].1 = 0.4;
    let result = to_vmd(t, path, None)?;
    fs::remove_file(tmp)?;
    v.morphs[1].value = 0.4;
    assert_eq!(result, v.write()?);
    Ok(())
}

#[test]
fn repeated_keys_survive_evaluation_and_local_edits() -> Result<()> {
    let m = model();
    let mut v = Vmd::read(&to_vmd(sample(), None, None)?)?;
    v.bones[1].rotation = Quat::IDENTITY.to_array();
    for _ in 0..2 {
        v.bones.push(v.bones[0].clone());
        v.morphs.push(v.morphs[0].clone());
    }
    let src = v.write()?;
    let tmp = std::env::temp_dir().join(format!("mds-repeated-{}.vmd", std::process::id()));
    fs::write(&tmp, &src)?;
    let path = Some(tmp.as_path());
    let mut t = from_vmd(&m, &v)?;
    assert_eq!(t.bones["センター"].len(), 2);
    assert_eq!(t.morphs["まばたき"].len(), 2);
    assert_eq!(to_vmd(from_vmd(&m, &v)?, path, None)?, src);
    t.bones.get_mut("センター").unwrap()[0].1.pos.x = 0.75;
    t.morphs.get_mut("まばたき").unwrap()[0].1 = 0.25;
    let edited = to_vmd(t, path, None);
    fs::remove_file(tmp)?;
    for i in [0, 2, 3] {
        v.bones[i].position[0] = 0.75;
        v.morphs[i].value = 0.25;
    }
    assert_eq!(edited?, v.write()?);
    Ok(())
}

#[test]
fn conflicting_keys_are_rejected_even_when_the_pose_matches() -> Result<()> {
    let m = model();
    let mut v = Vmd::read(&to_vmd(sample(), None, None)?)?;
    v.bones.push(v.bones[0].clone());
    v.bones[2].interpolation[2] ^= 1;
    assert!(from_vmd(&m, &v).is_err());
    v.bones[2].interpolation = v.bones[0].interpolation;
    v.bones[2].position[1] += 0.1;
    assert!(from_vmd(&m, &v).is_err());
    v.bones.pop();
    v.morphs.push(v.morphs[0].clone());
    v.morphs[2].value += 0.5;
    assert!(from_vmd(&m, &v).is_err());
    Ok(())
}

#[test]
fn isolated_edit_retains_original_records_and_curves() -> Result<()> {
    let m = model();
    let mut v = Vmd::read(&to_vmd(sample(), None, None)?)?;
    let mut key = v.bones[1].clone();
    for f in [20, 30] {
        key.frame = f;
        key.position[0] += 1.0;
        v.bones.push(key.clone());
    }
    for (i, k) in v.bones.iter_mut().enumerate() {
        k.interpolation[0] = 7 + i as u8;
    }
    // 実ファイルではキーの格納順と時刻順が異なる。
    v.bones.swap(0, 2);
    let mut t = from_vmd(&m, &v)?;
    let a = t.bones.get_mut("センター").unwrap();
    assert_eq!(a.len(), 31);
    a[15].1.pos.y += 0.2;
    let original = t.morphs["まばたき"].clone();
    t.morphs.insert(
        "まばたき".into(),
        (0..=10)
            .map(|f| (f, if f == 5 { 0.8 } else { weight(&original, f) }))
            .collect(),
    );
    let tmp = std::env::temp_dir().join(format!("mds-interval-{}.vmd", std::process::id()));
    let src = v.write()?;
    save(&tmp, &src)?;
    let bytes = to_vmd(t, Some(&tmp), None);
    fs::remove_file(tmp)?;
    let mut out = Vmd::read(&bytes?)?;
    assert_eq!(out.bones.len(), 4 + 9);
    assert_eq!(out.morphs.len(), 2 + 3);
    let before = from_vmd(&m, &v)?;
    let after = from_vmd(&m, &out)?;
    for f in 0..=30 {
        let mut p = pose(&before.bones["センター"], f);
        if f == 15 {
            p.pos.y += 0.2;
        }
        let q = pose(&after.bones["センター"], f);
        assert!(p.pos.abs_diff_eq(q.pos, 1e-5));
        assert!(p.rot.dot(q.rot).abs() > 0.99999);
        let w = if f == 5 { 0.8 } else { weight(&original, f) };
        assert!((w - weight(&after.morphs["まばたき"], f)).abs() < 1e-6);
    }
    out.bones.truncate(v.bones.len());
    out.morphs.truncate(v.morphs.len());
    assert_eq!(out.write()?, src);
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
    for dt in ["0", "-0.1", "NaN", "inf"] {
        assert!(bvh::decode(&data.replace("0.066666667", dt), 1.).is_err());
    }
    Ok(())
}

#[test]
fn bvh_keeps_small_rotations_on_new_bones() -> Result<()> {
    // f32 の w だけを見ると、0.03 度の回転も無回転と区別できない。
    let input = |degrees: f32| {
        bvh::decode(
            &format!(
                "HIERARCHY ROOT C {{ OFFSET 0 0 0 CHANNELS 3 Zrotation Xrotation Yrotation }} \
                 MOTION Frames: 3 Frame Time: 0.033333333 0 0 0 {degrees} 0 0 0 0 0"
            ),
            1.,
        )
    };
    let original = to_vmd(sample(), None, None)?;
    let tmp = std::env::temp_dir().join(format!("mds-bvh-small-{}.vmd", std::process::id()));
    save(&tmp, &original)?;
    let mut edited = sample();
    edited.bones.extend(input(0.03)?.bones);
    let added = to_vmd(edited, Some(&tmp), None);
    fs::remove_file(tmp)?;
    let added = Vmd::read(&added?)?;
    assert_eq!(added.bones.len(), Vmd::read(&original)?.bones.len() + 3);
    for degrees in [-0.05, 0.02, 0.03, 0.04, 0.05] {
        let motion = input(degrees)?;
        let expected = motion.bones["C"][1].1.rot;
        let vmd = Vmd::read(&to_vmd(motion, None, None)?)?;
        assert_eq!(vmd.bones.len(), 3);
        for (frame, key) in vmd.bones.iter().enumerate() {
            assert_eq!(key.frame, frame as u32);
            let q = if frame == 1 { expected } else { Quat::IDENTITY };
            assert!(Quat::from_array(key.rotation).abs_diff_eq(q, 1e-6));
        }
    }
    let mut rest = input(0.)?;
    rest.bones.get_mut("C").unwrap()[1].1.rot = -Quat::IDENTITY;
    assert!(Vmd::read(&to_vmd(rest, None, None)?)?.bones.is_empty());
    Ok(())
}

#[test]
fn bvh_long_clip_keeps_the_last_step_on_the_same_frame() -> Result<()> {
    // 30 fps の長い曲の終わりにある、隣接フレーム間の急な移動と回転。
    let mut motion = sample();
    let keys = motion.bones.get_mut("センター").unwrap();
    let mut last = keys[0].1;
    last.pos = Vec3::new(3., -2., 1.);
    last.rot = Quat::from_rotation_z(1.5);
    keys[1] = (5496, keys[0].1);
    keys.push((5497, last));
    let data = bvh::encode(&model(), &motion, 0.08)?;
    let decoded = bvh::decode(std::str::from_utf8(&data)?, 0.08)?;
    let samples = &decoded.bones["センター"];
    assert_eq!(samples.len(), 5498);
    assert!(samples[5496].1.pos.abs_diff_eq(Vec3::ZERO, 1e-6));
    assert!(samples[5497].1.pos.abs_diff_eq(last.pos, 1e-6));
    assert!(samples[5497].1.rot.abs_diff_eq(last.rot, 1e-6));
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
    let (p, _, _) = import::decode(&bytes, 0.08, 0, Contents::Geometry, true)?;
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
    assert!(to_vmd(t, None, None).is_err());
}

#[test]
fn restore_model_and_reject_mismatch() -> Result<()> {
    let m = model();
    let original = m.write()?;
    let bytes = export::encode(&m, &Motion::default(), Path::new("."), 0.08, None)?;
    let (mut p, t, extras) = import::decode(&bytes, 0.08, 0, Contents::Geometry, false)?;
    let ids = &extras.source_ids;
    assert!(ids.iter().copied().eq(0..p.vertices.len()));
    assert!(import::decode(&bytes, 1., 0, Contents::Geometry, false).is_err());
    assert_eq!(
        import::restore(model(), &p, t.source.clone(), ids)?.write()?,
        original
    );
    p.vertices[1].position[1] += 0.5;
    let mut expected = model();
    // 変更しなかった軸では反転した Z の負のゼロも書き戻さない。
    expected.vertices[1].position[1] = p.vertices[1].position[1];
    assert_eq!(
        import::restore(model(), &p, t.source.clone(), ids)?.write()?,
        expected.write()?
    );
    assert!(import::restore(expected, &p, t.source.clone(), ids).is_err());
    p.indices.swap(1, 2);
    assert!(import::restore(model(), &p, t.source, ids).is_err());
    Ok(())
}

#[test]
fn restore_split_vertices_only_when_all_copies_agree() -> Result<()> {
    let mut p = model();
    let hash = || Some(fingerprint(&model().write().unwrap()).unwrap());
    assert_eq!(
        import::restore(model(), &p, hash(), &[])?.write()?,
        p.write()?
    );
    let mut ids: Vec<_> = (0..p.vertices.len()).collect();
    let source = p.indices[0] as usize;
    p.indices[0] = ids.len() as i32;
    ids.push(source);
    p.vertices.push(p.vertices[source].clone());
    p.indices[..3].rotate_left(1);
    p.indices.rotate_left(3);
    assert!(import::restore(model(), &p, hash(), &[]).is_err());
    assert!(import::restore(model(), &p, hash(), &ids[1..]).is_err());
    assert_eq!(
        import::restore(model(), &p, hash(), &ids)?.write()?,
        model().write()?
    );
    p.vertices[source].position[0] += 0.2;
    assert!(import::restore(model(), &p, hash(), &ids).is_err());
    let edited = p.vertices[source].position;
    p.vertices.last_mut().unwrap().position = edited;
    p.vertices[source].position[1] += 0.000001;
    let mut expected = model();
    expected.vertices[source].position = edited;
    assert_eq!(
        import::restore(model(), &p, hash(), &ids)?.write()?,
        expected.write()?
    );
    let mut bad = ids.clone();
    bad[0] = usize::MAX;
    assert!(import::restore(model(), &p, hash(), &bad).is_err());
    p.bones[1].parent = -1;
    assert!(import::restore(model(), &p, hash(), &ids).is_err());
    Ok(())
}

#[test]
fn restore_preserves_unreferenced_vertices_dropped_by_blender() -> Result<()> {
    let mut original = model();
    let mut edited = original.clone();
    let mut ids: Vec<_> = (0..edited.vertices.len()).collect();
    let mut isolated = original.vertices[0].clone();
    isolated.position = [3.25, -1.5, 11.];
    original.vertices.push(isolated.clone());
    let bytes = original.write()?;
    let hash = || Some(fingerprint(&bytes).unwrap());
    let restore =
        |edited: &Pmx, ids: &[usize]| import::restore(original.clone(), edited, hash(), ids);
    assert_eq!(restore(&edited, &ids)?.write()?, bytes);
    // 元頂点番号を持たない旧形式では、頂点数の変化は従来どおり拒否する。
    assert!(restore(&edited, &[]).is_err());

    // 通常の頂点位置編集は反映し、欠落した孤立頂点の情報は保持する。
    let index = edited.indices[0] as usize;
    edited.vertices[index].position[0] += 0.125;
    let mut expected = original.clone();
    expected.vertices[index].position = edited.vertices[index].position;
    assert_eq!(restore(&edited, &ids)?.write()?, expected.write()?);

    // 孤立頂点自身を明示的に残して編集した場合も、対応する番号だけを更新する。
    ids.push(edited.vertices.len());
    isolated.position[1] += 0.5;
    edited.vertices.push(isolated.clone());
    *expected.vertices.last_mut().unwrap() = isolated;
    assert_eq!(restore(&edited, &ids)?.write()?, expected.write()?);

    // 番号の差し替えによる使用中の頂点の欠落や面の削除は補わない。
    ids.swap(index, original.vertices.len() - 1);
    assert!(restore(&edited, &ids).is_err());
    ids.swap(index, original.vertices.len() - 1);
    edited.indices.drain(..3);
    assert!(restore(&edited, &ids).is_err());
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
    let v = Vmd::read(&to_vmd(t, None, None)?)?;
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

#[test]
fn compact_irregular_morph_ramps_with_a_short_blink() -> Result<()> {
    // フレーム間隔が一定でない直線の途中に、丸め誤差と意図した1コマの変化を含める。
    let mut t = sample();
    let mut points = vec![];
    for frame in [0, 3, 19, 20, 21, 22, 50, 61, 75, 97, 100] {
        let mut value = frame as f32 / 100.;
        match frame {
            3 => value += 0.0000003,
            21 => value += 0.15,
            61 => value -= 0.0000003,
            _ => {}
        }
        points.push((frame, value));
    }
    t.morphs.insert("まばたき".into(), points.clone());
    let v = Vmd::read(&to_vmd(t, None, None)?)?;
    let actual = from_vmd(&model(), &v)?;
    let compact = &actual.morphs["まばたき"];
    assert_eq!(
        compact.iter().map(|k| k.0).collect::<Vec<_>>(),
        [0, 20, 21, 22, 100]
    );
    for f in 0..=100 {
        assert!((weight(compact, f) - weight(&points, f)).abs() <= 1e-6);
    }
    Ok(())
}

#[test]
fn replay_pmx_exposes_all_bones_and_disables_secondary_deformation() -> Result<()> {
    let mut m = Pmx::read(include_bytes!(
        "../../../../tests/fixtures/rust/chain8_ik.pmx"
    ))?;
    let original = m.clone();
    assert!(m.bones.iter().any(|b| b.flags & 0x20 != 0));
    import::replay_rig(&mut m)?;
    let result = Pmx::read(&m.write()?)?;
    assert_eq!(result.vertices.len(), original.vertices.len());
    assert!(result.rigids.is_empty());
    assert_eq!(result.bones.len(), original.bones.len());
    for (b, before) in result.bones.iter().zip(&original.bones) {
        assert_eq!(b.name.text, before.name.text);
        assert_eq!(b.position, before.position);
        assert_eq!(b.parent, before.parent);
        assert_eq!(b.flags, (before.flags & 1) | 0x1e);
        if b.parent >= 0 {
            assert!(b.layer > result.bones[b.parent as usize].layer);
        }
    }
    m.trailing = vec![1; 4];
    assert!(import::replay_rig(&mut m).is_err());
    Ok(())
}

#[test]
fn reduce_baked_keys_checks_translation_and_rotation_at_each_input_time() -> Result<()> {
    let mut t = sample();
    let input: Vec<_> = (0..=120)
        .map(|i| {
            let u = i as f32 / 120.;
            let mut rot = Quat::from_rotation_x(4. * u + if i == 82 { 0.03 } else { 0. });
            if i % 2 != 0 {
                rot = -rot;
            }
            let pos = Vec3::new(
                u,
                if i == 7 { 0.005 } else { 0. },
                if i % 3 == 0 { 0.00001 } else { 0. },
            );
            (i, Pose { pos, rot })
        })
        .collect();
    t.bones.insert("センター".into(), input.clone());
    let limit = reduce::Tolerance::new(0.01, 0.01, 0.08)?;
    let v = Vmd::read(&to_vmd(t, None, Some(limit))?)?;
    assert!(v.bones.len() < input.len() / 3);
    let m = from_vmd(&model(), &v)?;
    let got = &m.bones["センター"];
    for (f, p) in input {
        let q = pose(got, f);
        assert!(q.pos.distance(p.pos) * 80. <= 0.01);
        let diff = (q.rot - p.rot).length().min((q.rot + p.rot).length());
        assert!((4. * (diff / 2.).asin()).to_degrees() <= 0.01);
    }
    Ok(())
}

#[test]
fn budget_prioritizes_rotation_of_parent_with_distant_vertices() -> Result<()> {
    let mut m = model();
    m.bones.truncate(2);
    m.bones[0].parent = -1;
    m.bones[0].position = [0.; 3];
    m.bones[1].parent = 0;
    m.bones[1].position = [0., 10., 0.];
    for v in &mut m.vertices {
        v.position = [0., 10., 0.];
        v.weight_kind = 3;
        v.bones = [0, 1, -1, -1];
        // SDEF の第2ウェイトは 1 - w。省略された値を使わないと全頂点が消える。
        v.weights = [0.; 4];
    }
    let make = || {
        let mut t = Motion::default();
        for b in &m.bones {
            let track = [(0, 0.), (5, 0.2), (20, 0.)].map(|(f, angle)| {
                (
                    f,
                    Pose {
                        pos: Vec3::Y,
                        rot: Quat::from_rotation_x(angle),
                    },
                )
            });
            t.bones.insert(b.name.text.clone(), track.into());
        }
        t
    };
    assert!(reduce::fit(&mut make(), &m, 3).is_err());
    let mut t = make();
    reduce::fit(&mut t, &m, 5)?;
    // 子にだけウェイトがある。親を回転したときに大きく移動する。
    assert_eq!(t.bones[&m.bones[0].name.text][1].0, 5);
    let child = &t.bones[&m.bones[1].name.text];
    assert_eq!((child.len(), child[0].0, child[1].0), (2, 0, 20));
    let v = Vmd::read(&to_vmd(t, None, None)?)?;
    assert_eq!(v.bones.len(), 5);
    let mut constrained = make();
    reduce::constrained::fit(
        &mut constrained,
        &m,
        5,
        reduce::Tolerance::new(1., 20., 0.08)?,
        0.,
    )?;
    assert_eq!(constrained.bones[&m.bones[0].name.text].len(), 3);
    assert_eq!(constrained.bones[&m.bones[1].name.text].len(), 2);
    let strict = reduce::Tolerance::new(1., 1., 0.08)?;
    assert!(reduce::constrained::fit(&mut make(), &m, 5, strict, 0.).is_err());
    let mut full = make();
    reduce::fit(&mut full, &m, 6)?;
    assert_eq!(to_vmd(full, None, None)?, to_vmd(make(), None, None)?);
    Ok(())
}

#[test]
fn joint_weight_protects_unskinned_descendants() -> Result<()> {
    let mut m = model();
    m.bones.resize(3, m.bones[0].clone());
    for (i, b) in m.bones.iter_mut().enumerate() {
        b.name.text = format!("bone{i}");
        b.parent = if i == 2 { 1 } else { -1 };
        b.position = [0., if i == 2 { 20. } else { 0. }, 0.];
    }
    m.vertices.truncate(1);
    let v = &mut m.vertices[0];
    v.bones = [0, -1, -1, -1];
    v.weight_kind = 0;
    v.position = [0., 1., 0.];
    let select = |weight, budget, tol| -> Result<_> {
        let mut t = Motion::default();
        for name in ["bone0", "bone1"] {
            let keys = [(0, 0.), (1, 0.15), (2, 0.)].map(|(frame, angle)| {
                (
                    frame,
                    Pose {
                        pos: Vec3::ZERO,
                        rot: Quat::from_rotation_x(angle),
                    },
                )
            });
            t.bones.insert(name.into(), keys.into());
        }
        reduce::constrained::fit(&mut t, &m, budget, tol, weight)?;
        Ok((t.bones["bone0"].len(), t.bones["bone1"].len()))
    };
    let tol = reduce::Tolerance::new(1., 10., 0.08)?;
    assert_eq!(select(0., 5, tol)?, (3, 2));
    assert_eq!(select(1., 5, tol)?, (2, 3));
    let guard = tol.with_joints(5., 0.08)?;
    assert_eq!(select(0., 5, guard)?, (2, 3));
    assert!(select(0., 4, guard).is_err());
    for mm in [0., -1., f32::NAN, f32::INFINITY] {
        assert!(tol.with_joints(mm, 0.08).is_err());
    }
    Ok(())
}

#[test]
fn joint_limits_include_interpolated_frames_between_sparse_keys() -> Result<()> {
    let mut m = model();
    m.bones.truncate(2);
    m.bones[0].parent = -1;
    m.bones[0].position = [0.; 3];
    m.bones[1].parent = 0;
    m.bones[1].position = [0.; 3];
    for v in &mut m.vertices {
        v.bones = [0, -1, -1, -1];
        v.weight_kind = 0;
    }
    // 親の回転差が最大になる時刻は子が親の原点に重なる。
    // 間の時刻では子が原点から離れるため、入力キー時刻だけの検査では不十分。
    let mut t = Motion::default();
    for (i, b) in m.bones.iter().enumerate() {
        let keys = [(0, 1.), (10, 0.), (20, 1.)].map(|(f, x)| {
            (
                f,
                Pose {
                    pos: if i == 0 {
                        Vec3::ZERO
                    } else {
                        Vec3::Y * x * 10.
                    },
                    rot: if i == 0 {
                        Quat::from_rotation_x((1. - x) * 0.1)
                    } else {
                        Quat::IDENTITY
                    },
                },
            )
        });
        t.bones.insert(b.name.text.clone(), keys.into());
    }
    let limit = reduce::Tolerance::new(1., 10., 0.08)?.with_joints(5., 0.08)?;
    assert!(reduce::constrained::fit(&mut t, &m, 5, limit, 0.).is_err());
    Ok(())
}

#[test]
fn equal_cost_segments_share_remaining_budget() -> Result<()> {
    let mut m = model();
    m.bones.truncate(2);
    m.vertices.truncate(1);
    let v = &mut m.vertices[0];
    v.bones = [0, 1, -1, -1];
    v.weights = [0.5, 0., 0., 0.];
    v.weight_kind = 1;
    let mut t = Motion::default();
    for b in &mut m.bones {
        b.parent = -1;
        let keys = [(0, 0.), (4, 0.01), (7, 0.)].map(|(frame, x)| {
            (
                frame,
                Pose {
                    pos: Vec3::X * x,
                    rot: Quat::IDENTITY,
                },
            )
        });
        t.bones.insert(b.name.text.clone(), keys.into());
    }
    let tol = reduce::Tolerance::new(1., 10., 0.08)?;
    reduce::constrained::fit(&mut t, &m, 5, tol, 1.)?;
    assert_eq!(t.bones.values().map(Vec::len).sum::<usize>(), 5);
    for track in t.bones.values() {
        assert_eq!((track[0].0, track.last().unwrap().0), (0, 7));
    }
    Ok(())
}

#[test]
fn constrained_keys_keep_local_limits_across_irregular_tracks() -> Result<()> {
    let mut m = model();
    let mut original = Motion::default();
    for (j, bone) in m.bones.iter().take(2).enumerate() {
        let keys = (0..165)
            .filter(|i| (i + j) % 7 != 3)
            .map(|i| {
                let p = (i as f32 * 0.19).sin();
                let q = Quat::from_rotation_y(0.45 * p);
                (
                    i as u32 * 3,
                    Pose {
                        pos: Vec3::X * (p + 0.08 * (i as f32 * 1.7).cos()),
                        rot: if i % 2 == 0 { q } else { -q },
                    },
                )
            })
            .collect();
        original.bones.insert(bone.name.text.clone(), keys);
    }
    let mut fitted = Motion {
        bones: original.bones.clone(),
        ..Default::default()
    };
    let limit = reduce::Tolerance::new(12., 4., 0.08)?;
    let curves = reduce::constrained::fit(&mut fitted, &m, 165, limit, 1.)?;
    let count = fitted.bones.values().map(Vec::len).sum::<usize>();
    assert!(count <= 165 && count > 4);
    for (name, source) in &original.bones {
        let reduced = &fitted.bones[name];
        assert_eq!(source[0].0, reduced[0].0);
        assert_eq!(source.last().unwrap().0, reduced.last().unwrap().0);
        for &(f, p) in source {
            let actual = pose(reduced, f);
            assert!(actual.pos.distance(p.pos) * 80. <= 12.001);
            assert!(actual.rot.angle_between(p.rot).abs().to_degrees() <= 4.001);
        }
    }
    assert_eq!(
        Vmd::read(&motion::encode_reduced(fitted, curves)?)?
            .bones
            .len(),
        count
    );
    m.bones[0].parent = 0;
    assert!(reduce::constrained::fit(&mut original, &m, 165, limit, 0.).is_err());
    Ok(())
}

#[test]
fn constrained_keys_preserve_subthreshold_track_and_long_hold() -> Result<()> {
    let m = model();
    let mut t = Motion::default();
    let track = (0..1025)
        .map(|i| {
            (
                i,
                Pose {
                    pos: Vec3::Y * 0.000005,
                    rot: Quat::IDENTITY,
                },
            )
        })
        .collect();
    t.bones.insert(m.bones[0].name.text.clone(), track);
    let limit = reduce::Tolerance::new(0.0001, 0.01, 0.08)?;
    let curves = reduce::constrained::fit(&mut t, &m, 2, limit, 0.)?;
    let keys = Vmd::read(&motion::encode_reduced(t, curves)?)?.bones;
    assert_eq!(keys.len(), 2);
    assert_eq!((keys[0].frame, keys[1].frame), (0, 1024));
    Ok(())
}

#[test]
fn reduce_requires_valid_limits_and_preserves_small_rotations() -> Result<()> {
    for (mm, deg) in [
        (0., 0.1),
        (1., -1.),
        (1., 181.),
        (1., f32::NAN),
        (f32::INFINITY, 1.),
    ] {
        assert!(reduce::Tolerance::new(mm, deg, 0.08).is_err());
    }
    let limit = reduce::Tolerance::new(0.01, 0.001, 0.08)?;
    let mut t = Motion::default();
    let key = |x, rot| {
        (
            0,
            Pose {
                pos: Vec3::X * x,
                rot,
            },
        )
    };
    t.bones
        .insert("左腕".into(), vec![key(0.0001, -Quat::IDENTITY)]);
    t.bones
        .insert("右腕".into(), vec![key(0., Quat::from_rotation_x(0.0001))]);
    let v = Vmd::read(&to_vmd(t, None, Some(limit))?)?;
    assert_eq!(v.bones.len(), 1);
    assert_eq!(v.bones[0].name.text, "右腕");
    assert!(to_vmd(sample(), Some(Path::new("unused")), Some(limit)).is_err());
    Ok(())
}

fn camera_fixture() -> Result<Vmd> {
    use mds_formats::vmd::CameraKey;
    let mut v = Vmd::read(&to_vmd(Motion::default(), None, None)?)?;
    let a = CameraKey {
        frame: 0,
        eye: [2., 1., 0.],
        target: [0., 0., 0.],
        distance: -4.,
        interpolation: std::array::from_fn(|i| if i % 2 == 0 { 20 } else { 107 }),
        fov: 45,
        perspective: 0,
    };
    let mut b = CameraKey {
        frame: 10,
        eye: [-1., 3., 0.],
        target: [0.1, 0.7, -0.3],
        distance: -10.,
        fov: 52,
        ..a.clone()
    };
    b.interpolation[0..4].copy_from_slice(&[5, 65, 75, 123]);
    v.cameras = Some(vec![b, a]); // VMD の格納順は時刻順とは限らない。
    Ok(v)
}

#[test]
fn perspective_camera_roundtrip_and_edit() -> Result<()> {
    let v = camera_fixture()?;
    let t = Motion {
        camera: camera::sample(&v)?,
        camera_controls: camera::controls(&v)?,
        ..Default::default()
    };
    assert_eq!(t.camera.len(), 11);
    assert_eq!(t.camera[0].lens, Vec3::new(2., 1., -4.));
    assert_eq!(t.camera[5].fov, 48.5);
    let pivot = t.camera[5].lens - t.camera[5].rotation * Vec3::Z * t.camera[5].distance;
    assert!(pivot.x < 0.49 && (pivot.y - 2.).abs() < 1e-5);
    let bytes = export::encode(&model(), &t, Path::new("."), 0.08, None)?;
    let decode = || import::decode(&bytes, 0.08, 0, Contents::Animation, false).map(|(_, t, _)| t);
    let mut back = decode()?;
    assert_eq!(back.camera.len(), 11);
    for (a, b) in t.camera.iter().zip(&back.camera) {
        assert!(a.lens.abs_diff_eq(b.lens, 1e-5));
        assert!(a.rotation.dot(b.rotation).abs() > 0.999999);
        assert_eq!(a.fov, b.fov);
        assert_eq!(a.distance, b.distance);
    }
    let restored = Vmd::read(&to_vmd(decode()?, None, None)?)?;
    let keys = restored.cameras.as_ref().unwrap();
    assert_eq!(keys.len(), 2);
    assert_eq!(keys[0].frame, 10);
    assert_eq!(keys[0].interpolation[..4], [5, 65, 75, 123]);
    assert_eq!(camera::sample(&restored)?[5].fov, 48.5);
    assert!(restored.model_name.text.starts_with("カメラ・照明"));
    // 補間情報で GLB 上の実際の変更を消さない。
    back.camera[4].lens.x += 0.75;
    back.camera[3].fov = 58.;
    let edited = Vmd::read(&to_vmd(back, None, None)?)?;
    let output = camera::sample(&edited)?;
    assert_eq!(output[3].fov, 58.);
    assert!((output[4].lens.x - t.camera[4].lens.x - 0.75).abs() < 1e-5);
    assert!(output[9].lens.abs_diff_eq(t.camera[9].lens, 1e-5));
    Ok(())
}

#[test]
fn pmm_camera_uses_next_key_across_cut_and_holds_after_end() -> Result<()> {
    use mds_formats::{key_pool::KeyPool, pmm::CameraKey};
    use mds_scene::track::{evaluate_camera, CameraMode};
    let mut scene = mds_formats::pmm::Pmm::read(include_bytes!(
        "../../../../tests/fixtures/rust/camera3.pmm"
    ))?;
    let head = CameraKey {
        next: 4,
        distance: -6.,
        parent_model: -1,
        fov: 36,
        ..CameraKey::default()
    };
    scene.camera = KeyPool::new(10, vec![head]).unwrap();
    scene.camera.insert(
        4,
        CameraKey {
            frame: 10,
            parent_model: -1,
            distance: -12.,
            fov: 51,
            eye: [6., 0., 0.],
            interpolation: [[5; 6], [75; 6], [65; 6], [123; 6]],
            ..CameraKey::default()
        },
    );
    for end in [0, 6, 15] {
        let (samples, keys) = camera::bake_pmm(&scene, end)?;
        assert_eq!(samples.len(), end as usize + 1);
        for (f, sample) in samples.iter().enumerate() {
            let c = evaluate_camera(&scene.camera, f as f64, CameraMode::Seek).unwrap();
            assert_eq!(sample.lens, Vec3::new(c.position[0], 0., c.distance));
            assert_eq!(sample.fov, c.fov);
        }
        let motion = Motion {
            camera: samples,
            camera_controls: keys,
            ..Motion::default()
        };
        let v = Vmd::read(&to_vmd(motion, None, None)?)?;
        let count = v.cameras.as_ref().unwrap().len();
        assert_eq!(
            count,
            match end {
                0 => 1,
                6 => 7,
                _ => 2,
            }
        );
    }
    scene.camera.heads_mut()[0].parent_model = 0;
    assert!(camera::bake_pmm(&scene, 5).is_err());
    Ok(())
}

#[test]
fn trim_rebases_tracks_and_handles_boundaries() -> Result<()> {
    let v = camera_fixture()?;
    let mut t = sample();
    let before = sample();
    t.camera = camera::sample(&v)?;
    t.camera_controls = camera::controls(&v)?;
    let original_camera = t.camera.clone();
    assert!(t.trim(7, 5).is_err());
    assert!(t.trim(0, 11).is_err());
    t.trim(2, 7)?;
    let out = Vmd::read(&to_vmd(t, None, None)?)?;
    let camera = camera::sample(&out)?;
    assert_eq!(camera.len(), 6);
    let after = from_vmd(&model(), &out)?;
    for f in 0..=5 {
        let a = pose(&before.bones["センター"], f + 2);
        let b = pose(&after.bones["センター"], f);
        assert!(a.pos.distance(b.pos) < 1e-5);
        assert!(a.rot.dot(b.rot).abs() > 0.99999);
        let x = weight(&before.morphs["まばたき"], f + 2);
        let y = weight(&after.morphs["まばたき"], f);
        assert!((x - y).abs() < 1e-6);
        let c = &original_camera[f as usize + 2];
        assert!(c.lens.distance(camera[f as usize].lens) < 1e-4);
        assert_eq!(c.fov.round(), camera[f as usize].fov);
    }
    let mut one = sample();
    one.trim(3, 3)?;
    assert_eq!(one.bones["センター"].len(), 1);
    assert_eq!(one.morphs["まばたき"].len(), 1);
    Ok(())
}

#[test]
fn cli_splits_model_and_camera_from_one_clip() -> Result<()> {
    let mut t = sample();
    let v = camera_fixture()?;
    t.camera = camera::sample(&v)?;
    t.camera_controls = camera::controls(&v)?;
    let bytes = export::encode(&model(), &t, Path::new("."), 0.08, None)?;
    let root = std::env::temp_dir().join(format!("mds-tracks-{}", std::process::id()));
    fs::create_dir(&root)?;
    let src = root.join("scene.glb");
    let dst = root.join("split.vmd");
    save(&src, &bytes)?;
    let convert = |opts: &[&str]| {
        let mut args = vec![src.display().to_string(), dst.display().to_string()];
        args.extend(opts.iter().map(|v| v.to_string()));
        run(&args)
    };
    assert!(convert(&["--tracks", "invalid"]).is_err());
    assert!(convert(&["--interpolation", "bezier"]).is_err());
    assert!(convert(&[
        "--bone-keys",
        "2",
        "--position-mm",
        "2",
        "--rotation-deg",
        "2",
        "--interpolation",
        "cubic"
    ])
    .is_err());
    assert!(convert(&["--frames", "2-1"]).is_err());
    assert!(convert(&["--frames", "99"]).is_err());
    assert!(convert(&["--position-mm", "1"]).is_err());
    assert!(convert(&["--bone-keys", "0"]).is_err());
    assert!(convert(&["--bone-keys", "600001"]).is_err());
    assert!(convert(&["--bone-keys", "1"]).is_err());
    assert!(convert(&["--bone-keys", "500", "--tracks", "camera"]).is_err());
    assert!(convert(&["--bone-keys", "500", "--original", "test.vmd"]).is_err());
    assert!(convert(&["--bone-keys", "500", "--position-mm", "2"]).is_err());
    assert!(convert(&["--joint-weight", "1"]).is_err());
    assert!(convert(&["--joint-mm", "1"]).is_err());
    assert!(convert(&["--bone-keys", "2", "--joint-weight", "1"]).is_err());
    for weight in ["-1", "inf", "NaN", "bad"] {
        assert!(convert(&[
            "--bone-keys",
            "2",
            "--position-mm",
            "2",
            "--rotation-deg",
            "2",
            "--joint-weight",
            weight
        ])
        .is_err());
    }
    assert!(convert(&[
        "--tracks",
        "camera",
        "--position-mm",
        "1",
        "--rotation-deg",
        "2"
    ])
    .is_err());
    assert!(!dst.exists());
    convert(&[
        "--bone-keys",
        "2",
        "--position-mm",
        "2",
        "--rotation-deg",
        "2",
        "--joint-weight",
        "1",
        "--joint-mm",
        "2",
    ])?;
    let default_result = load(&dst)?;
    fs::remove_file(&dst)?;
    let run_mode = |mode: &str| {
        convert(&[
            "--bone-keys",
            "2",
            "--position-mm",
            "2",
            "--rotation-deg",
            "2",
            "--joint-weight",
            "1",
            "--joint-mm",
            "2",
            "--interpolation",
            mode,
        ])
    };
    run_mode("linear")?;
    assert_eq!(load(&dst)?, default_result);
    fs::remove_file(&dst)?;
    run_mode("bezier")?;
    let bounded = Vmd::read(&load(&dst)?)?;
    assert_eq!(bounded.bones.len(), 2);
    assert!(!bounded.morphs.is_empty());
    assert!(!bounded.cameras.unwrap().is_empty());
    fs::remove_file(&dst)?;
    convert(&["--bone-keys", "2", "--frames", "1-5"])?;
    let limited = Vmd::read(&load(&dst)?)?;
    assert_eq!(limited.bones.len(), 2);
    assert_eq!((limited.bones[0].frame, limited.bones[1].frame), (0, 4));
    assert!(!limited.morphs.is_empty());
    assert!(!limited.cameras.unwrap().is_empty());
    fs::remove_file(&dst)?;
    convert(&["--tracks", "camera"])?;
    let camera = Vmd::read(&load(&dst)?)?;
    assert!(camera.bones.is_empty() && camera.morphs.is_empty());
    assert_eq!(camera.cameras.unwrap().len(), 2);
    fs::remove_file(&dst)?;
    convert(&["--tracks", "model", "--frames", "2-6"])?;
    let model = Vmd::read(&load(&dst)?)?;
    assert!(model.cameras.unwrap().is_empty());
    for frames in [
        model.bones.iter().map(|k| k.frame).collect::<Vec<_>>(),
        model.morphs.iter().map(|k| k.frame).collect::<Vec<_>>(),
    ] {
        assert_eq!(frames.first(), Some(&0));
        assert_eq!(frames.last(), Some(&4));
    }
    fs::remove_file(src)?;
    fs::remove_file(dst)?;
    fs::remove_dir(root)?;
    Ok(())
}
#[test]
fn camera_edit_preserves_other_intervals() -> Result<()> {
    let mut v = camera_fixture()?;
    let keys = v.cameras.as_mut().unwrap();
    keys[0].target[1] += std::f32::consts::TAU;
    let mut last = keys[0].clone();
    last.frame = 20;
    last.fov = 59;
    last.target[1] += 0.25;
    keys.push(last);
    let mut samples = camera::sample(&v)?;
    samples[4].fov = 72.;
    camera::write(&mut v, &samples, None, false)?;
    let result = camera::sample(&v)?;
    assert_eq!(v.cameras.as_ref().unwrap().len(), 12);
    assert_eq!(result[4].fov, 72.);
    for (a, b) in result[10..].iter().zip(&samples[10..]) {
        assert_eq!(a.lens, b.lens);
        assert_eq!(a.rotation, b.rotation);
        assert_eq!(a.fov, b.fov);
    }
    Ok(())
}

#[test]
fn camera_rejects_invalid_samples_and_unsupported_projections() -> Result<()> {
    let tr = [(0, Vec3::ZERO)];
    let r = [(0, Quat::IDENTITY)];
    for bad in ["[]", "[[1,0]]", "[[1,180]]", "[[1,null]]", "[[1,2,3]]"] {
        assert!(camera::rebuild(bad, &tr, &r).is_err());
    }
    assert!(camera::rebuild("[[1,60]]", &[(1, Vec3::ZERO)], &r).is_err());
    for variant in 0..5 {
        let mut v = camera_fixture()?;
        let k = &mut v.cameras.as_mut().unwrap()[0];
        match variant {
            0 => k.frame = 0,
            1 => k.frame = u32::MAX,
            2 => k.eye[0] = f32::NAN,
            3 => k.perspective = 1,
            _ => k.distance = f32::INFINITY,
        }
        assert!(camera::sample(&v).is_err());
    }
    let mut v = camera_fixture()?;
    let source = v.write()?;
    let sample = camera::sample(&v)?;
    camera::write(&mut v, &sample, None, false)?;
    assert_eq!(source, v.write()?);

    // GLB の extras を保持したまま平行投影へ変更した場合も、透視カメラとして扱わない。
    let motion = Motion {
        camera: sample,
        ..Default::default()
    };
    let glb = export::encode(&model(), &motion, Path::new("."), 0.08, None)?;
    let mut root: Value = serde_json::from_slice(&container::unpack(&glb)?)?;
    root["cameras"][0] = json!({
        "type": "orthographic",
        "orthographic": { "xmag": 1.0, "ymag": 1.0, "znear": 0.01, "zfar": 500.0 }
    });
    let glb = container::pack(Path::new("test.gltf"), &serde_json::to_vec(&root)?)?;
    let result = import::decode(&glb, 0.08, 0, Contents::Animation, false);
    assert!(result.err().unwrap().to_string().contains("透視投影"));
    Ok(())
}

#[test]
fn bezier_reduction_preserves_four_independent_axes_after_vmd_reload() -> Result<()> {
    let model = model();
    let name = &model.bones[0].name.text;
    let curve = [
        42, 42, 20, 42, 10, 84, 20, 14, 85, 85, 107, 85, 42, 119, 107, 62,
    ];
    let mut original = Vec::new();
    for f in 0..=8 {
        let t = f as f32 / 8.;
        let ease = |i| {
            if f == 0 || f == 8 {
                t
            } else {
                mds_scene::curve::bone_ease(&curve, i, t)
            }
        };
        let rot = Quat::from_rotation_x(0.3 * ease(3));
        original.push((
            f,
            Pose {
                pos: Vec3::new(ease(0), -ease(1), ease(2)),
                rot: if f % 2 == 0 { rot } else { -rot },
            },
        ));
    }
    let make = || {
        let mut m = Motion::default();
        m.bones.insert(name.clone(), original.clone());
        m
    };
    let mut tol = reduce::Tolerance::new(0.75, 0.1, 0.08)?;
    assert!(reduce::constrained::fit(&mut make(), &model, 2, tol, 0.).is_err());
    tol.bezier = true;
    let mut fitted = make();
    let curves = reduce::constrained::fit(&mut fitted, &model, 2, tol, 0.)?;
    let v = Vmd::read(&motion::encode_reduced(fitted, curves)?)?;
    assert_eq!(v.bones.len(), 2);
    let c = v.bones[1].interpolation;
    for j in 0..4 {
        for r in 0..4 {
            assert_eq!(c[j * 16 + r * 4], c[r * 4 + j]);
        }
        assert!(c[j * 16 + 4] <= c[j * 16 + 12] && c[j * 16 + 12] <= 127);
    }
    assert!(c[4] < c[0] && c[20] > c[16] && c[36] == c[32] && c[52] < c[48]);
    let reloaded = from_vmd(&model, &v)?;
    for (f, p) in original {
        let a = pose(&reloaded.bones[name], f);
        assert!(a.pos.distance(p.pos) * 80. <= 0.75);
        assert!(a.rot.angle_between(p.rot).to_degrees() < 0.1);
    }
    Ok(())
}

#[test]
fn bezier_joint_limit_checks_the_quantized_curve() -> Result<()> {
    let mut m = model();
    m.bones.truncate(2);
    m.bones[0].parent = -1;
    m.bones[0].position = [0.; 3];
    m.bones[1].parent = 0;
    m.bones[1].position = [0., 15., 0.];
    for v in &mut m.vertices {
        v.weight_kind = 0;
        v.bones = [1, -1, -1, -1];
        v.weights = [1., 0., 0., 0.];
    }
    let name = &m.bones[0].name.text;
    let make = |y: f32| {
        let mut t = Motion::default();
        t.bones.insert(
            name.clone(),
            [0., y, 1.]
                .into_iter()
                .enumerate()
                .map(|(f, w)| {
                    (
                        f as u32,
                        Pose {
                            pos: Vec3::ZERO,
                            rot: Quat::from_rotation_x(0.2 * w),
                        },
                    )
                })
                .collect(),
        );
        t
    };
    let mut tol = reduce::Tolerance::new(1., 8., 0.08)?.with_joints(0.7, 0.08)?;
    assert!(reduce::constrained::fit(&mut make(0.25), &m, 2, tol, 1.).is_err());
    tol.bezier = true;
    let mut t = make(0.25);
    let curves = reduce::constrained::fit(&mut t, &m, 2, tol, 1.)?;
    let result = from_vmd(&m, &Vmd::read(&motion::encode_reduced(t, curves)?)?)?;
    let r = pose(&result.bones[name], 1).rot;
    let p = Vec3::from(m.bones[1].position);
    assert!((r * p).distance(Quat::from_rotation_x(0.05) * p) * 80. <= 0.7);
    // 端点の間に収まらない折り返しは、許容差を緩めず中間キーを必要とする。
    assert!(reduce::constrained::fit(&mut make(1.2), &m, 2, tol, 1.).is_err());
    let mut t = make(0.5);
    let curves = reduce::constrained::fit(&mut t, &m, 2, tol, 1.)?;
    let v = Vmd::read(&motion::encode_reduced(t, curves)?)?;
    assert_eq!(v.bones.len(), 2);
    assert_eq!(v.bones[1].interpolation[48], v.bones[1].interpolation[52]);
    Ok(())
}

#[test]
fn bezier_fitting_keeps_sparse_intervals_linear_and_checks_integer_frames() -> Result<()> {
    let m = model();
    let mut t = Motion::default();
    t.bones.insert(
        m.bones[0].name.text.clone(),
        [(0, 0.), (3, 0.26), (6, 1.)]
            .map(|(f, x)| {
                (
                    f,
                    Pose {
                        pos: Vec3::X * x,
                        rot: Quat::IDENTITY,
                    },
                )
            })
            .into(),
    );
    let mut tol = reduce::Tolerance::new(20., 5., 0.08)?;
    tol.bezier = true;
    let curves = reduce::constrained::fit(&mut t, &m, 2, tol, 1.)?;
    let v = Vmd::read(&motion::encode_reduced(t, curves)?)?;
    assert_eq!(v.bones.len(), 2);
    assert_eq!(v.bones[1].interpolation, v.bones[0].interpolation);
    Ok(())
}

#[test]
fn vmd_curve_bytes_cannot_accidentally_disable_physics() {
    let c = [
        20, 42, 99, 15, 20, 44, 12, 23, 107, 85, 119, 58, 107, 118, 121, 94,
    ];
    let bytes = reduce::bezier::pack(Some(&c));
    assert_eq!(&bytes[2..4], &[0, 0]);
    for i in 0..16 {
        assert_eq!(bytes[(i % 4) * 16 + (i / 4) * 4], c[i]);
    }
}

#[test]
fn protected_range_retains_existing_keys_on_every_moving_track() -> Result<()> {
    let m = model();
    let make = || {
        let mut t = Motion::default();
        for (bone, frames) in m
            .bones
            .iter()
            .zip([vec![0, 2, 3, 4, 6, 10], vec![0, 3, 6, 10]])
        {
            let keys = frames
                .into_iter()
                .map(|f| {
                    (
                        f,
                        Pose {
                            pos: Vec3::X * (f as f32 + 1.),
                            rot: Quat::IDENTITY,
                        },
                    )
                })
                .collect();
            t.bones.insert(bone.name.text.clone(), keys);
        }
        t
    };
    let base = reduce::Tolerance::new(10., 10., 0.08)?;
    let mut plain = make();
    reduce::constrained::fit(&mut plain, &m, 4, base, 0.)?;
    for bezier in [false, true] {
        let mut tol = base.with_kept_frames("2-4")?.with_joints(2., 0.08)?;
        tol.bezier = bezier;
        let mut t = make();
        let curves = reduce::constrained::fit(&mut t, &m, 8, tol, 0.)?;
        let times = |ix: usize| {
            t.bones[&m.bones[ix].name.text]
                .iter()
                .map(|q| q.0)
                .collect::<Vec<_>>()
        };
        assert_eq!(times(0), [0, 2, 3, 4, 10]);
        assert_eq!(times(1), [0, 3, 10]);
        let v = Vmd::read(&motion::encode_reduced(t, curves)?)?;
        assert_eq!(v.bones.len(), 8);
        assert!(reduce::constrained::fit(&mut make(), &m, 7, tol, 0.).is_err());
    }
    // 保護区間に対応する入力キーがない場合や指定が範囲外の場合、間引きが
    // 不要な場合でも誤った指定に気付けるようにする。
    for range in ["9-4", "1-", "-4", "not-a-frame", "1-3-4", "0-4294967296"] {
        assert!(base.with_kept_frames(range).is_err(), "{range}");
    }
    for range in ["5-5", "4-11"] {
        assert!(
            reduce::constrained::fit(&mut make(), &m, 100, base.with_kept_frames(range)?, 0.)
                .is_err()
        );
    }
    assert!(
        reduce::constrained::fit(&mut make(), &m, 3, base.with_kept_frames("2-4")?, 0.).is_err()
    );
    Ok(())
}

#[test]
fn protected_frame_uses_time_after_trimming() -> Result<()> {
    let m = model();
    let mut t = Motion::default();
    let name = m.bones[0].name.text.clone();
    t.bones.insert(
        name.clone(),
        (0..=20)
            .map(|i| {
                (
                    i,
                    Pose {
                        pos: Vec3::Y * i as f32,
                        rot: Quat::IDENTITY,
                    },
                )
            })
            .collect(),
    );
    t.trim(10, 20)?;
    let tol = reduce::Tolerance::new(1., 5., 0.08)?.with_kept_frames("4-4")?;
    reduce::constrained::fit(&mut t, &m, 3, tol, 0.)?;
    let track = &t.bones[&name];
    assert_eq!(track.iter().map(|k| k.0).collect::<Vec<_>>(), [0, 4, 10]);
    assert_eq!(track[1].1.pos, Vec3::Y * 14.);
    Ok(())
}
