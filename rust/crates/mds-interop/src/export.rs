use super::*;
use gltf::binary::{Glb, Header};
use std::borrow::Cow;

#[derive(Default)]
struct Writer {
    bin: Vec<u8>,
    views: Vec<Value>,
    accessors: Vec<Value>,
}
impl Writer {
    fn view(&mut self, bytes: &[u8]) -> usize {
        while !self.bin.len().is_multiple_of(4) {
            self.bin.push(0)
        }
        self.views
            .push(json!({"buffer":0,"byteOffset":self.bin.len(),"byteLength":bytes.len()}));
        self.bin.extend(bytes);
        self.views.len() - 1
    }
    fn access(&mut self, bytes: &[u8], count: usize, kind: &str, component: u32) -> usize {
        let view = self.view(bytes);
        self.accessors
            .push(json!({"bufferView":view,"componentType":component,"count":count,"type":kind}));
        self.accessors.len() - 1
    }
    fn floats<const N: usize>(
        &mut self,
        it: impl Iterator<Item = [f32; N]>,
        bounds: bool,
    ) -> Result<usize> {
        let mut min = [f32::INFINITY; N];
        let mut max = [f32::NEG_INFINITY; N];
        let mut buf = vec![];
        for v in it {
            for (j, x) in v.into_iter().enumerate() {
                ensure!(x.is_finite(), "非有限値の出力");
                min[j] = min[j].min(x);
                max[j] = max[j].max(x);
                buf.extend(x.to_le_bytes())
            }
        }
        ensure!(!buf.is_empty(), "空のアクセサ");
        let i = self.access(
            &buf,
            buf.len() / (4 * N),
            match N {
                1 => "SCALAR",
                2 => "VEC2",
                3 => "VEC3",
                4 => "VEC4",
                16 => "MAT4",
                _ => unreachable!(),
            },
            5126,
        );
        if bounds {
            self.accessors[i]["min"] = json!(min.as_slice());
            self.accessors[i]["max"] = json!(max.as_slice());
        }
        Ok(i)
    }
}
/// sRGB のベースカラーに重複して付く標準プロファイルだけを外す。
/// IDAT の再圧縮を避け、別の ICC プロファイルや作者情報などは維持する。
pub(super) fn embedded_png(bytes: &mut Vec<u8>) -> bool {
    let mut offset = 8;
    while let Some(header) = bytes.get(offset..offset + 8) {
        let size = u32::from_be_bytes(header[..4].try_into().unwrap()) as usize;
        let Some(end) = (offset + 12)
            .checked_add(size)
            .filter(|&i| i <= bytes.len())
        else {
            break;
        };
        match &header[4..] {
            b"IDAT" | b"IEND" => break,
            b"iCCP" => {
                if !bytes[offset + 8..end - 4].starts_with(b"sRGB IEC61966-2.1\0\0") {
                    break;
                }
                bytes.drain(offset..end);
                return true;
            }
            _ => offset = end,
        }
    }
    false
}

fn texture(dir: &Path, name: &str) -> Result<(Vec<u8>, &'static str)> {
    let file = real(&dir.join(name.replace('\\', "/")))?;
    ensure!(
        file.starts_with(dir.canonicalize()?)
            && matches!(
                suffix(&file).as_str(),
                "png" | "jpg" | "jpeg" | "bmp" | "tga"
            ),
        "許可されないテクスチャ参照"
    );
    let mut bytes = load(&file)?;
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        if embedded_png(&mut bytes) {
            tell(Note::ProfileRemoved(name.into()));
        }
        return Ok((bytes, "image/png"));
    }
    if bytes.starts_with(&[255, 216]) {
        return Ok((bytes, "image/jpeg"));
    }
    let size = || {
        let (width, height) = image::image_dimensions(&file).ok()?;
        Some(u64::from(width) * u64::from(height) * 4)
    };
    path::check_image(&file, size)?;
    let png = aside(move || -> Result<_> {
        let mut out = std::io::Cursor::new(vec![]);
        image::open(&file)?.write_to(&mut out, image::ImageFormat::Png)?;
        Ok(out.into_inner())
    })??;
    Ok((png, "image/png"))
}
pub fn encode(
    m: &Pmx,
    motion: &Motion,
    dir: &Path,
    s: f32,
    author: Option<&str>,
) -> Result<Vec<u8>> {
    let mut w = Writer::default();
    let n = m.vertices.len();
    ensure!(n > 0, "空のモデル");
    ensure!(n <= 1 << 24, "頂点の識別番号が単精度で表せません");
    let p = |v: [f32; 3]| reflect(v.into()) * s;
    let mut nodes = Vec::new();
    let mut roots = vec![m.bones.len()];
    let mut children = vec![vec![]; m.bones.len()];
    for (i, b) in m.bones.iter().enumerate() {
        if b.parent >= 0 {
            children[b.parent as usize].push(i)
        } else {
            roots.push(i)
        }
    }
    for (i, b) in m.bones.iter().enumerate() {
        let mut node = json!({"name":b.name.text,"translation":(p(b.position)-reflect(parent_pos(m,b))*s).to_array(),"extras":{"mdsBone":i}});
        if !children[i].is_empty() {
            node["children"] = json!(children[i]);
        }
        nodes.push(node);
    }
    let ibm = w.floats(
        m.bones
            .iter()
            .map(|b| Mat4::from_translation(-p(b.position)).to_cols_array()),
        false,
    )?;
    let pos = w.floats(m.vertices.iter().map(|v| p(v.position).to_array()), true)?;
    let normal = w.floats(
        m.vertices
            .iter()
            .map(|v| reflect(v.normal.into()).normalize_or(Vec3::Y).to_array()),
        false,
    )?;
    let uv = w.floats(m.vertices.iter().map(|v| v.uv), false)?;
    let mut js = vec![];
    let mut ws = vec![];
    let mut sdef = 0;
    let mut qdef = 0;
    let mut merged = 0;
    let mut rescaled = 0;
    for v in &m.vertices {
        let mut a = skin_weights(v);
        if v.weight_kind == 3 {
            ensure!(
                v.bones[..2].iter().all(|&b| (b as usize) < m.bones.len()),
                "SDEF のボーン範囲外"
            );
            sdef += 1;
        } else if v.weight_kind == 4 {
            qdef += 1;
        }
        let sum: f32 = a.iter().sum();
        ensure!(sum.is_finite() && sum > 0., "ウェイト総和が不正");
        ensure!(a.iter().all(|&x| x >= 0.), "負のウェイト");
        if v.weight_kind == 2 && (sum - 1.).abs() > 1e-6 {
            rescaled += 1;
        }
        // JOINTS_0 の重複を避ける。SDEF の元の 2 本と比率は _MDS_SDEF に残る。
        let mut combined = false;
        for i in 1..4 {
            if a[i] == 0. {
                continue;
            }
            if let Some(j) = (0..i).find(|&j| a[j] > 0. && v.bones[j] == v.bones[i]) {
                a[j] += a[i];
                a[i] = 0.;
                combined = true;
            }
        }
        merged += usize::from(combined);
        for (j, x) in a.iter_mut().enumerate() {
            *x /= sum;
            let k = if *x > 0. { v.bones[j] as usize } else { 0 };
            ensure!(k < m.bones.len(), "ウェイトのボーン範囲外");
            js.extend((k as u16).to_le_bytes());
        }
        ws.push(a);
    }
    if qdef > 0 {
        tell(Note::QdefApproximated(qdef))
    }
    let joints = w.access(&js, n, "VEC4", 5123);
    let weights = w.floats(ws.into_iter(), false)?;
    // 材質ごとの頂点分割やウェイトの並べ替えがあっても C、R0、R1 と
    // 2 本のボーンの対応が失われないよう、頂点属性として保持する。
    // 材質境界で分割される頂点に 1 始まりの番号を付ける。Blender 4.5 の
    // インポーターは異なる幅の追加属性を混ぜると失敗するので VEC3 に揃える。
    let ids = w.floats((1..=n).map(|i| [i as f32, 0., 0.]), false)?;
    let mut attributes = vec![("_MDS_VERTEX", ids)];
    if merged > 0 {
        tell(Note::WeightsMerged(merged));
    }
    if rescaled > 0 {
        // glTF には正規化した値を渡し、BDEF4 の変形後の倍率を別に残す。
        let totals = w.floats(
            m.vertices.iter().map(|v| {
                let sum = v.weights.iter().sum::<f32>();
                if v.weight_kind == 2 && (sum - 1.).abs() > 1e-6 {
                    [sum, 0., 0.]
                } else {
                    [1., 0., 0.]
                }
            }),
            false,
        )?;
        attributes.push(("_MDS_BDEF_SUM", totals));
        tell(Note::WeightSumsStored(rescaled));
    }
    if sdef != 0 {
        let tag = w.floats(
            m.vertices.iter().map(|v| {
                if v.weight_kind == 3 {
                    [v.bones[0] as f32 + 1., v.bones[1] as f32 + 1., v.weights[0]]
                } else {
                    [0.; 3]
                }
            }),
            false,
        )?;
        attributes.push(("_MDS_SDEF", tag));
        for (i, key) in ["_MDS_SDEF_C", "_MDS_SDEF_R0", "_MDS_SDEF_R1"]
            .into_iter()
            .enumerate()
        {
            let id = w.floats(
                m.vertices.iter().map(|v| {
                    if v.weight_kind == 3 {
                        p(v.sdef[i]).to_array()
                    } else {
                        [0.; 3]
                    }
                }),
                false,
            )?;
            attributes.push((key, id));
        }
        tell(Note::SdefStored(sdef));
    }
    let mut names = vec![];
    let mut targets = vec![];
    for (i, a) in m.morphs.iter().enumerate() {
        step(i, 4 * m.morphs.len())?;
        if let Offsets::Vertex(v) = &a.offsets {
            ensure!(
                n * (names.len() + 1) <= 16_000_000,
                excess("モーフ展開サイズ過大")
            );
            let mut d = vec![Vec3::ZERO; n];
            for (i, x) in v {
                *d.get_mut(*i as usize).context("モーフ頂点範囲外")? += p(*x)
            }
            names.push(a.name.text.as_str());
            targets.push(json!({"POSITION":w.floats(d.into_iter().map(|x|x.to_array()),true)?}));
        }
    }
    ensure!(
        names.iter().collect::<HashSet<_>>().len() == names.len(),
        "重複モーフ名"
    );
    if names.len() != m.morphs.len() {
        tell(Note::OtherMorphsLost(m.morphs.len() - names.len()))
    }
    let mut prim = vec![];
    let mut mats = vec![];
    let mut imgs = vec![];
    let mut textures = vec![];
    let mut cache = HashMap::new();
    let mut at: usize = 0;
    for (i, mat) in m.materials.iter().enumerate() {
        step(m.materials.len() + i, 4 * m.materials.len())?;
        let end = at
            .checked_add_signed(mat.face_vertex_count as isize)
            .context("面数")?;
        let ix = m.indices.get(at..end).context("材質面数")?;
        at = end;
        if ix.is_empty() {
            continue;
        }
        ensure!(
            ix.len() % 3 == 0 && ix.iter().all(|i| (*i as usize) < n),
            "面インデックス範囲外"
        );
        let bytes = ix
            .chunks_exact(3)
            .flat_map(|t| [t[0], t[2], t[1]])
            .flat_map(i32::to_le_bytes)
            .collect::<Vec<_>>();
        let mut primitive = json!({"indices":w.access(&bytes,ix.len(),"SCALAR",5125),"material":mats.len(),"attributes":{"POSITION":pos,"NORMAL":normal,"TEXCOORD_0":uv,"JOINTS_0":joints,"WEIGHTS_0":weights}});
        for &(key, id) in &attributes {
            primitive["attributes"][key] = json!(id);
        }
        if !targets.is_empty() {
            primitive["targets"] = json!(targets);
        }
        prim.push(primitive);
        let mut matout = json!({"name":mat.name.text,"doubleSided":mat.flags&1!=0,"pbrMetallicRoughness":{"baseColorFactor":mat.diffuse.map(|x|x.clamp(0.,1.)),"metallicFactor":0,"roughnessFactor":1}});
        if mat.diffuse[3] < 1. || mat.texture >= 0 {
            matout["alphaMode"] = json!("BLEND")
        }
        if mat.texture >= 0 {
            let id = if let Some(i) = cache.get(&mat.texture) {
                *i
            } else {
                let name = &m
                    .textures
                    .get(mat.texture as usize)
                    .context("テクスチャ範囲外")?
                    .text;
                let (buf, mime) = texture(dir, name).with_context(|| name.clone())?;
                let id = imgs.len();
                imgs.push(json!({"bufferView":w.view(&buf),"mimeType":mime}));
                textures.push(json!({"source":id}));
                cache.insert(mat.texture, id);
                id
            };
            matout["pbrMetallicRoughness"]["baseColorTexture"] = json!({"index":id});
        }
        mats.push(matout);
    }
    ensure!(!prim.is_empty() && at == m.indices.len(), "面数不一致");
    let mut mesh = json!({"name":m.name.text,"primitives":prim});
    if !names.is_empty() {
        mesh["extras"] = json!({"targetNames":names});
        mesh["weights"] = json!(vec![0.; names.len()]);
    }
    let mesh_node = nodes.len();
    let mut meta = json!({"mdsPmx":fingerprint(&m.write()?)?,"mdsScale":s});
    if let Some(hash) = &motion.source {
        meta["mdsVmd"] = json!(hash);
    }
    nodes.push(json!({"name":m.name.text,"mesh":0,"skin":0,"extras":meta}));
    let mut doc = json!({"asset":{"version":"2.0","generator":"MikuDanceStudio-J"},"scene":0,"scenes":[{"nodes":roots}],"nodes":nodes,"meshes":[mesh],"materials":mats,"skins":[{"joints":(0..m.bones.len()).collect::<Vec<_>>(),"inverseBindMatrices":ibm}],"extras":{"mdsScale":s}});
    if !imgs.is_empty() {
        doc["images"] = json!(imgs);
        doc["textures"] = json!(textures)
    }
    let mut channels = vec![];
    let mut samplers = vec![];
    let mut channel = |node, path: &str, input, output| {
        channels.push(json!({"sampler":samplers.len(),"target":{"node":node,"path":path}}));
        samplers.push(json!({"input":input,"output":output,"interpolation":"LINEAR"}));
    };
    for (i, b) in m.bones.iter().enumerate() {
        step(2 * m.bones.len() + i, 4 * m.bones.len())?;
        if let Some(a) = motion.bones.get(&b.name.text) {
            let time = w.floats(a.iter().map(|(f, _)| [*f as f32 / 30.]), true)?;
            let rest = Vec3::from(b.position) - parent_pos(m, b);
            channel(
                i,
                "translation",
                time,
                w.floats(
                    a.iter()
                        .map(|(_, v)| (reflect(rest + v.pos) * s).to_array()),
                    false,
                )?,
            );
            let mut last = Quat::IDENTITY;
            channel(
                i,
                "rotation",
                time,
                w.floats(
                    a.iter().map(|(_, v)| {
                        let q = mirror(v.rot);
                        last = if q.dot(last) < 0. { -q } else { q };
                        last.to_array()
                    }),
                    false,
                )?,
            );
        }
    }
    let times: std::collections::BTreeSet<_> = names
        .iter()
        .filter_map(|n| motion.morphs.get(*n))
        .flatten()
        .map(|x| x.0)
        .collect();
    if !times.is_empty() {
        ensure!(
            times.len() * names.len() <= LIMIT,
            excess("表情サンプル過多")
        );
        let time = w.floats(times.iter().map(|f| [*f as f32 / 30.]), true)?;
        let output = w.floats(
            times.iter().flat_map(|f| {
                names
                    .iter()
                    .map(move |n| [motion.morphs.get(*n).map_or(0., |a| weight(a, *f))])
            }),
            false,
        )?;
        channel(mesh_node, "weights", time, output);
    }
    step(3, 4)?;
    if let Some(first) = motion.camera.first() {
        let id = doc["nodes"].as_array().unwrap().len();
        let values = motion
            .camera
            .iter()
            .map(|p| [p.distance, p.fov])
            .collect::<Vec<_>>();
        let lens = serde_json::to_string(&values)?;
        doc["cameras"] = json!([{"type":"perspective","name":"MMD Camera","perspective":{"yfov":first.fov.to_radians(),"znear":0.01}}]);
        doc["nodes"].as_array_mut().unwrap().push(json!({
            "name":"MMD Camera","camera":0,
            "translation":(reflect(first.lens)*s).to_array(),
            "rotation":mirror(first.rotation).to_array(),
            "extras":{"mdsCameraV1":lens}
        }));
        if let Some(controls) = &motion.camera_controls {
            doc["nodes"][id]["extras"]["mdsCameraKeysV1"] = json!(controls);
        }
        doc["scenes"][0]["nodes"]
            .as_array_mut()
            .unwrap()
            .push(json!(id));
        let time = w.floats((0..values.len()).map(|i| [i as f32 / 30.]), true)?;
        channel(
            id,
            "translation",
            time,
            w.floats(
                motion
                    .camera
                    .iter()
                    .map(|k| (reflect(k.lens) * s).to_array()),
                false,
            )?,
        );
        let mut last = Quat::IDENTITY;
        channel(
            id,
            "rotation",
            time,
            w.floats(
                motion.camera.iter().map(|k| {
                    let q = mirror(k.rotation);
                    last = if last.dot(q) < 0. { -q } else { q };
                    last.to_array()
                }),
                false,
            )?,
        );
        tell(Note::CameraInExtras);
    }
    if !channels.is_empty() {
        doc["animations"] = json!([{"name":"Motion","channels":channels,"samplers":samplers}]);
    }
    if let Some(author) = author {
        vrm::attach(&mut doc, m, author)?
    }
    doc["buffers"] = json!([{"byteLength":w.bin.len()}]);
    doc["bufferViews"] = json!(w.views);
    doc["accessors"] = json!(w.accessors);
    tell(Note::MaterialsSimplified);
    Ok(Glb {
        header: Header {
            magic: *b"glTF",
            version: 2,
            length: 0,
        },
        json: Cow::Owned(serde_json::to_vec(&doc)?),
        bin: Some(Cow::Owned(w.bin)),
    }
    .to_vec()?)
}
