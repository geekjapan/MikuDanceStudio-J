use super::*;
use gltf::{
    animation::util::ReadOutputs,
    mesh::{Mode, Semantic},
    Document,
};

type Images = Vec<(String, Vec<u8>)>;
pub fn decode(
    bytes: &[u8],
    s: f32,
    clip: usize,
    geometry: bool,
    vrm_file: bool,
) -> Result<(Pmx, Motion, Images)> {
    let glb = gltf::binary::Glb::from_slice(bytes)?;
    let mut raw: Value = serde_json::from_slice(&glb.json)?;
    let aliases = vrm::aliases(&mut raw, vrm_file)?;
    let doc = Document::from_json(serde_json::from_value(raw.clone())?)?;
    let bin = glb.bin.context("GLBのBINがありません")?;
    let buffer = doc.buffers().next().context("バッファなし")?;
    ensure!(
        doc.buffers().len() == 1
            && matches!(buffer.source(), gltf::buffer::Source::Bin)
            && buffer.length() <= bin.len(),
        "埋め込みBINのみ対応"
    );
    let bin = &bin[..buffer.length()];
    for v in doc.views() {
        ensure!(
            v.offset()
                .checked_add(v.length())
                .is_some_and(|e| e <= bin.len()),
            "bufferView範囲外"
        );
    }
    for a in doc.accessors() {
        ensure!(a.count() > 0 && a.count() <= LIMIT, "無効なアクセサ");
        if let Some(sparse) = a.sparse() {
            let count = sparse.count();
            ensure!(count > 0 && count <= a.count(), "sparse要素数異常");
            let ix = sparse.indices();
            let data = sparse.values();
            let width = ix.index_type().size();
            ensure!(
                ix.view().stride().is_none()
                    && data.view().stride().is_none()
                    && ix
                        .offset()
                        .checked_add(count * width)
                        .is_some_and(|n| n <= ix.view().length())
                    && data
                        .offset()
                        .checked_add(count * a.size())
                        .is_some_and(|n| n <= data.view().length()),
                "sparse範囲外"
            );
            let start = ix.view().offset() + ix.offset();
            let mut last = None;
            for chunk in bin[start..start + count * width].chunks_exact(width) {
                let mut bytes = [0; 4];
                bytes[..width].copy_from_slice(chunk);
                let idx = u32::from_le_bytes(bytes) as usize;
                ensure!(
                    idx < a.count() && last.is_none_or(|v| v < idx),
                    "sparseインデックス異常"
                );
                last = Some(idx);
            }
        }
        if let Some(v) = a.view() {
            let stride = v.stride().unwrap_or(a.size());
            ensure!(
                stride >= a.size()
                    && stride <= 252
                    && a.offset() <= v.length()
                    && (a.count() - 1) * stride + a.size() <= v.length() - a.offset(),
                "アクセサ範囲外"
            );
        } else {
            ensure!(a.sparse().is_some(), "bufferViewなし");
        }
    }
    let meshes: Vec<_> = doc.nodes().filter(|n| n.mesh().is_some()).collect();
    ensure!(meshes.len() == 1, "単一のメッシュノードが必要です");
    let node = &meshes[0];
    let mesh = node.mesh().unwrap();
    let mut model = Pmx {
        version: 2.,
        globals: [0, 0, 4, 4, 4, 4, 4, 4],
        name: text(mesh.name().unwrap_or("Model")),
        name_en: text(""),
        comment: text(""),
        comment_en: text(""),
        vertices: vec![],
        indices: vec![],
        textures: vec![],
        materials: vec![],
        bones: vec![],
        morphs: vec![],
        frames: vec![],
        rigids: vec![],
        joints: None,
        trailing: vec![0; 4],
    };
    let mut parent = vec![None; doc.nodes().len()];
    let locals: Vec<_> = doc
        .nodes()
        .map(|n| Mat4::from_cols_array_2d(&n.transform().matrix()))
        .collect();
    for n in doc.nodes() {
        for c in n.children() {
            ensure!(
                parent[c.index()].replace(n.index()).is_none(),
                "複数の親ノード"
            )
        }
    }
    let mut world = vec![];
    for i in 0..locals.len() {
        let mut t = locals[i];
        let mut j = parent[i];
        let mut depth = 0;
        while let Some(k) = j {
            depth += 1;
            ensure!(depth <= 512, "循環または階層過大");
            t = locals[k] * t;
            j = parent[k];
        }
        ensure!(
            t.is_finite() && t.determinant().abs() > 1e-12,
            "不正なノード変換"
        );
        world.push(t);
    }
    let mut mapping = HashMap::new();
    let mut transform = world[node.index()];
    if let Some(skin) = node.skin() {
        ensure!(skin.joints().len() <= 65535, "ボーン数過大");
        for (i, j) in skin.joints().enumerate() {
            ensure!(mapping.insert(j.index(), i).is_none(), "重複ジョイント");
        }
        if let Some(matrices) = skin.reader(|_| Some(bin)).read_inverse_bind_matrices() {
            ensure!(matrices.len() == skin.joints().len(), "逆バインド数不一致");
            for (i, (j, x)) in skin.joints().zip(matrices).enumerate() {
                let bind = world[j.index()] * Mat4::from_cols_array_2d(&x);
                if i == 0 {
                    transform = bind;
                }
                ensure!(
                    bind.abs_diff_eq(transform, 0.002),
                    "レスト姿勢とバインド姿勢が異なります"
                );
            }
        }
        for (i, j) in skin.joints().enumerate() {
            let mut p = parent[j.index()];
            while let Some(k) = p {
                if mapping.contains_key(&k) {
                    break;
                }
                p = parent[k];
            }
            let name = aliases
                .get(&j.index())
                .cloned()
                .or_else(|| j.name().map(String::from))
                .unwrap_or_else(|| format!("bone{i}"));
            model.bones.push(bone(
                &name,
                reflect(world[j.index()].w_axis.truncate()) / s,
                p.map_or(-1, |j| mapping[&j] as i32),
            ));
        }
    } else {
        model.bones.push(bone("センター", Vec3::ZERO, -1));
    }
    verify(&model)?;
    let mut names = vec![];
    let mut images = vec![];
    let count = mesh
        .primitives()
        .next()
        .context("メッシュが空です")?
        .morph_targets()
        .len();
    for i in 0..count {
        let name = raw["meshes"][mesh.index()]["extras"]["targetNames"][i]
            .as_str()
            .map(String::from)
            .unwrap_or_else(|| format!("morph{i}"));
        ensure!(!names.contains(&name), "重複モーフ名");
        names.push(name.clone());
        model.morphs.push(Morph {
            name: text(&name),
            name_en: text(""),
            panel: 4,
            kind: 1,
            offsets: Offsets::Vertex(vec![]),
        });
    }
    let mut motion = if geometry {
        read_mesh(&mesh, bin, transform, s, &mut model, &mut images)?;
        model.frames.push(DisplayFrame {
            name: text("Root"),
            name_en: text("Root"),
            special: 1,
            entries: vec![(0, 0)],
        });
        model.frames.push(DisplayFrame {
            name: text("表情"),
            name_en: text("Exp"),
            special: 1,
            entries: (0..count).map(|i| (1, i as i32)).collect(),
        });
        model.frames.push(DisplayFrame {
            name: text("ボーン"),
            name_en: text("Bones"),
            special: 0,
            entries: (1..model.bones.len()).map(|i| (0, i as i32)).collect(),
        });

        Motion::default()
    } else {
        if doc.animations().len() > 1 {
            eprintln!("複数のアニメーションのうち {clip} を使用します")
        }
        let mut t = Motion::default();
        let anim = doc
            .animations()
            .nth(clip)
            .context("指定アニメーションなし")?;
        let mut tr = HashMap::new();
        let mut rot = HashMap::new();
        let mut budget = 0;
        let mut seen = HashSet::new();
        for ch in anim.channels() {
            let id = ch.target().node().index();
            ensure!(
                seen.insert((id, ch.target().property() as u8)),
                "同一ノードの重複アニメーション"
            );
            ensure!(
                ch.sampler().input().data_type() == gltf::accessor::DataType::F32
                    && ch.sampler().input().dimensions() == gltf::accessor::Dimensions::Scalar,
                "時刻形式が不正です"
            );
            let read = ch.reader(|_| Some(bin));
            ensure!(
                ch.sampler().interpolation() != gltf::animation::Interpolation::CubicSpline,
                "CUBICSPLINEはBlenderでベイクしてください"
            );
            let step = ch.sampler().interpolation() == gltf::animation::Interpolation::Step;
            let times = read.read_inputs().context("時間なし")?.collect::<Vec<_>>();
            ensure!(
                times.iter().all(|t| t.is_finite() && *t >= 0. && *t <= 1e5)
                    && times.windows(2).all(|p| p[0] < p[1]),
                "不正な時刻"
            );
            let k = times.len();
            budget += k;
            ensure!(budget <= LIMIT, "キー数過大");
            let frames = times
                .iter()
                .map(|t| (t * 30.).round() as u32)
                .collect::<Vec<_>>();
            ensure!(
                frames.windows(2).all(|p| p[0] < p[1]),
                "30fps変換で同一フレームに重なるキーがあります"
            );
            let intervals = |i: usize| {
                if step && i + 1 < k && frames[i + 1] > frames[i] + 1 {
                    vec![frames[i], frames[i + 1] - 1]
                } else {
                    vec![frames[i]]
                }
            };
            match read.read_outputs().context("出力なし")? {
                ReadOutputs::MorphTargetWeights(w) => {
                    ensure!(id == node.index() && k * count <= LIMIT, "モーフ対象不一致");
                    let data = w.into_f32().collect::<Vec<_>>();
                    ensure!(
                        data.len() == k * count && data.iter().all(|x| x.is_finite()),
                        "表情キー異常"
                    );
                    for (j, name) in names.iter().enumerate() {
                        let track = t.morphs.entry(name.clone()).or_default();
                        for i in 0..k {
                            for f in intervals(i) {
                                track.push((f, data[i * count + j]));
                            }
                        }
                    }
                }
                ReadOutputs::Scales(vals) => {
                    let rest = locals[id].to_scale_rotation_translation().0;
                    ensure!(
                        vals.into_iter()
                            .all(|v| Vec3::from(v).abs_diff_eq(rest, 1e-4)),
                        "拡縮アニメーションはVMDで表現できません"
                    );
                }
                out => {
                    if !mapping.contains_key(&id) {
                        eprintln!("ボーン外のノード {id} をスキップ");
                        continue;
                    }
                    let (scale, r, l) = locals[id].to_scale_rotation_translation();
                    let parent_transform = parent[id].map_or(Mat4::IDENTITY, |i| world[i]);
                    let (ps, pr, _) = parent_transform.to_scale_rotation_translation();
                    ensure!(
                        scale.min_element() > 0.
                            && ps.min_element() > 0.
                            && (ps.max_element() - ps.min_element()).abs() < 1e-4,
                        "ボーンの負または非一様スケール"
                    );
                    match out {
                        ReadOutputs::Translations(values) => {
                            ensure!(values.len() == k, "位置キー数");
                            let mut keys = vec![];
                            for (i, v) in values.enumerate() {
                                let p =
                                    reflect(parent_transform.transform_vector3(Vec3::from(v) - l))
                                        / s;
                                ensure!(p.is_finite(), "不正な位置");
                                for f in intervals(i) {
                                    keys.push((f, p))
                                }
                            }
                            tr.insert(id, keys);
                        }
                        ReadOutputs::Rotations(values) => {
                            let mut keys = vec![];
                            for (i, q) in values.into_f32().enumerate() {
                                ensure!(i < k, "回転キー数");
                                let q = mirror(norm(
                                    pr * Quat::from_array(q) * r.inverse() * pr.inverse(),
                                )?);
                                for f in intervals(i) {
                                    keys.push((f, q))
                                }
                            }
                            ensure!(ch.sampler().output().count() == k, "回転キー数");
                            rot.insert(id, keys);
                        }
                        _ => unreachable!(),
                    }
                }
            }
        }
        for (&id, &idx) in &mapping {
            if !tr.contains_key(&id) && !rot.contains_key(&id) {
                continue;
            }
            let a = tr.remove(&id).unwrap_or_else(|| vec![(0, Vec3::ZERO)]);
            let b = rot.remove(&id).unwrap_or_else(|| vec![(0, Quat::IDENTITY)]);
            let times: std::collections::BTreeSet<_> =
                a.iter().map(|x| x.0).chain(b.iter().map(|x| x.0)).collect();
            let mut track = vec![];
            for f in times {
                let (l, r, u) = span(&a, f);
                let pos = l.lerp(*r, u);
                let (l, r, u) = span(&b, f);
                let rot = l.slerp(*r, u);
                track.push((f, Pose { pos, rot }));
            }
            t.bones.insert(model.bones[idx].name.text.clone(), track);
        }
        t
    };
    // Blender がメッシュのカスタムプロパティをアーマチュア側へ移す場合がある。
    let mut sources = raw["nodes"]
        .as_array()
        .context("ノードなし")?
        .iter()
        .map(|n| &n["extras"])
        .filter(|e| e.get("mdsPmx").is_some());
    let meta = sources.next().unwrap_or(&Value::Null);
    ensure!(sources.next().is_none(), "複数の元モデル識別子があります");
    motion.source = meta[if geometry { "mdsPmx" } else { "mdsVmd" }]
        .as_str()
        .map(String::from);
    if let Some(scale) = meta["mdsScale"].as_f64() {
        ensure!(
            (scale as f32 - s).abs() <= s * 1e-5,
            "出力時と同じ --scale {scale} を指定してください"
        );
    }
    Ok((model, motion, images))
}
fn bone(n: &str, v: Vec3, parent: i32) -> Bone {
    Bone {
        name: text(n),
        name_en: text(""),
        position: v.to_array(),
        parent,
        layer: 0,
        flags: 30,
        tail_bone: -1,
        tail_offset: [0., 0.5, 0.],
        inherit_parent: -1,
        inherit_ratio: 0.,
        fixed_axis: [0.; 3],
        local_axes: [[0.; 3]; 2],
        external_parent: -1,
        ik: Ik::default(),
    }
}
fn read_mesh(
    mesh: &gltf::Mesh,
    bin: &[u8],
    matrix: Mat4,
    s: f32,
    m: &mut Pmx,
    images: &mut Images,
) -> Result<()> {
    let mut cache = HashMap::new();
    ensure!(
        matrix.is_finite() && matrix.determinant().abs() > 1e-12,
        "不正なバインド"
    );
    let normal_matrix = matrix.inverse().transpose();
    for p in mesh.primitives() {
        ensure!(
            p.mode() == Mode::Triangles && p.morph_targets().len() == m.morphs.len(),
            "三角形と同じモーフ数が必要です"
        );
        ensure!(p.get(&Semantic::Weights(1)).is_none(), "5本以上のウェイト");
        let rd = p.reader(|_| Some(bin));
        let key = (
            p.attributes().map(|(_, a)| a.index()).collect::<Vec<_>>(),
            p.morph_targets()
                .map(|t| t.positions().map(|a| a.index()))
                .collect::<Vec<_>>(),
        );
        let (base, num) = if let Some(v) = cache.get(&key) {
            *v
        } else {
            let positions = rd.read_positions().context("位置なし")?;
            let base = m.vertices.len();
            let num = positions.len();
            ensure!(base + num <= 1_000_000, "頂点数上限");
            let mut normals = rd.read_normals();
            let mut uv = rd.read_tex_coords(0).map(|a| a.into_f32());
            let mut js = rd.read_joints(0).map(|a| a.into_u16());
            let mut ws = rd.read_weights(0).map(|a| a.into_f32());
            ensure!(js.is_some() == ws.is_some(), "ウェイト情報不足");
            for v in positions {
                let pos = reflect(matrix.transform_point3(v.into())) / s;
                let normal = reflect(normal_matrix.transform_vector3(
                    normals.as_mut().map_or(Ok(Vec3::Y), |a| {
                        a.next().map(Vec3::from).context("法線不足")
                    })?,
                ))
                .normalize_or(Vec3::Y);
                let uv = uv
                    .as_mut()
                    .map_or(Ok([0., 0.]), |a| a.next().context("UV不足"))?;
                ensure!(
                    pos.is_finite() && uv.iter().all(|x| x.is_finite()),
                    "座標異常"
                );
                let mut vertex = Vertex {
                    position: pos.to_array(),
                    normal: normal.to_array(),
                    uv,
                    edge_scale: 1.,
                    ..Default::default()
                };
                if let (Some(j), Some(w)) = (&mut js, &mut ws) {
                    vertex.bones = j.next().context("ジョイント不足")?.map(i32::from);
                    let weights = w.next().context("ウェイト不足")?;
                    let sum = weights.iter().sum::<f32>();
                    ensure!(
                        sum.is_finite()
                            && sum > 0.
                            && weights.iter().all(|x| *x >= 0.)
                            && vertex.bones.iter().all(|b| (*b as usize) < m.bones.len()),
                        "不正なウェイト"
                    );
                    vertex.weights = weights.map(|x| x / sum);
                    vertex.weight_kind = 2;
                }
                m.vertices.push(vertex);
            }
            for (morph, (d, _, _)) in m.morphs.iter_mut().zip(rd.read_morph_targets()) {
                if let (Some(values), Offsets::Vertex(dest)) = (d, &mut morph.offsets) {
                    ensure!(values.len() == num, "モーフ数不一致");
                    for (i, v) in values.enumerate() {
                        let delta = reflect(matrix.transform_vector3(v.into())) / s;
                        ensure!(delta.is_finite(), "モーフ異常");
                        if delta != Vec3::ZERO {
                            ensure!(dest.len() < 1_000_000, "モーフ過大");
                            dest.push(((base + i) as i32, delta.to_array()));
                        }
                    }
                }
            }
            cache.insert(key, (base, num));
            (base, num)
        };
        let mut indices = rd
            .read_indices()
            .map(|a| a.into_u32().collect::<Vec<_>>())
            .unwrap_or_else(|| (0..num as u32).collect());
        ensure!(
            indices.len() % 3 == 0
                && m.indices.len() + indices.len() <= 3_000_000
                && indices.iter().all(|i| (*i as usize) < num),
            "不正な面"
        );
        if matrix.determinant() > 0. {
            for tri in indices.chunks_exact_mut(3) {
                tri.swap(1, 2);
            }
        }
        m.indices
            .extend(indices.iter().map(|&i| (base + i as usize) as i32));
        let a = p.material();
        let pbr = a.pbr_metallic_roughness();
        let mut texture = -1;
        if let Some(info) = pbr.base_color_texture() {
            ensure!(info.tex_coord() == 0, "UV0のみ対応");
            let gltf::image::Source::View { view, mime_type } = info.texture().source().source()
            else {
                bail!("外部画像はGLBに埋め込んでください")
            };
            let data = &bin[view.offset()..view.offset() + view.length()];
            let ext = match mime_type {
                "image/png" if data.starts_with(b"\x89PNG\r\n\x1a\n") => "png",
                "image/jpeg" if data.starts_with(&[255, 216]) => "jpg",
                _ => bail!("画像形式不正"),
            };
            let digest = fingerprint(data);
            let name = format!("mds-{digest}.{ext}");
            texture = if let Some(i) = m.textures.iter().position(|t| t.text == name) {
                i as i32
            } else {
                images.push((name.clone(), data.to_vec()));
                m.textures.push(text(&name));
                m.textures.len() as i32 - 1
            };
        }
        let diffuse = pbr.base_color_factor();
        m.materials.push(Material {
            name: text(a.name().unwrap_or("Material")),
            name_en: text(""),
            diffuse,
            ambient: [diffuse[0] * 0.4, diffuse[1] * 0.4, diffuse[2] * 0.4],
            specular: [0.; 3],
            specular_power: 1.,
            flags: if a.double_sided() { 15 } else { 14 },
            edge_color: [0.; 4],
            edge_size: 0.,
            texture,
            sphere: -1,
            sphere_mode: 0,
            shared_toon: 1,
            toon: 0,
            memo: text(""),
            face_vertex_count: indices.len() as i32,
        });
    }
    Ok(())
}

/// 元モデルの物理、特殊ウェイト、材質などを保ち、同じ面構成の位置編集だけを反映する。
pub fn restore(mut original: Pmx, edited: &Pmx, hash: Option<String>) -> Result<Pmx> {
    ensure!(
        hash.context("元PMXのハッシュが失われています")? == fingerprint(&original.write()?),
        "元PMXのハッシュ不一致"
    );
    ensure!(
        original.indices == edited.indices && original.vertices.len() == edited.vertices.len(),
        "頂点分割または面構成の変更を検出しました"
    );
    ensure!(
        original.bones.len() == edited.bones.len()
            && original
                .bones
                .iter()
                .zip(&edited.bones)
                .all(|(a, b)| a.name.text == b.name.text
                    && a.parent == b.parent
                    && Vec3::from(a.position).abs_diff_eq(b.position.into(), 1e-4)),
        "骨格の変更を検出しました"
    );
    let mut changed = 0;
    for (a, b) in original.vertices.iter_mut().zip(&edited.vertices) {
        if !Vec3::from(a.position).abs_diff_eq(b.position.into(), 1e-5) {
            a.position = b.position;
            changed += 1;
        }
    }
    eprintln!(
        "元PMXの頂点位置のみ {changed} 件更新。法線・UV・材質・モーフなどの編集は反映されません"
    );
    Ok(original)
}
