//! Text interchange used by the application’s `--mds-mesh-dump` command.
//! The raw D3DX mesh, its hierarchy, and the editor's converted record are
//! distinct views: in particular the hierarchy stores local matrices and does
//! not synthesize the default material of the merged mesh.
use super::{
    collect_names, container, containers, frame_matrix, merge, resolve, xfile, AttributeRange,
    Child, Error, Mat4, Names, Node, Vertex,
};
use crate::{accessory, vac, Accessory};
use std::fmt::Write;
use std::path::Path;

fn quote(out: &mut String, bytes: Option<&[u8]>) {
    let Some(bytes) = bytes else {
        out.push_str(" -");
        return;
    };
    out.push_str(" \"");
    for &b in bytes {
        match b {
            b'"' | b'\\' | 0..=31 | 127..=255 => write!(out, "\\x{b:02X}").unwrap(),
            _ => out.push(b as char),
        }
    }
    out.push('"');
}

// C %.9g chooses the notation *after* rounding to nine significant digits.
fn number(x: f32) -> String {
    if !x.is_finite() {
        return x.to_string().to_ascii_lowercase();
    }
    let scientific = format!("{x:.8e}");
    let (m, e) = scientific.split_once('e').unwrap();
    let exponent = e.parse::<i32>().unwrap();
    let trim = |s: &str| s.trim_end_matches('0').trim_end_matches('.').to_owned();
    match exponent {
        -4..=7 => trim(&format!("{x:.*}", (8 - exponent) as usize)),
        8 => format!("{x:.0}"),
        _ => format!("{}e{exponent:+03}", trim(m)),
    }
}

fn floats(out: &mut String, values: &[f32]) {
    for &v in values {
        out.push(' ');
        out.push_str(&number(v));
    }
}

struct Geometry<'a> {
    vertices: &'a [Vertex],
    indices: &'a [u32],
    attributes: &'a [u32],
    table: &'a [AttributeRange],
    normals: bool,
    colors: Option<&'a [u32]>,
    uvs: bool,
}

impl Geometry<'_> {
    fn write(self, out: &mut String, section: &str) {
        let normals = u32::from(self.normals);
        let colors = u32::from(self.colors.is_some());
        let uvs = u32::from(self.uvs);
        let fvf = 2 | (normals << 4) | (colors << 6) | (uvs << 8);
        let stride = 12 + 12 * normals + 4 * colors + 8 * uvs;
        writeln!(
            out,
            "{section} fvf {fvf} options 544 vertices {} faces {} stride {stride}",
            self.vertices.len(),
            self.attributes.len()
        )
        .unwrap();
        out.push_str("decl 0 2 0 0\n");
        if self.normals {
            out.push_str("decl 12 2 3 0\n");
        }
        if self.colors.is_some() {
            writeln!(out, "decl {} 4 10 0", 12 + 12 * normals).unwrap();
        }
        if self.uvs {
            writeln!(out, "decl {} 1 5 0", stride - 8).unwrap();
        }
        for (i, v) in self.vertices.iter().enumerate() {
            write!(out, "v {i}").unwrap();
            floats(out, &v.position);
            if self.normals {
                floats(out, &v.normal);
            }
            if let Some(colors) = self.colors {
                write!(out, " {:08x}", colors[i]).unwrap();
            }
            if self.uvs {
                floats(out, &v.texcoord);
            }
            out.push('\n');
        }
        for (i, face) in self.indices.chunks_exact(3).enumerate() {
            writeln!(
                out,
                "f {i} {} {} {} {}",
                face[0], face[1], face[2], self.attributes[i]
            )
            .unwrap();
        }
        writeln!(out, "table {}", self.table.len()).unwrap();
        for t in self.table {
            writeln!(
                out,
                "t {} {} {} {} {}",
                t.id, t.face_start, t.face_count, t.vertex_start, t.vertex_count
            )
            .unwrap();
        }
    }
}

fn material(out: &mut String, colors: &[[f32; 4]; 4], power: f32) {
    floats(out, colors.as_flattened());
    floats(out, &[power]);
}

fn record(out: &mut String, name: &str, acc: &Accessory) {
    Geometry {
        vertices: &acc.vertices,
        indices: &acc.indices,
        attributes: &acc.face_material,
        table: &acc.attribute_table,
        normals: true,
        colors: None,
        uvs: true,
    }
    .write(out, "record");
    writeln!(out, "materials {}", acc.materials.len()).unwrap();
    for (i, m) in acc.materials.iter().enumerate() {
        write!(out, "rm {i}").unwrap();
        material(
            out,
            &[m.diffuse, m.ambient, m.specular, m.emissive],
            m.power,
        );
        write!(out, " {}", m.texture.kind as u32).unwrap();
        quote(out, Some(m.texture.primary.text.as_bytes()));
        quote(out, Some(m.texture.sphere.text.as_bytes()));
        out.push('\n');
    }
    out.push_str("name");
    let (encoded, _, _) = encoding_rs::SHIFT_JIS.encode(name);
    quote(out, Some(&encoded[..encoded.len().min(100)]));
    let state = &acc.state;
    write!(out, "\nplace {}", u8::from(state.visible)).unwrap();
    floats(out, &[state.scale]);
    floats(out, &state.position);
    floats(out, &state.rotation);
    writeln!(
        out,
        " {} {} {} {} {}",
        u8::from(state.shadow_enabled),
        state.parent_model,
        state.parent_bone,
        number(state.opacity),
        u8::from(state.additive_blend)
    )
    .unwrap();
}

fn frame_line(out: &mut String, depth: usize, name: Option<&str>, matrix: Mat4) {
    write!(out, "frame {depth}").unwrap();
    quote(out, name.map(str::as_bytes));
    floats(out, &matrix.0);
    out.push('\n');
}

fn container_line(out: &mut String, node: &Node, names: &Names) -> Result<(), Error> {
    // The hierarchy loader retains the empty parent of a zero-face mesh,
    // although the flattened mesh loader rejects the file.
    let c = match container(node, Mat4::IDENTITY, names) {
        Err(super::EMPTY_FACES) => None,
        other => other?,
    };
    if let Some(c) = c {
        out.push_str("container");
        quote(out, node.name.as_deref().map(str::as_bytes));
        writeln!(
            out,
            " vertices {} faces {} materials {}",
            c.vertices.len(),
            c.indices.len() / 3,
            c.materials.len()
        )
        .unwrap();
    }
    Ok(())
}

fn hierarchy<'a>(
    out: &mut String,
    node: &'a Node,
    names: &Names<'a>,
    depth: usize,
) -> Result<(), Error> {
    if node.kind == "Mesh" {
        frame_line(out, depth, None, Mat4::IDENTITY);
        return container_line(out, node, names);
    }
    let mut matrix = Mat4::IDENTITY;
    let mut meshes = Vec::new();
    let mut children = Vec::new();
    for child in &node.children {
        let n = resolve(child, names)?;
        match n.kind.as_str() {
            "FrameTransformMatrix" => matrix = frame_matrix(n)?,
            "Mesh" => meshes.push(n),
            "Frame" if matches!(child, Child::Node(_)) => children.push(n),
            "Frame" => return Err(Error::Invalid("frame reference")),
            _ => {}
        }
    }
    frame_line(out, depth, node.name.as_deref(), matrix);
    for n in meshes {
        container_line(out, n, names)?;
    }
    for n in children {
        hierarchy(out, n, names, depth + 1)?;
    }
    Ok(())
}

fn describe_x(out: &mut String, data: &[u8]) -> Result<Option<Accessory>, Error> {
    let nodes = xfile::parse(data)?;
    let roots: Vec<_> = nodes
        .iter()
        .filter(|n| matches!(n.kind.as_str(), "Mesh" | "Frame"))
        .collect();
    if roots.is_empty() {
        return Err(Error::NoMesh);
    }
    let mut names = Names::new();
    collect_names(&nodes, &mut names);

    let mut frames = String::new();
    let depth = usize::from(roots.len() > 1);
    if depth != 0 {
        frame_line(&mut frames, 0, None, Mat4::IDENTITY);
    }
    for root in roots {
        hierarchy(&mut frames, root, &names, depth)?;
    }

    let parts = match containers(&nodes, &names) {
        Err(Error::NoMesh | super::EMPTY_FACES) => {
            out.push_str("raw hr 0x80004005\n");
            out.push_str(&frames);
            return Ok(None);
        }
        other => other?,
    };
    let mut colors = Vec::new();
    if parts.iter().any(|p| p.colors.is_some()) {
        for part in &parts {
            if let Some(values) = &part.colors {
                colors.extend_from_slice(values);
            } else {
                colors.resize(colors.len() + part.vertices.len(), 0x00ff_ffff);
            }
        }
    }
    let mesh = merge(parts)?;
    Geometry {
        vertices: &mesh.vertices,
        indices: &mesh.indices,
        attributes: &mesh.face_material,
        table: &mesh.attribute_table,
        normals: mesh.has_normals,
        colors: mesh.has_colors.then_some(&colors),
        uvs: mesh.has_texcoords,
    }
    .write(out, "raw");
    writeln!(out, "materials {}", mesh.materials.len()).unwrap();
    for (i, m) in mesh.materials.iter().enumerate() {
        write!(out, "m {i}").unwrap();
        material(
            out,
            &[m.diffuse, m.ambient, m.specular, m.emissive],
            m.power,
        );
        quote(out, m.texture.as_deref());
        out.push('\n');
    }
    out.push_str(&frames);
    accessory::from_mesh(mesh).map(Some)
}

/// Invalid mesh contents are part of the report. An unreadable input file is
/// a command error and cannot be represented as a successful dump.
pub fn describe(path: &Path) -> Result<String, Error> {
    let data = std::fs::read(path).map_err(|e| Error::Io(format!("{}: {e}", path.display())))?;
    let file = path.file_name().unwrap_or_default().to_string_lossy();
    let mut out = String::from("mds-mesh-dump 1\nfile");
    quote(&mut out, Some(file.as_bytes()));
    out.push('\n');
    if path.to_string_lossy().contains(".vac") {
        let vac = vac::parse(&data);
        let name = vac.mesh.rsplit(['/', '\\']).next().unwrap_or_default();
        match vac::load_vac(path) {
            Ok(acc) => record(&mut out, name, &acc),
            Err(_) => out.push_str("record failed\n"),
        }
    } else {
        match describe_x(&mut out, &data) {
            Ok(Some(acc)) => record(&mut out, &file, &acc),
            Ok(None) => out.push_str("record failed\n"),
            Err(e) => {
                let hr: u32 = match e {
                    Error::BadHeader if !data.starts_with(b"xof ") => 0x8876038c,
                    Error::BadHeader => 0x8876038d,
                    Error::Syntax(_) | Error::Unsupported(_) | super::SHORT_MATRIX => 0x88760390,
                    _ => 0x80004005,
                };
                writeln!(
                    out,
                    "raw hr 0x{hr:08x}\nframes hr 0x{hr:08x}\nrecord failed"
                )
                .unwrap();
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_frame_and_sparse_vertex_colors() {
        // D3DX9_43 color words from the Windows x64 app. The geometry uses the
        // Intel reciprocal table of the Windows golden files on every CPU.
        let data = b"xof 0302txt 0032\nFrame Root { Mesh T {
            3; 0.0;0.0;0.0;, 1.0;1.0;0.0;, 0.0;1.0;0.0;;
            1; 3;0,1,2;;
            MeshVertexColors { 2; 0;1.0;0.5;0.1;1.0;;, 1;0.37;0.9;0.33;0.0;;; }
        } }";
        let mut text = String::new();
        let record = describe_x(&mut text, data).unwrap().unwrap();
        assert!(record.normals_computed);
        assert!(text.starts_with(
            "raw fvf 66 options 544 vertices 3 faces 1 stride 16\ndecl 0 2 0 0\ndecl 12 4 10 0\n"
        ));
        assert!(text.contains("v 0 0 0 0 ffff801a\nv 1 0.99999994 0.99999994 0 005ee654\nv 2 0 0.99999994 0 00ffffff\n"));
        assert!(text.ends_with("frame 0 \"Root\" 1 0 0 0 0 1 0 0 0 0 1 0 0 0 0 1\ncontainer \"T\" vertices 3 faces 1 materials 0\n"));
    }

    #[test]
    fn escaping_and_nine_digit_format() {
        let mut text = String::new();
        quote(&mut text, Some(b"X\"\\\x1F\x7F\x80~"));
        assert_eq!(text, r#" "X\x22\x5C\x1F\x7F\x80~""#);
        assert_eq!(number(-0.0), "-0");
        assert_eq!(number(0.1), "0.100000001");
        assert_eq!(number(1e8), "100000000");
        assert_eq!(number(1e9), "1e+09");
        assert_eq!(number(1e-5), "9.99999975e-06");
    }
}
