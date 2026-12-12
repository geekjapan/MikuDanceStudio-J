use mds_formats::{pmd::Pmd, pmx::Pmx};
use mds_skin::{Mat4, Skin, View};
use std::fmt::Write;
use std::path::Path;
use std::str::SplitWhitespace;

fn word<'a>(words: &mut SplitWhitespace<'a>) -> Result<&'a str, String> {
    words.next().ok_or_else(|| "missing argument".into())
}

fn float(words: &mut SplitWhitespace) -> Result<f32, String> {
    let text = word(words)?;
    u32::from_str_radix(text, 16)
        .map(f32::from_bits)
        .map_err(|_| format!("bad float {text}"))
}

fn floats<const N: usize>(words: &mut SplitWhitespace) -> Result<[f32; N], String> {
    let mut result = [0.0; N];
    for value in &mut result {
        *value = float(words)?;
    }
    Ok(result)
}

fn entry<'a, T>(items: &'a mut [T], index: &str) -> Result<&'a mut T, String> {
    index
        .parse::<usize>()
        .ok()
        .and_then(|i| items.get_mut(i))
        .ok_or_else(|| format!("bad index {index}"))
}

struct Model {
    skin: Skin,
    pose: Option<mds_pose::model::Model>,
}

fn load(dir: &Path, file: &str) -> Result<(Model, Option<Pmx>), String> {
    let data = std::fs::read(dir.join(file)).map_err(|e| format!("{file}: {e}"))?;
    if data.starts_with(b"Pmd") {
        let pmd = Pmd::read(&data).map_err(|e| format!("{e:?}"))?;
        let skin = Skin::from_pmd(&pmd).map_err(|e| format!("{e:?}"))?;
        return Ok((Model { skin, pose: None }, None));
    }
    let pmx = Pmx::read(&data).map_err(|e| format!("{e:?}"))?;
    let pose = mds_pose::model::Model::from_pmx(0, &pmx).map_err(|e| format!("{e:?}"))?;
    let skin = Skin::from_pmx(&pmx).map_err(|e| format!("{e:?}"))?;
    Ok((
        Model {
            skin,
            pose: Some(pose),
        },
        Some(pmx),
    ))
}

fn hex(out: &mut String, values: impl IntoIterator<Item = f32>) {
    for v in values {
        write!(out, " {:08x}", v.to_bits()).unwrap();
    }
}

fn print(out: &mut String, model: &Model) {
    let skin = &model.skin;
    let stride = skin.stride();
    for (i, edge) in skin.edge.iter().enumerate() {
        write!(out, "v {i}").unwrap();
        hex(out, skin.main[stride * i..stride * (i + 1)].iter().copied());
        hex(out, edge.position);
        writeln!(out, " {:08x}", edge.diffuse).unwrap();
    }
    for (i, m) in skin.materials.iter().enumerate() {
        write!(out, "m {i}").unwrap();
        let [r, g, b, _] = m.diffuse_mirror;
        hex(out, [r, g, b, m.diffuse[3]]);
        hex(out, m.specular);
        hex(out, m.ambient);
        hex(out, [m.specular_power]);
        hex(out, m.edge_color);
        hex(out, [m.edge_size]);
        out.push('\n');
    }
    for (i, r) in model
        .pose
        .iter()
        .flat_map(|p| &p.bone_morph_offsets)
        .enumerate()
    {
        write!(out, "b {i} {}", r.bone_index).unwrap();
        hex(out, r.translation);
        hex(out, r.rotation);
        out.push('\n');
    }
}

pub fn run(dir: &Path, cases: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut model: Option<(Model, Option<Pmx>)> = None;
    let mut weights = Vec::new();
    let mut bones = Vec::new();
    let mut view = View {
        world: Mat4::IDENTITY,
        camera_position: [0.0; 3],
        camera_fov: 0.0,
        edge_scale: 1.0,
        self_shadow: false,
    };
    for line in cases.lines() {
        let mut words = line.split_whitespace();
        let Some(op) = words.next() else { continue };
        if op.starts_with('#') {
            continue;
        }
        if op == "model" {
            let file = word(&mut words)?;
            let (m, pmx) = load(dir, file)?;
            let kind = if m.skin.is_pmx() { "pmx" } else { "pmd" };
            let (n, stride) = (m.skin.vertex_count(), 4 * m.skin.stride());
            writeln!(out, "model {file} {kind} vertices {n} stride {stride}").unwrap();
            weights = vec![0.0; m.skin.morph_count()];
            bones = vec![Mat4::IDENTITY; m.skin.bone_count()];
            model = Some((m, pmx));
            view.edge_scale = 1.0;
            continue;
        }
        let (m, pmx) = model
            .as_mut()
            .ok_or_else(|| format!("no model before {op}"))?;
        match op {
            "qdef" => {
                let pmx = pmx.as_mut().ok_or("qdef requires PMX")?;
                for v in words {
                    entry(&mut pmx.vertices, v)?.weight_kind = 4;
                }
                m.skin = Skin::from_pmx(pmx).map_err(|e| format!("{e:?}"))?;
            }
            "case" => {
                writeln!(out, "case {}", word(&mut words)?).unwrap();
                weights = vec![0.0; m.skin.morph_count()];
                bones = vec![Mat4::IDENTITY; m.skin.bone_count()];
                view.world = Mat4::IDENTITY;
            }
            "world" => view.world = Mat4(floats(&mut words)?),
            "camera" => {
                view.camera_position = floats(&mut words)?;
                view.camera_fov = float(&mut words)?;
            }
            "edge" => view.edge_scale = float(&mut words)?,
            "shadow" => {
                view.self_shadow = word(&mut words)?
                    .parse::<i32>()
                    .map_err(|_| "bad shadow flag")? as u8
                    != 0
            }
            "morph" => {
                let i = word(&mut words)?;
                *entry(&mut weights, i)? = float(&mut words)?;
            }
            "bone" => {
                let i = word(&mut words)?;
                *entry(&mut bones, i)? = Mat4(floats(&mut words)?);
            }
            "end" => {
                m.skin.apply_morphs(&weights);
                m.skin.update(&weights, &bones, &view);
                if let Some(pose) = &mut m.pose {
                    for (morph, &w) in pose.morphs.iter_mut().zip(&weights) {
                        morph.value = w;
                    }
                    mds_pose::pose::apply_morphs(pose);
                }
                print(&mut out, m);
            }
            _ => return Err(format!("unknown case line {line}")),
        }
    }
    Ok(out)
}
