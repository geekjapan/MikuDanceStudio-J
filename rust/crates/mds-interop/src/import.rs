use super::*;
use gltf::{
    animation::util::ReadOutputs,
    mesh::{Mode, Semantic},
    Document,
};

#[derive(Default)]
pub struct MeshExtras {
    pub images: Vec<(String, Vec<u8>)>,
    pub source_ids: Vec<usize>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Contents {
    Geometry,
    Animation,
    SkinnedAnimation,
}

/// 時間は JSON の大きさに比例し、途中で止められない。
fn parse(raw: Value) -> Result<(Value, Result<Document, gltf::Error>)> {
    aside(move || {
        let root = serde_json::from_value(raw.clone())?;
        Ok((raw, Document::from_json(root)))
    })?
}

/// Blender が全てゼロのモーフ差分で bufferView と sparse を両方省く場合がある。
/// gltf クレートにも読めるよう、先頭の 1 要素だけにゼロを指定した sparse に直す。
/// どの要素数でも、追加する領域はインデックスと最大 1 個の MAT4 だけで済む。
fn document(raw: Value, bin: &mut std::borrow::Cow<'_, [u8]>) -> Result<(Value, Document)> {
    let (raw, doc) = parse(raw)?;
    match doc {
        Ok(doc) => return Ok((raw, doc)),
        Err(gltf::Error::Validation(issues))
            if issues.iter().all(|(path, issue)| {
                matches!(issue, gltf::json::validation::Error::Missing)
                    && path.to_string().starts_with("accessors[")
                    && path.to_string().ends_with(".bufferView")
            }) => {}
        Err(error) => return Err(error.into()),
    }
    let mut root = raw.clone();
    let length = root["buffers"][0]["byteLength"]
        .as_u64()
        .context("BINサイズなし")?;
    ensure!(length <= bin.len() as u64, "BIN不足");
    let views = root["bufferViews"]
        .as_array_mut()
        .context("bufferViewsなし")?;
    // 領域を増やす前に、既存の参照が元のバッファからはみ出していないか確認する。
    for view in views.iter() {
        let start = view["byteOffset"].as_u64().unwrap_or(0);
        let size = view["byteLength"]
            .as_u64()
            .context("bufferViewサイズなし")?;
        ensure!(
            start.checked_add(size).is_some_and(|n| n <= length),
            "bufferView範囲外"
        );
    }
    let index = views.len();
    let start = (length as usize).next_multiple_of(4);
    views.push(json!({"buffer":0, "byteOffset":start, "byteLength":68}));
    for a in root["accessors"].as_array_mut().context("accessorsなし")? {
        if a.get("bufferView").is_none() && a.get("sparse").is_none() {
            ensure!(
                a.get("byteOffset").is_none() && a.get("extensions").is_none(),
                "未対応の bufferView なしアクセサ"
            );
            a["sparse"] = json!({
                "count": 1,
                "indices": {"bufferView": index, "componentType": 5121},
                "values": {"bufferView": index, "byteOffset": 4}
            });
        }
    }
    root["buffers"][0]["byteLength"] = json!(start + 68);
    let doc = parse(root)?.1?;
    let bytes = bin.to_mut();
    bytes.truncate(length as usize);
    bytes.resize(start + 68, 0);
    Ok((raw, doc))
}

pub fn decode(
    bytes: &[u8],
    s: f32,
    clip: usize,
    contents: Contents,
    vrm_file: bool,
) -> Result<(Pmx, Motion, MeshExtras)> {
    let geometry = contents == Contents::Geometry;
    let glb = gltf::binary::Glb::from_slice(bytes)?;
    let json = glb.json.into_owned();
    let mut raw: Value = aside(move || serde_json::from_slice(&json))??;
    let aliases = vrm::aliases(&mut raw, vrm_file)?;
    let mut bin = glb.bin.context("GLBのBINがありません")?;
    let (raw, doc) = document(raw, &mut bin)?;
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
        check()?;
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
    let mut extras = MeshExtras::default();
    let count = mesh
        .primitives()
        .next()
        .context("メッシュが空です")?
        .morph_targets()
        .len();
    for i in 0..count {
        check()?;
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
    if contents != Contents::Animation {
        let mut original_joints = HashMap::new();
        for (&node, &index) in &mapping {
            if let Some(id) = raw["nodes"][node]["extras"]["mdsBone"].as_u64() {
                ensure!(
                    original_joints.insert(id, index as i32).is_none(),
                    "重複する元ボーン番号"
                );
            }
        }
        read_mesh(
            &mesh,
            bin,
            transform,
            s,
            &mut model,
            &mut extras,
            &original_joints,
        )?;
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
    }
    let mut motion = if geometry {
        Motion::default()
    } else {
        if doc.animations().len() > 1 {
            tell(Note::ClipChosen(clip))
        }
        let mut t = Motion::default();
        let anim = doc
            .animations()
            .nth(clip)
            .context("指定アニメーションなし")?;
        let mut cameras = doc.nodes().filter(|n| {
            n.camera().is_some() && !raw["nodes"][n.index()]["extras"]["mdsCameraV1"].is_null()
        });
        let cam_id = cameras.next().map(|n| n.index());
        ensure!(
            cameras.next().is_none(),
            "MMD カメラは 1 台のみ対応しています"
        );
        if let Some(id) = cam_id {
            ensure!(!mapping.contains_key(&id), "カメラとジョイントが同一です");
            // extras が残ったまま投影方式だけ変更された場合も透視に戻さない。
            let index = raw["nodes"][id]["camera"]
                .as_u64()
                .context("カメラの参照が不正です")? as usize;
            let camera = &raw["cameras"][index];
            ensure!(
                camera["type"] == "perspective" && camera["perspective"].is_object(),
                "MMD カメラは透視投影のみ対応しています"
            );
            // Blender が付ける変換なしの Armature 親は透過的に扱う。
            let mut ancestor = parent[id];
            while let Some(p) = ancestor {
                ensure!(
                    locals[p].abs_diff_eq(Mat4::IDENTITY, 1e-6)
                        && !anim.channels().any(|c| c.target().node().index() == p),
                    "カメラの親変換をベイクしてください"
                );
                ancestor = parent[p];
            }
            ensure!(
                raw["nodes"][id]["extras"]["mdsCameraV1"].is_string(),
                "不正なカメラ情報"
            );
        }
        let mut tr = HashMap::new();
        let mut rot = HashMap::new();
        let mut budget = 0;
        let mut seen = HashSet::new();
        let all = 2 * anim.channels().count();
        for (i, ch) in anim.channels().enumerate() {
            step(i, all)?;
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
            ensure!(budget <= LIMIT, excess("キー数過大"));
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
                    let is_camera = Some(id) == cam_id;
                    if !is_camera && !mapping.contains_key(&id) {
                        tell(Note::NodeSkipped(id));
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
                                let p = if is_camera {
                                    reflect(Vec3::from(v)) / s
                                } else {
                                    reflect(parent_transform.transform_vector3(Vec3::from(v) - l))
                                        / s
                                };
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
                                let q = if is_camera {
                                    mirror(norm(Quat::from_array(q))?)
                                } else {
                                    mirror(norm(
                                        pr * Quat::from_array(q) * r.inverse() * pr.inverse(),
                                    )?)
                                };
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
        if let Some(id) = cam_id.filter(|id| tr.contains_key(id) || rot.contains_key(id)) {
            let (_, r, l) = locals[id].to_scale_rotation_translation();
            let positions = tr.remove(&id).unwrap_or_else(|| vec![(0, reflect(l) / s)]);
            let rotations = rot.remove(&id).unwrap_or_else(|| vec![(0, mirror(r))]);
            let optics = raw["nodes"][id]["extras"]["mdsCameraV1"]
                .as_str()
                .context("カメラ情報なし")?;
            t.camera = camera::rebuild(optics, &positions, &rotations)?;
            t.camera_controls = raw["nodes"][id]["extras"]["mdsCameraKeysV1"]
                .as_str()
                .map(String::from);
        }
        for (i, (&id, &idx)) in mapping.iter().enumerate() {
            step(mapping.len() + i, 2 * mapping.len())?;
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
    if !geometry && meta["mdsPmx"].is_string() {
        motion.target = mesh.name().map(String::from);
    }
    motion.source = meta[if geometry { "mdsPmx" } else { "mdsVmd" }]
        .as_str()
        .map(String::from);
    if let Some(scale) = meta["mdsScale"].as_f64() {
        ensure!(
            (scale as f32 - s).abs() <= s * 1e-5,
            "出力時と同じ --scale {scale} を指定してください"
        );
    }
    Ok((model, motion, extras))
}
/// ベイク済みの局所姿勢を再生するための専用 PMX。通常の原本復元とは分離する。
pub(super) fn replay_rig(model: &mut Pmx) -> Result<()> {
    verify(model)?;
    ensure!(
        model.morphs.iter().all(|m| m.kind != 10),
        "剛体を参照するインパルスモーフがあるため FK 専用に変換できません"
    );
    // 剛体がない PMX では、空のジョイント表が trailing に含まれる場合がある。
    let empty_counts = usize::from(model.joints.is_none()) + usize::from(model.version >= 2.1);
    ensure!(
        model.trailing.len().is_multiple_of(4)
            && model.trailing.len() <= 4 * empty_counts
            && model.trailing.iter().all(|&x| x == 0),
        "ソフトボディまたは未対応の末尾データを含む PMX は FK 専用に変換できません"
    );
    for i in 0..model.bones.len() {
        let mut depth = 0;
        let mut parent = model.bones[i].parent;
        while parent != -1 {
            depth += 1;
            parent = model.bones[parent as usize].parent;
        }
        let bone = &mut model.bones[i];
        bone.layer = depth;
        // 接続先の方式のみ残す。非表示ボーンのキーは MMD で無視されるため、
        // 補助ボーンでも回転・移動・表示・操作のすべてを有効にする。
        bone.flags = (bone.flags & 1) | 0x1e;
    }
    model.rigids.clear();
    model.joints = Some(Vec::new());
    model.trailing = if model.version >= 2.1 {
        vec![0; 4]
    } else {
        Vec::new()
    };
    tell(Note::FkRig);
    Ok(())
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
// glTF 側の JOINTS_0 / WEIGHTS_0 が変更された頂点に、変更前の
// SDEF 設定を上書きしない。ボーンの並べ替えは mdsBone で解決する。
fn restore_sdef(
    p: &gltf::Primitive,
    bin: &[u8],
    matrix: Mat4,
    scale: f32,
    joints: &HashMap<u64, i32>,
    vertices: &mut [Vertex],
) -> Result<()> {
    use gltf::accessor::{DataType, Dimensions, Iter};
    let count = vertices.len();
    let attribute = |name: &str| p.get(&Semantic::Extras(name.to_owned()));
    if attribute("MDS_SDEF").is_none() {
        return Ok(());
    }
    let read = |name: &str| -> Result<_> {
        let a = attribute(name).context("SDEF の頂点属性が不足しています")?;
        ensure!(
            a.count() == count
                && a.data_type() == DataType::F32
                && a.dimensions() == Dimensions::Vec3,
            "不正な SDEF 属性 {name}"
        );
        Iter::<[f32; 3]>::new(a, |_| Some(bin)).context("SDEF のデータを読み取れません")
    };
    let mut coords = [
        read("MDS_SDEF_C")?,
        read("MDS_SDEF_R0")?,
        read("MDS_SDEF_R1")?,
    ];
    let mut skipped = 0;
    for (v, tag) in vertices.iter_mut().zip(read("MDS_SDEF")?) {
        let mut points = [[0.; 3]; 3];
        for (out, src) in points.iter_mut().zip(&mut coords) {
            let x = src.next().context("SDEF の頂点が不足しています")?;
            let pt = reflect(matrix.transform_point3(x.into())) / scale;
            ensure!(pt.is_finite(), "SDEF の座標異常");
            *out = pt.to_array();
        }
        if tag == [0.; 3] {
            continue;
        }
        let [a, b, w] = tag;
        ensure!(
            [a, b]
                .iter()
                .all(|x| (1.0..=65535.).contains(x) && x.fract() == 0.)
                && (0.0..=1.).contains(&w),
            "SDEF のボーン番号またはウェイトが不正です"
        );
        let (Some(&i), Some(&j)) = (joints.get(&(a as u64 - 1)), joints.get(&(b as u64 - 1)))
        else {
            skipped += 1;
            continue;
        };
        let weight = |id| {
            v.bones
                .iter()
                .zip(v.weights)
                .filter(|(n, _)| **n == id)
                .map(|(_, w)| w)
                .sum::<f32>()
        };
        let matches = if i == j {
            (weight(i) - 1.).abs() < 1e-5
        } else {
            (weight(i) - w).abs() < 1e-5 && (weight(j) - (1. - w)).abs() < 1e-5
        };
        if !matches {
            skipped += 1;
            continue;
        }
        v.weight_kind = 3;
        v.bones = [i, j, 0, 0];
        v.weights = [w, 0., 0., 0.];
        v.sdef = points;
    }
    if skipped != 0 {
        tell(Note::SdefMismatched(skipped));
    }
    Ok(())
}

/// glTF 側のボーン割り当てと各ウェイトの比率はそのまま使い、PMX の総和だけを戻す。
fn restore_bdef_sums(p: &gltf::Primitive, bin: &[u8], vertices: &mut [Vertex]) -> Result<()> {
    use gltf::accessor::{DataType, Dimensions, Iter};
    let Some(a) = p.get(&Semantic::Extras("MDS_BDEF_SUM".into())) else {
        return Ok(());
    };
    ensure!(
        a.count() == vertices.len()
            && a.data_type() == DataType::F32
            && a.dimensions() == Dimensions::Vec3,
        "BDEF4 の総和属性が不正です"
    );
    let sums = Iter::<[f32; 3]>::new(a, |_| Some(bin)).context("BDEF4 の総和を読み取れません")?;
    for (v, [sum, y, z]) in vertices.iter_mut().zip(sums) {
        ensure!(
            sum.is_finite() && sum > 0. && y == 0. && z == 0.,
            "BDEF4 のウェイト総和が不正です"
        );
        if sum != 1. {
            ensure!(v.weight_kind == 2, "BDEF4 の総和と変形方式が一致しません");
            v.weights = v.weights.map(|w| w * sum);
        }
    }
    Ok(())
}

fn read_mesh(
    mesh: &gltf::Mesh,
    bin: &[u8],
    matrix: Mat4,
    s: f32,
    m: &mut Pmx,
    extras: &mut MeshExtras,
    original_joints: &HashMap<u64, i32>,
) -> Result<()> {
    let mut cache = HashMap::new();
    ensure!(
        matrix.is_finite() && matrix.determinant().abs() > 1e-12,
        "不正なバインド"
    );
    let normal_matrix = matrix.inverse().transpose();
    for p in mesh.primitives() {
        check()?;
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
            ensure!(base + num <= 1_000_000, excess("頂点数上限"));
            if let Some(a) = p.get(&Semantic::Extras("MDS_VERTEX".into())) {
                use gltf::accessor::{DataType, Dimensions, Iter};
                ensure!(
                    a.count() == num
                        && a.data_type() == DataType::F32
                        && a.dimensions() == Dimensions::Vec3,
                    "元頂点番号の属性が不正です"
                );
                let ids =
                    Iter::<[f32; 3]>::new(a, |_| Some(bin)).context("元頂点番号の読取失敗")?;
                for [id, y, z] in ids {
                    // 新規追加した頂点は新規 PMX には書き出せるが、元 PMX の頂点には対応しない。
                    let valid = (1.0..=16_777_216.0).contains(&id)
                        && id.fract() == 0.
                        && y == 0.
                        && z == 0.;
                    extras
                        .source_ids
                        .push(if valid { id as usize - 1 } else { usize::MAX });
                }
            }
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
            restore_sdef(&p, bin, matrix, s, original_joints, &mut m.vertices[base..])?;
            restore_bdef_sums(&p, bin, &mut m.vertices[base..])?;
            for (morph, (d, _, _)) in m.morphs.iter_mut().zip(rd.read_morph_targets()) {
                check()?;
                if let (Some(values), Offsets::Vertex(dest)) = (d, &mut morph.offsets) {
                    ensure!(values.len() == num, "モーフ数不一致");
                    for (i, v) in values.enumerate() {
                        let delta = reflect(matrix.transform_vector3(v.into())) / s;
                        ensure!(delta.is_finite(), "モーフ異常");
                        if delta != Vec3::ZERO {
                            ensure!(dest.len() < 1_000_000, excess("モーフ過大"));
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
            let digest = fingerprint(data)?;
            let name = format!("mds-{digest}.{ext}");
            texture = if let Some(i) = m.textures.iter().position(|t| t.text == name) {
                i as i32
            } else {
                extras.images.push((name.clone(), data.to_vec()));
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

/// 面の並べ替えと三角形の開始頂点だけを無視する。面の向きと枚数は残す。
fn faces(indices: &[i32]) -> Vec<[i32; 3]> {
    let mut result: Vec<_> = indices
        .chunks_exact(3)
        .map(|t| {
            let (a, b, c) = (t[0], t[1], t[2]);
            [a, b, c].min([b, c, a]).min([c, a, b])
        })
        .collect();
    result.sort_unstable();
    result
}

fn positions(original: &Pmx, edited: &Pmx, ids: &[usize]) -> Result<Vec<Vec3>> {
    if ids.is_empty() {
        // 旧版は対応表を持たないので、並びまで一致する場合だけ受け付ける。
        ensure!(
            original.indices == edited.indices && original.vertices.len() == edited.vertices.len(),
            "頂点分割または面構成の変更を検出しました。元頂点番号が必要です"
        );
        return Ok(edited
            .vertices
            .iter()
            .map(|v| Vec3::from(v.position))
            .collect());
    }
    ensure!(
        ids.len() == edited.vertices.len(),
        "元頂点番号が一部欠けています"
    );
    let mut matched = vec![None; original.vertices.len()];
    for (&id, v) in ids.iter().zip(&edited.vertices) {
        let slot = matched
            .get_mut(id)
            .context("元頂点番号が PMX の範囲外です")?;
        let p = Vec3::from(v.position);
        let first = slot.get_or_insert(p);
        ensure!(
            first.abs_diff_eq(p, 1e-5),
            "元頂点 {id} の分割先で位置が一致しません"
        );
    }
    let remapped: Vec<i32> = edited
        .indices
        .iter()
        .map(|&i| {
            ids.get(i as usize)
                .map(|&v| v as i32)
                .context("面の頂点番号が範囲外です")
        })
        .collect::<Result<_>>()?;
    ensure!(
        remapped.len() == original.indices.len()
            && remapped.len().is_multiple_of(3)
            && (remapped == original.indices || faces(&remapped) == faces(&original.indices)),
        "面構成または向きの変更を検出しました"
    );
    // Blender はどの三角形からも参照されない頂点を省くことがある。
    // 全ての面を元の番号で照合した後なので、未対応なのは孤立頂点だけ。
    let unused = matched.iter().filter(|p| p.is_none()).count();
    if unused > 0 {
        tell(Note::LooseVertices(unused));
    }
    Ok(matched
        .into_iter()
        .zip(&original.vertices)
        .map(|(p, v)| p.unwrap_or_else(|| v.position.into()))
        .collect())
}

/// 元モデルの物理、特殊ウェイト、材質などを保ち、同じ面構成の位置編集だけを反映する。
pub fn restore(
    mut original: Pmx,
    edited: &Pmx,
    hash: Option<String>,
    ids: &[usize],
) -> Result<Pmx> {
    ensure!(
        hash.context("元PMXのハッシュが失われています")? == fingerprint(&original.write()?)?,
        "元PMXのハッシュ不一致"
    );
    let bones: HashMap<_, _> = edited.bones.iter().map(|b| (&b.name.text, b)).collect();
    fn parent<'a>(m: &'a Pmx, b: &Bone) -> Option<&'a str> {
        m.bones.get(b.parent as usize).map(|p| p.name.text.as_str())
    }
    ensure!(
        original.bones.len() == edited.bones.len()
            && original
                .bones
                .iter()
                .all(|a| bones.get(&a.name.text).is_some_and(|b| {
                    parent(&original, a) == parent(edited, b)
                        && Vec3::from(a.position).abs_diff_eq(b.position.into(), 1e-4)
                })),
        "骨格の変更を検出しました"
    );
    let mut changed = 0;
    let update = positions(&original, edited, ids)?;
    for (a, b) in original.vertices.iter_mut().zip(update) {
        // 1 軸だけの編集で、他の軸に座標変換の丸め誤差を書き戻さない。
        let mut moved = false;
        for (old, new) in a.position.iter_mut().zip(b.to_array()) {
            if (*old - new).abs() > 1e-5 {
                *old = new;
                moved = true;
            }
        }
        if moved {
            changed += 1;
        }
    }
    tell(Note::PositionsOnly(changed));
    Ok(original)
}
