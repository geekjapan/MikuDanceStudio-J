//! モデル読み込みで作る CP932 の写しと、保存する PMM の固定長パス。
use mds_doc::{Command, Document, ModelFile};
use mds_formats::{pmm::Pmm, pmx::Pmx};

fn model(utf8: bool) -> Vec<u8> {
    let mut p = Pmx::read(include_bytes!("../../../../tests/fixtures/rust/morph4.pmx")).unwrap();
    p.globals[0] = u8::from(utf8);
    p.name.text = "初音ミク".into();
    p.comment.text = "日本語と😀を含む本文".into();
    p.bones[0].name.text = "初音".repeat(5);
    p.morphs[0].name.text = "表情".into();

    let mut texts = vec![
        &mut p.name,
        &mut p.name_en,
        &mut p.comment,
        &mut p.comment_en,
    ];
    texts.extend(&mut p.textures);
    for m in &mut p.materials {
        texts.extend([&mut m.name, &mut m.name_en, &mut m.memo]);
    }
    for b in &mut p.bones {
        texts.extend([&mut b.name, &mut b.name_en]);
    }
    for m in &mut p.morphs {
        texts.extend([&mut m.name, &mut m.name_en]);
    }
    for f in &mut p.frames {
        texts.extend([&mut f.name, &mut f.name_en]);
    }
    for r in &mut p.rigids {
        texts.extend([&mut r.name, &mut r.name_en]);
    }
    for j in p.joints.iter_mut().flatten() {
        texts.extend([&mut j.name, &mut j.name_en]);
    }
    for field in texts {
        field.raw = if utf8 {
            field.text.as_bytes().to_vec()
        } else {
            field
                .text
                .encode_utf16()
                .flat_map(u16::to_le_bytes)
                .collect()
        };
    }
    p.write().unwrap()
}

#[test]
fn both_pmx_encodings_keep_the_original_and_save_cp932_mirrors() {
    for utf8 in [false, true] {
        let data = model(utf8);
        let mut doc = Document::startup();
        doc.apply(Command::LoadModel {
            path: "音.pmx".into(),
            data: data.clone(),
        })
        .unwrap();
        let ModelFile::Pmx(loaded) = &doc.models[0] else {
            panic!("PMX")
        };
        assert_eq!(loaded.comment.text, "日本語と😀を含む本文");
        assert_eq!(loaded.write().unwrap(), data);
        let saved = Pmm::read(&doc.save().unwrap()).unwrap();
        let m = &saved.models[0];
        assert_eq!(m.name.raw, b"\x8f\x89\x89\xb9\x83\x7e\x83\x4e");
        assert_eq!(m.bone_names[0].raw, b"\x8f\x89\x89\xb9".repeat(5)[..19]);
        assert_eq!(m.morph_names[0].raw, b"\x95\x5c\x8f\xee");
        assert_eq!(&m.path.raw[..7], b"\x89\xb9.pmx\0");
    }
}

#[test]
fn empty_path_retains_the_previous_pmm_buffer() {
    let mut doc = Document::startup();
    for path in ["long-name.pmx", "short.pmx"] {
        doc.apply(Command::LoadModel {
            path: path.into(),
            data: model(true),
        })
        .unwrap();
    }
    doc.apply(Command::SetModelPath {
        slot: 1,
        path: String::new(),
    })
    .unwrap();
    let saved = Pmm::read(&doc.save().unwrap()).unwrap();
    assert_eq!(saved.models[0].path.raw, saved.models[1].path.raw);
    assert_eq!(saved.models[0].path.text, "long-name.pmx");

    #[cfg(not(windows))]
    {
        doc.apply(Command::SetModelPath {
            slot: 1,
            path: "ABC😀.pmx".into(),
        })
        .unwrap();
        assert_eq!(doc.pmm.models[1].path.text, "ABC😀.pmx");
        let saved = Pmm::read(&doc.save().unwrap()).unwrap();
        assert_eq!(&saved.models[1].path.raw[..14], b"\0BCg-name.pmx\0");
    }
}
