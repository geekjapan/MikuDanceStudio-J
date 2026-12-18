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
fn texture(dir: &Path, name: &str) -> Result<(Vec<u8>, &'static str)> {
    let file = dir.join(name.replace('\\', "/")).canonicalize()?;
    ensure!(
        file.starts_with(dir.canonicalize()?)
            && matches!(
                suffix(&file).as_str(),
                "png" | "jpg" | "jpeg" | "bmp" | "tga"
            ),
        "許可されないテクスチャ参照"
    );
    let bytes = load(&file)?;
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Ok((bytes, "image/png"));
    }
    if bytes.starts_with(&[255, 216]) {
        return Ok((bytes, "image/jpeg"));
    }
    let mut out = std::io::Cursor::new(vec![]);
    image::open(file)?.write_to(&mut out, image::ImageFormat::Png)?;
    Ok((out.into_inner(), "image/png"))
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
    let mut approx = 0;
    for v in &m.vertices {
        let mut a = match v.weight_kind {
            0 => [1., 0., 0., 0.],
            1 | 3 => [v.weights[0], 1. - v.weights[0], 0., 0.],
            _ => v.weights,
        };
        if v.weight_kind >= 3 {
            approx += 1
        }
        let sum: f32 = a.iter().sum();
        ensure!(sum.is_finite() && sum > 0., "ウェイト総和が不正");
        for (j, x) in a.iter_mut().enumerate() {
            ensure!(*x >= 0., "負のウェイト");
            *x /= sum;
            let k = if *x > 0. { v.bones[j] as usize } else { 0 };
            ensure!(k < m.bones.len(), "ウェイトのボーン範囲外");
            js.extend((k as u16).to_le_bytes());
        }
        ws.push(a);
    }
    if approx > 0 {
        eprintln!("SDEF/QDEF {approx} 頂点を線形スキニングで近似")
    }
    let joints = w.access(&js, n, "VEC4", 5123);
    let weights = w.floats(ws.into_iter(), false)?;
    let mut names = vec![];
    let mut targets = vec![];
    for a in &m.morphs {
        if let Offsets::Vertex(v) = &a.offsets {
            ensure!(n * (names.len() + 1) <= 16_000_000, "モーフ展開サイズ過大");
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
        eprintln!(
            "頂点以外のモーフ {} 件はGLBに保持されません",
            m.morphs.len() - names.len()
        )
    }
    let mut prim = vec![];
    let mut mats = vec![];
    let mut imgs = vec![];
    let mut textures = vec![];
    let mut cache = HashMap::new();
    let mut at: usize = 0;
    for mat in &m.materials {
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
    let mut meta = json!({"mdsPmx":fingerprint(&m.write()?),"mdsScale":s});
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
        ensure!(times.len() * names.len() <= LIMIT, "表情サンプル過多");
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
    if !channels.is_empty() {
        doc["animations"] = json!([{"name":"Motion","channels":channels,"samplers":samplers}]);
    }
    if let Some(author) = author {
        vrm::attach(&mut doc, m, author)?
    }
    doc["buffers"] = json!([{"byteLength":w.bin.len()}]);
    doc["bufferViews"] = json!(w.views);
    doc["accessors"] = json!(w.accessors);
    eprintln!("GLBでは材質を近似。IK、付与親、物理設定は保存されません。再生用は --bake を使用してください");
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
