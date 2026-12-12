use super::resources::{Resource, Semantic};
use super::{float, Log, Report, Runtime};
use fx_oracles::{Effect, Parameter, Value};

type Entry = (u8, &'static str, u32, u32, u32);

const SEMANTICS: &[Entry] = &[
    (0x00, "World", 2, 3, 16),
    (0x01, "WorldInverse", 2, 3, 16),
    (0x02, "WorldTranspose", 2, 3, 16),
    (0x03, "WorldInverseTranspose", 2, 3, 16),
    (0x04, "View", 2, 3, 16),
    (0x05, "ViewInverse", 2, 3, 16),
    (0x06, "ViewTranspose", 2, 3, 16),
    (0x07, "ViewInverseTranspose", 2, 3, 16),
    (0x08, "Projection", 2, 3, 16),
    (0x09, "ProjectionInverse", 2, 3, 16),
    (0x0a, "ProjectionTranspose", 2, 3, 16),
    (0x0b, "ProjectionInverseTranspose", 2, 3, 16),
    (0x0c, "WorldView", 2, 3, 16),
    (0x0d, "WorldViewInverse", 2, 3, 16),
    (0x0e, "WorldViewTranspose", 2, 3, 16),
    (0x0f, "WorldViewInverseTranspose", 2, 3, 16),
    (0x10, "ViewProjection", 2, 3, 16),
    (0x11, "ViewProjectionInverse", 2, 3, 16),
    (0x12, "ViewProjectionTranspose", 2, 3, 16),
    (0x13, "ViewProjectionInverseTranspose", 2, 3, 16),
    (0x14, "WorldViewProjection", 2, 3, 16),
    (0x15, "WorldViewProjectionInverse", 2, 3, 16),
    (0x16, "WorldViewProjectionTranspose", 2, 3, 16),
    (0x17, "WorldViewProjectionInverseTranspose", 2, 3, 16),
    (0x18, "Diffuse", 1, 3, 4),
    (0x19, "Ambient", 1, 3, 4),
    (0x1a, "Emissive", 1, 3, 4),
    (0x1b, "Specular", 1, 3, 4),
    (0x1f, "Position", 1, 3, 4),
    (0x20, "Direction", 1, 3, 4),
    (0x1c, "ToonColor", 1, 3, 4),
    (0x1d, "EdgeColor", 1, 3, 4),
    (0x1e, "SpecularPower", 1, 3, 255),
    (0x21, "ViewportPixelSize", 1, 3, 2),
    (0x22, "Time", 0, 3, 1),
    (0x23, "ElapsedTime", 0, 3, 1),
    (0x24, "Time2", 0, 3, 1),
    (0x25, "ElapsedTime2", 0, 3, 1),
    (0x26, "RenderColorTarget", 4, 5, 0),
    (0x27, "RenderDepthStencilTarget", 4, 5, 0),
    (0x28, "ControlObject", 1, 3, 255),
    (0x29, "MaterialTexture", 4, 5, 0),
    (0x2a, "MaterialSphereMap", 4, 5, 0),
    (0x2b, "MaterialToonTexture", 4, 5, 0),
    (0x2f, "MousePosition", 1, 3, 2),
    (0x30, "LeftMouseDown", 1, 3, 4),
    (0x31, "MiddleMouseDown", 1, 3, 4),
    (0x32, "RightMouseDown", 1, 3, 4),
    (0x2d, "AnimatedTexture", 4, 5, 0),
    (0x2e, "OffScreenRenderTarget", 4, 5, 0),
    (0x33, "TextureValue", 1, 3, 4),
    (0x4a, "AddingTexture", 1, 3, 4),
    (0x4b, "MultiplyingTexture", 1, 3, 4),
    (0x4c, "AddingSphereTexture", 1, 3, 4),
    (0x4d, "MultiplyingSphereTexture", 1, 3, 4),
    (0x4e, "GroundShadowColor", 1, 3, 4),
];

const NAMES: &[Entry] = &[
    (0x34, "matWorld", 2, 3, 16),
    (0x14, "matWorldViewProj", 2, 3, 16),
    (0x35, "matLightViewProj", 2, 3, 16),
    (0x36, "matRotate", 2, 3, 16),
    (0x39, "EgColor", 1, 3, 4),
    (0x1c, "ToonColor", 1, 3, 4),
    (0x37, "LightDir", 1, 3, 4),
    (0x3a, "SpcColor", 1, 3, 4),
    (0x38, "Place", 1, 3, 4),
    (0x3b, "DifColor", 1, 3, 4),
    (0x3c, "parthf", 0, 1, 1),
    (0x3d, "spadd", 0, 1, 1),
    (0x3e, "transp", 0, 1, 1),
    (0x3f, "use_texture", 0, 1, 1),
    (0x40, "use_spheremap", 0, 1, 1),
    (0x41, "use_subtexture", 0, 1, 1),
    (0x42, "use_toon", 0, 1, 1),
    (0x43, "VertexCount", 0, 2, 1),
    (0x44, "SubsetCount", 0, 2, 1),
    (0x45, "opadd", 0, 1, 1),
    (0x46, "TexCAdd", 1, 3, 4),
    (0x47, "TexCMul", 1, 3, 4),
    (0x48, "SphCAdd", 1, 3, 4),
    (0x49, "SphCMul", 1, 3, 4),
];

const READ_ANNOTATIONS: &[&str] = &[
    "ScriptOutput",
    "ScriptClass",
    "ScriptOrder",
    "Script",
    "ResourceName",
    "ResourceType",
    "Offset",
    "Speed",
    "SeekVariable",
    "TextureName",
    "ViewportRatio",
    "Dimensions",
    "Width",
    "Height",
    "Depth",
    "Miplevels",
    "Levels",
    "Format",
    "Description",
    "DefaultEffect",
    "ClearColor",
    "ClearDepth",
    "AntiAlias",
    "Function",
    "Target",
    "Name",
    "Item",
    "Object",
];

pub struct Control {
    pub param: String,
    pub name: String,
    pub item: String,
}

fn matches_shape(p: &Parameter<'_>, &(id, _, class, ty, len): &Entry, strict: bool) -> bool {
    let actual = if p.class == 3 { 2 } else { p.class };
    let count = p.rows * p.columns;
    if (actual == 2 && p.rows != 4) || (actual == 1 && p.rows != 1) {
        return false;
    }
    if class != actual {
        if strict {
            return false;
        }
        let convertible = match id {
            0x1e => actual == 0,
            0x28 => matches!(actual, 0 | 2),
            _ => class == 0 && actual == 1 && count == 1,
        };
        if !convertible {
            return false;
        }
    }
    if ty != p.ty
        && !(ty == 5 && p.ty == 7)
        && !(!strict && id == 0x28 && p.ty == 1 && p.columns == 1)
    {
        return false;
    }
    if !strict && p.elements != 0 && id != 0x33 {
        return false;
    }
    len == 255
        || len == count
        || !strict
            && match id {
                0x18..=0x20 => len == 4 && count == 3,
                0x30..=0x32 => true,
                _ => false,
            }
}

pub fn annotation(p: &Parameter<'_>, name: &str, required: bool, log: &mut Log) -> Option<String> {
    let Some(a) = p.annotation(name) else {
        if required {
            log.error(format!(
                "annotation '{name}' is not found. (parameter: {})",
                p.name
            ));
        }
        return None;
    };
    let value = a.handle.string();
    if value.is_none() {
        log.error(format!(
            "type of annotation '{name}' is invalid. (parameter: {})",
            p.name
        ));
    }
    value
}

fn named(name: &str) -> Option<&'static Entry> {
    NAMES.iter().find(|e| name.eq_ignore_ascii_case(e.1))
}

pub fn scan<'a>(
    rt: &Runtime<'_>,
    fx: &'a Effect,
    params: &[Parameter<'a>],
    log: &mut Log,
) -> (Vec<Resource<'a>>, Vec<Control>) {
    let mut resources = vec![];
    let mut controls = vec![];
    for p in params.iter().filter(|p| p.valid) {
        let semantic = SEMANTICS
            .iter()
            .find(|e| p.semantic.eq_ignore_ascii_case(e.1))
            .filter(|e| !(p.class == 4 && matches!(e.0, 0x18..=0x1b | 0x1e..=0x20)));
        let kind = if let Some(entry) = semantic {
            let valid = matches_shape(p, entry, false);
            if !valid {
                log.error(format!(
                    "type of parameter '{}' is invalid (semantic: {}).",
                    p.name, entry.1
                ));
            }
            if entry.0 == 0x28 && (p.flags & 1 == 0 || p.annotation("Name").is_some()) {
                if let Some(name) = annotation(p, "Name", true, log) {
                    let item = annotation(p, "Item", false, log).unwrap_or_default();
                    controls.push(Control {
                        param: p.name.clone(),
                        name,
                        item,
                    });
                }
            }
            if !valid {
                continue;
            }
            match entry.0 {
                0x26 => Semantic::Color,
                0x27 => Semantic::Depth,
                0x2d => Semantic::Animated,
                0x2e => Semantic::Offscreen,
                0x33 => Semantic::Value,
                _ => continue,
            }
        } else {
            if let Some(entry) = named(&p.name) {
                if matches_shape(p, entry, true) {
                    continue;
                }
                if (0x3f..=0x42).contains(&entry.0) {
                    log.error(format!("type of parameter '{}' is invalid.", p.name));
                }
            }
            if !matches!(p.ty, 5 | 7..=9) {
                continue;
            }
            Semantic::Texture
        };
        if p.flags & 1 != 0 && p.annotations.is_empty() {
            continue;
        }
        match Resource::parse(rt, fx, p, kind, log) {
            Ok(Some(resource)) => resources.push(resource),
            Ok(None) => (),
            Err(msg) => log.error(msg),
        }
    }
    (resources, controls)
}

fn ty(n: u32) -> &'static str {
    match n {
        0 => "void",
        1 => "bool",
        2 => "int",
        3 => "float",
        4 => "string",
        5 => "texture",
        6 => "texture1d",
        7 => "texture2d",
        8 => "texture3d",
        9 => "texturecube",
        10..=14 => "sampler",
        15 => "pixelshader",
        16 => "vertexshader",
        _ => "?",
    }
}

pub fn dump(out: &mut Report, params: &[Parameter<'_>]) {
    out.line(format!("parameters {}", params.len()));
    for p in params.iter().filter(|p| p.valid) {
        let annotations: Vec<_> = p
            .annotations
            .iter()
            .filter(|a| {
                READ_ANNOTATIONS
                    .iter()
                    .any(|name| a.name.eq_ignore_ascii_case(name))
            })
            .collect();
        if p.semantic.is_empty()
            && !(5..=9).contains(&p.ty)
            && named(&p.name).is_none()
            && annotations.is_empty()
        {
            continue;
        }
        let class = [
            "scalar",
            "vector",
            "matrix_rows",
            "matrix_columns",
            "object",
            "struct",
        ]
        .get(p.class as usize)
        .unwrap_or(&"?");
        let elements = if p.elements == 0 {
            String::new()
        } else {
            format!("[{}]", p.elements)
        };
        let literal = if p.flags & 1 != 0 { " literal" } else { "" };
        out.line(format!(
            "param {} {} {class} {} {}x{}{elements}{literal}",
            out.q(&p.name),
            out.q(&p.semantic),
            ty(p.ty),
            p.rows,
            p.columns
        ));
        for a in annotations {
            let value = match a.value() {
                Value::String(text) => out.q(&text),
                Value::Float(v) => v
                    .into_iter()
                    .map(|x| float(x, 9))
                    .collect::<Vec<_>>()
                    .join(","),
                Value::Int(v) => v
                    .into_iter()
                    .map(|x| if a.ty == 1 { i32::from(x != 0) } else { x })
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join(","),
                _ => "?".into(),
            };
            out.line(format!(
                "  ann {} {}{} = {value}",
                out.q(&a.name),
                ty(a.ty),
                a.rows * a.columns
            ));
        }
    }
}
