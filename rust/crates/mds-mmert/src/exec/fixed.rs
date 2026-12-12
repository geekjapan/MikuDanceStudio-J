//! D3D9 の固定機能。プログラムを省いた段だけを補い、指定のある段とは
//! SM 2 のレジスターでつなぐ。状態の既定値は BeginPass 前の材質ごとに決まる。
use std::fmt::Write;

use mds_fx::ast::{StateAssignment, StateValue, Value};
use mds_mme::fx::Fx;

use super::{bind, material_texture_slot, state, Draw, Gpu, Shader, Slot, Stage};
use crate::shader::Loc;

const COUNT: usize = 8;
// WGSL の VertexState（行列 2 個、6 ベクトル、各段の座標設定）と
// PixelState（定数色、フラグ、各段の Combiner）を vec4 単位で数える。
const VERTEX_ROWS: usize = 4 + 4 + 6 + COUNT;
const PIXEL_ROWS: usize = 2 + 4 * COUNT;
const DISABLE: u32 = 1;
const MODULATE: u32 = 4;
const ADD: u32 = 7;
const CAMERA_NORMAL: u32 = 0x10000;

/// WORLD はフレーム変換と逆変換の積。逆行列の丸めで全成分に残る
/// 同次座標の倍率を戻し、固定頂点処理と VS に同じアフィン変換を渡す。
pub(super) fn affine_scene(scene: &bind::Scene) -> Option<bind::Scene> {
    let m = scene.world;
    let w = m[15];
    if w > 0.0 && w != 1.0 && m[3] == 0.0 && m[7] == 0.0 && m[11] == 0.0 {
        Some(bind::Scene {
            world: m.map(|v| v / w),
            ..scene.clone()
        })
    } else {
        None
    }
}

fn location(location: u32) -> Loc {
    Loc {
        location,
        kind: naga::ScalarKind::Float,
        components: 4,
    }
}

pub(super) fn vertex() -> Shader {
    let semantic = [
        ("position", 0),
        ("normal", 0),
        ("color", 0),
        ("texcoord", 0),
        ("texcoord", 1),
        ("texcoord", 2),
        ("texcoord", 3),
        ("texcoord", 4),
    ];
    Shader {
        stage: Stage::Vertex,
        entry: "fixed_vertex".into(),
        wgsl: include_str!("fixed_vertex.wgsl").into(),
        constants: Vec::new(),
        slots: vec![Slot::Uniform {
            cb: 0,
            rows: VERTEX_ROWS as u32,
        }],
        inputs: (0..8).map(location).collect(),
        outputs: (0..10).map(location).collect(),
        writes_depth: false,
        input_semantics: semantic
            .into_iter()
            .enumerate()
            .map(|(i, (name, index))| (i as u32, (name.into(), index)))
            .collect(),
    }
}

pub(super) fn fragment(vs: &Shader, count: usize) -> Shader {
    let mut wgsl = include_str!("fixed_pixel.wgsl").to_owned();
    let mut slots = vec![Slot::Uniform {
        cb: 0,
        rows: PIXEL_ROWS as u32,
    }];
    for reg in 0..count as u32 {
        let sampler = Slot::Sampler {
            reg,
            comparison: false,
        };
        let texture = Slot::Texture {
            reg,
            dim: wgpu::TextureViewDimension::D2,
            kind: naga::ScalarKind::Float,
        };
        writeln!(
            wgsl,
            "@group(1) @binding({}) var s{reg}: sampler;",
            sampler.binding()
        )
        .unwrap();
        writeln!(
            wgsl,
            "@group(1) @binding({}) var t{reg}: texture_2d<f32>;",
            texture.binding()
        )
        .unwrap();
        slots.extend([sampler, texture]);
    }
    // カスタム VS が書かない入力は wgpu で宣言できない。既定の色と UV を補う。
    wgsl.push_str("@fragment fn fixed_pixel(");
    let mut inputs = Vec::new();
    let mut varying = std::array::from_fn::<_, 10, _>(|i| match i {
        8 => "vec4f(1)".to_owned(),
        9 => "vec4f(0)".to_owned(),
        _ => "vec4f(0,0,0,1)".to_owned(),
    });
    for &loc in &vs.outputs {
        let n = loc.location;
        if let Some(name) = varying.get_mut(n as usize) {
            *name = format!("v{n}");
            write!(wgsl, "@location({n}) {name}: vec4f,").unwrap();
            inputs.push(loc);
        }
    }
    wgsl.push_str(") -> @location(0) vec4f {\nvar texels: array<vec4f,8>;\n");
    for (n, uv) in varying[..count].iter().enumerate() {
        writeln!(wgsl, "texels[{n}] = textureSample(t{n},s{n},{uv}.xy);").unwrap();
    }
    writeln!(
        wgsl,
        "return cascade({}, {}, texels);}}",
        varying[8], varying[9]
    )
    .unwrap();
    Shader {
        stage: Stage::Fragment,
        entry: "fixed_pixel".into(),
        wgsl,
        constants: Vec::new(),
        slots,
        inputs,
        outputs: vec![location(0)],
        writes_depth: false,
        input_semantics: Default::default(),
    }
}

#[derive(Clone, Copy)]
pub(super) enum Texture {
    None,
    Material(u8),
    Parameter(usize),
}

#[derive(Clone, Copy)]
enum Color {
    Literal([f32; 4]),
    Parameter(usize),
}

fn argb(n: u32) -> [f32; 4] {
    [16, 8, 0, 24].map(|k| ((n >> k) & 255) as f32 / 255.0)
}

impl Color {
    fn parse(v: &StateValue, fx: &Fx) -> Option<Self> {
        match v {
            StateValue::Value(Value::Expr(name)) => {
                let name = name.trim_start_matches('<').trim_end_matches('>').trim();
                fx.param_by_name(name).map(Self::Parameter)
            }
            StateValue::Value(Value::Vector(v)) => {
                let mut c = [0.0; 4];
                for (out, x) in c.iter_mut().zip(v) {
                    *out = match x {
                        Value::Float(f) => *f as f32,
                        Value::Int(i) => *i as f32,
                        _ => return None,
                    };
                }
                Some(Self::Literal(c))
            }
            _ => state::number(v).map(|n| Self::Literal(argb(n))),
        }
    }

    fn get(self, values: &[Vec<f32>]) -> [f32; 4] {
        match self {
            Self::Literal(color) => color,
            Self::Parameter(p) => match values[p].as_slice() {
                [n] => argb(*n as i32 as u32),
                [r, g, b, a, ..] => [*r, *g, *b, *a],
                _ => [0.0; 4],
            },
        }
    }
}

// 純正 D3DX9_43 の Material* はどれか一つの指定で D3DMATERIAL9 を新規に作る。
// <param> なら全要素を転送するが、float4(...) を直接書いた場合は先頭の値だけを使う。
fn material_value(v: &StateValue, fx: &Fx) -> Option<Color> {
    let StateValue::Value(v) = v else { return None };
    let v = if let Value::Vector(elements) = v {
        elements.first()?
    } else {
        v
    };
    let r = match v {
        Value::Float(n) => *n as f32,
        Value::Int(n) => *n as f32,
        Value::Expr(name) | Value::Ident(name) => {
            let name = name.trim_start_matches('<').trim_end_matches('>').trim();
            return fx.param_by_name(name).map(Color::Parameter);
        }
        _ => return None,
    };
    Some(Color::Literal([r, 0.0, 0.0, 0.0]))
}

#[derive(Default)]
struct Material {
    colors: [Option<Color>; 4],
    power: Option<Color>,
}

// D3DTOP と D3DTA の値は固定機能シェーダー側と共通。
fn code(v: &StateValue, prefix: &str, names: &[&str]) -> Option<u32> {
    if let StateValue::Value(Value::Ident(name)) = v {
        let name = name.to_ascii_uppercase();
        let name = name.strip_prefix(prefix).unwrap_or(&name);
        names.iter().position(|s| *s == name).map(|i| i as u32)
    } else {
        state::number(v)
    }
}

fn op(v: &StateValue) -> Option<u32> {
    code(
        v,
        "D3DTOP_",
        &[
            "",
            "DISABLE",
            "SELECTARG1",
            "SELECTARG2",
            "MODULATE",
            "MODULATE2X",
            "MODULATE4X",
            "ADD",
            "ADDSIGNED",
            "ADDSIGNED2X",
            "SUBTRACT",
            "ADDSMOOTH",
            "BLENDDIFFUSEALPHA",
            "BLENDTEXTUREALPHA",
            "BLENDFACTORALPHA",
            "BLENDTEXTUREALPHAPM",
            "BLENDCURRENTALPHA",
            "PREMODULATE",
            "MODULATEALPHA_ADDCOLOR",
            "MODULATECOLOR_ADDALPHA",
            "MODULATEINVALPHA_ADDCOLOR",
            "MODULATEINVCOLOR_ADDALPHA",
            "BUMPENVMAP",
            "BUMPENVMAPLUMINANCE",
            "DOTPRODUCT3",
            "MULTIPLYADD",
            "LERP",
        ],
    )
}

fn arg(v: &StateValue) -> Option<u32> {
    code(
        v,
        "D3DTA_",
        &[
            "DIFFUSE", "CURRENT", "TEXTURE", "TFACTOR", "SPECULAR", "TEMP", "CONSTANT",
        ],
    )
}

#[derive(Clone, Copy)]
struct Layer {
    color: [u32; 4],
    alpha: [u32; 4],
    result: u32,
    constant: Color,
    texture: Option<Texture>,
    coord: Option<u32>,
    transform: Option<u32>,
}

/// Wine の固定頂点処理は拡散色を参照しないパスで鏡面色も生成しない。
/// CURRENT は最初の段だけが頂点の拡散色を指す。
fn reads_diffuse(layers: &[Layer]) -> bool {
    for (i, layer) in layers.iter().enumerate() {
        let [op, a, b, c] = layer.color;
        let diffuse = |v: u32| v & 15 == 0 || (i == 0 && v & 15 == 1);
        if op == DISABLE {
            return i == 0;
        }
        if (op != 3 && diffuse(a))
            || (op != 2 && diffuse(b))
            || (matches!(op, 25 | 26) && diffuse(c))
        {
            return true;
        }
    }
    false
}

pub(super) struct Pass {
    pub vertex: bool,
    pub pixel: bool,
    pub samplers: Vec<wgpu::Sampler>,
    lighting: Option<bool>,
    specular: bool,
    normalize: bool,
    material: Option<Material>,
    factor: Color,
    pub alpha: state::AlphaTest,
    layers: [Layer; COUNT],
}

pub(super) struct Values {
    pub vertex: Option<Vec<u8>>,
    pub pixel: Option<Vec<u8>>,
    pub textures: [Texture; COUNT],
}

impl Values {
    pub fn uniform(&self, stage: Stage) -> Option<&[u8]> {
        match stage {
            Stage::Vertex => self.vertex.as_deref(),
            Stage::Fragment => self.pixel.as_deref(),
        }
    }
}

impl Pass {
    pub fn read(
        fx: &Fx,
        states: &[StateAssignment],
        vertex: bool,
        pixel: bool,
    ) -> Result<Self, String> {
        let mut pass = Self {
            vertex,
            pixel,
            samplers: Vec::new(),
            lighting: None,
            specular: true,
            normalize: false,
            material: None,
            factor: Color::Literal([1.0; 4]),
            alpha: state::AlphaTest {
                func: wgpu::CompareFunction::GreaterEqual,
                reference: 1,
            },
            layers: std::array::from_fn(|i| Layer {
                color: [0, 2, u32::from(i != 0), 1],
                alpha: [if i < 3 { MODULATE } else { DISABLE }, 2, 1, 1],
                result: 1,
                constant: Color::Literal([0.0; 4]),
                texture: None,
                coord: None,
                transform: None,
            }),
        };
        let mut alpha_test = true;
        for s in states {
            let name = s.name.to_ascii_lowercase();
            let v = &s.value;
            let index = s.index.unwrap_or(0) as usize;
            let invalid = || format!("invalid {} state at line {}", s.name, s.line);
            let Some(layer) = pass.layers.get_mut(index) else {
                if matches!(name.as_str(), "texture" | "colorop" | "alphaop") {
                    return Err(invalid());
                }
                continue;
            };
            match name.as_str() {
                "lighting" => pass.lighting = state::number(v).map(|n| n != 0),
                "specularenable" => pass.specular = state::number(v) != Some(0),
                "normalizenormals" => pass.normalize = state::number(v) == Some(1),
                "materialdiffuse" | "materialambient" | "materialspecular" | "materialemissive"
                | "materialpower" => {
                    let material = pass.material.get_or_insert_default();
                    let value = Some(material_value(v, fx).ok_or_else(invalid)?);
                    match name.as_str() {
                        "materialdiffuse" => material.colors[0] = value,
                        "materialambient" => material.colors[1] = value,
                        "materialspecular" => material.colors[2] = value,
                        "materialemissive" => material.colors[3] = value,
                        _ => material.power = value,
                    }
                }
                "texturefactor" => pass.factor = Color::parse(v, fx).ok_or_else(invalid)?,
                "alphatestenable" => alpha_test = state::number(v) != Some(0),
                "alphafunc" => pass.alpha.func = state::compare(v).ok_or_else(invalid)?,
                "alpharef" => pass.alpha.reference = state::number(v).ok_or_else(invalid)? as u8,
                "texture" => {
                    layer.texture = Some(match v {
                        StateValue::Texture(n) if !n.eq_ignore_ascii_case("null") => {
                            let p = fx.param_by_name(n).ok_or_else(invalid)?;
                            material_texture_slot(&fx.params[p].semantic)
                                .map_or(Texture::Parameter(p), Texture::Material)
                        }
                        _ => Texture::None,
                    })
                }
                "colorop" => layer.color[0] = op(v).ok_or_else(invalid)?,
                "alphaop" => layer.alpha[0] = op(v).ok_or_else(invalid)?,
                "colorarg1" => layer.color[1] = arg(v).ok_or_else(invalid)?,
                "colorarg2" => layer.color[2] = arg(v).ok_or_else(invalid)?,
                "colorarg0" => layer.color[3] = arg(v).ok_or_else(invalid)?,
                "alphaarg1" => layer.alpha[1] = arg(v).ok_or_else(invalid)?,
                "alphaarg2" => layer.alpha[2] = arg(v).ok_or_else(invalid)?,
                "alphaarg0" => layer.alpha[3] = arg(v).ok_or_else(invalid)?,
                "resultarg" => layer.result = arg(v).ok_or_else(invalid)?,
                "constant" => layer.constant = Color::parse(v, fx).ok_or_else(invalid)?,
                "texcoordindex" => layer.coord = state::number(v),
                "texturetransformflags" => {
                    layer.transform = code(
                        v,
                        "D3DTTFF_",
                        &["DISABLE", "COUNT1", "COUNT2", "COUNT3", "COUNT4"],
                    )
                }
                _ => {}
            }
        }
        if !alpha_test {
            pass.alpha.func = wgpu::CompareFunction::Always;
        }
        Ok(pass)
    }

    pub fn create_samplers(&mut self, gpu: &Gpu, states: &[StateAssignment]) {
        // ホストが使う 3 段に、FX から直接参照された段を加える。
        let count = states
            .iter()
            .filter_map(|s| s.index)
            .filter(|&i| i < COUNT as u32)
            .max()
            .unwrap_or(0)
            .max(2) as usize
            + 1;
        let border = gpu
            .features
            .contains(wgpu::Features::ADDRESS_MODE_CLAMP_TO_BORDER);
        for i in 0..count {
            let assignments: Vec<_> = states
                .iter()
                .filter(|s| s.index.unwrap_or(0) as usize == i)
                .cloned()
                .collect();
            let (_, mut desc) = state::sampler(&assignments, border, false);
            let has = |name: &str| {
                assignments
                    .iter()
                    .any(|s| s.name.eq_ignore_ascii_case(name))
            };
            if i == 0 && !has("AddressU") {
                desc.address_mode_u = wgpu::AddressMode::ClampToEdge;
            }
            if i == 0 && !has("AddressV") {
                desc.address_mode_v = wgpu::AddressMode::ClampToEdge;
            }
            // InitRenderStates はホストの第 0～2 段で MIPFILTER にも異方性を設定する。
            let host_filter = i < 3 && !has("MipFilter");
            if host_filter || !has("MinFilter") {
                desc.min_filter = wgpu::FilterMode::Linear;
            }
            if host_filter || !has("MagFilter") {
                desc.mag_filter = wgpu::FilterMode::Linear;
            }
            if host_filter {
                desc.mipmap_filter = wgpu::MipmapFilterMode::Linear;
                desc.lod_max_clamp = 32.0;
                desc.anisotropy_clamp = assignments
                    .iter()
                    .rfind(|s| s.name.eq_ignore_ascii_case("MaxAnisotropy"))
                    .and_then(|s| state::number(&s.value))
                    .unwrap_or(16)
                    .clamp(1, 16) as u16;
            }
            self.samplers.push(gpu.device.create_sampler(&desc));
        }
    }

    pub fn values(
        &self,
        values: &[Vec<f32>],
        d: &Draw,
        buffer: bool,
        viewport: super::Viewport,
        ps: &Shader,
    ) -> Values {
        let mut layers = self.layers;
        let mut textures = [Texture::None; COUNT];
        let mut coordinates = [[0.0; 4]; COUNT];
        let material = d.material.filter(|_| d.draw_type <= bind::DRAW_OBJECT);
        let toon = material.is_some_and(|m| m.toon);
        let base = material.is_some_and(|m| m.has_texture);
        let sphere = material.map_or(0, |m| m.sphere_mode);
        // ConfigureMaterialStages: トゥーン、通常テクスチャ、スフィアの順。
        // 通常テクスチャがなければスフィアを一段前に置く。
        for (i, l) in layers.iter_mut().enumerate() {
            let (slot, op, coord, transform) = if i == 0 && toon {
                (Texture::Material(2), MODULATE, CAMERA_NORMAL, 1)
            } else if i == usize::from(toon) && base {
                (Texture::Material(0), MODULATE, 0, 0)
            } else if i == usize::from(toon) + usize::from(base) && sphere != 0 {
                let (coord, transform) = if sphere == 3 {
                    (1, 0)
                } else {
                    (CAMERA_NORMAL, 2)
                };
                (
                    Texture::Material(1),
                    if sphere == 2 { ADD } else { MODULATE },
                    coord,
                    transform,
                )
            } else if i == 2 && toon {
                // InitRenderStates は第 2 段の COLOROP を止めても TCI と行列を残す。
                (Texture::None, DISABLE, CAMERA_NORMAL, 2)
            } else {
                (
                    Texture::None,
                    if i == 0 { MODULATE } else { DISABLE },
                    i as u32,
                    0,
                )
            };
            let texture = l.texture.unwrap_or(slot);
            textures[i] = texture;
            let present = match texture {
                Texture::None => false,
                Texture::Material(0) => base,
                Texture::Material(1) => sphere != 0,
                Texture::Material(_) => d.material.is_some_and(|m| m.textures.toon.is_some()),
                Texture::Parameter(_) => true,
            };
            if l.color[0] == 0 {
                l.color[0] = op;
            }
            if !present && l.color[1] & 15 == 2 {
                l.color[0] = DISABLE;
            }
            coordinates[i] = [
                l.coord.unwrap_or(coord) as f32,
                if l.transform == Some(0) {
                    0.0
                } else {
                    transform as f32
                },
                0.0,
                0.0,
            ];
        }
        let vertex = self.vertex.then(|| {
            let diffuse = if self.pixel {
                reads_diffuse(&layers)
            } else {
                ps.inputs.iter().any(|l| l.location == 8)
            };
            self.vertex_data(
                values,
                d,
                buffer,
                coordinates,
                viewport,
                self.specular && diffuse,
            )
        });
        let pixel = self.pixel.then(|| {
            let mut rows = vec![
                self.factor.get(values),
                [
                    u8::from(self.specular) as f32,
                    self.alpha.func as u32 as f32,
                    self.alpha.reference as f32,
                    0.0,
                ],
            ];
            for l in layers {
                rows.extend([
                    l.color.map(|n| n as f32),
                    l.alpha.map(|n| n as f32),
                    l.constant.get(values),
                    [l.result as f32, 0.0, 0.0, 0.0],
                ]);
            }
            debug_assert_eq!(rows.len(), PIXEL_ROWS);
            bytes(rows)
        });
        Values {
            vertex,
            pixel,
            textures,
        }
    }

    fn vertex_data(
        &self,
        values: &[Vec<f32>],
        d: &Draw,
        buffer: bool,
        coordinates: [[f32; 4]; COUNT],
        viewport: super::Viewport,
        highlight: bool,
    ) -> Vec<u8> {
        let scene = d.scene;
        let view = bind::mul(&scene.world, &scene.view);
        let clip = bind::mul(&view, &scene.projection);
        let colors = if let Some(material) = &self.material {
            let mut colors = material
                .colors
                .map(|color| color.map_or([0.0; 4], |c| c.get(values)));
            colors[2][3] = match material.power {
                Some(Color::Parameter(p)) => values[p].first().copied().unwrap_or(0.0),
                Some(Color::Literal(c)) => c[0],
                None => 0.0,
            };
            colors
        } else {
            d.material.map_or([[0.0; 4]; 4], |m| {
                [
                    m.diffuse,
                    m.mirror,
                    [m.specular[0], m.specular[1], m.specular[2], m.power],
                    [m.ambient[0], m.ambient[1], m.ambient[2], 0.0],
                ]
            })
        };
        let [mut diffuse, mut ambient, mut specular, emissive] = colors;
        let mut light = [0.0; 4];
        for i in 0..3 {
            ambient[i] = emissive[i] + ambient[i] * scene.light_ambient[i];
            diffuse[i] *= scene.light_diffuse[i];
            specular[i] *= scene.light_specular[i];
            light[i] = -(0..3)
                .map(|k| scene.view[4 * k + i] * scene.light_direction[k])
                .sum::<f32>();
        }
        let length = light.iter().map(|x| x * x).sum::<f32>().sqrt();
        if length > 0.0 {
            light = light.map(|c| c / length);
        }
        let hull = matches!(d.draw_type, bind::DRAW_EDGE | bind::DRAW_SHADOW) && !buffer;
        let lit = self.lighting.unwrap_or(!buffer && !hull);
        let flags = [lit, hull, self.normalize, highlight].map(|b| f32::from(u8::from(b)));
        let mut rows = Vec::with_capacity(VERTEX_ROWS);
        rows.extend_from_slice(clip.as_chunks::<4>().0);
        rows.extend_from_slice(view.as_chunks::<4>().0);
        rows.extend([ambient, diffuse, specular, light, flags]);
        rows.push([viewport.width as f32, viewport.height as f32, 0.0, 0.0]);
        rows.extend(coordinates);
        debug_assert_eq!(rows.len(), VERTEX_ROWS);
        bytes(rows)
    }
}

fn bytes(rows: Vec<[f32; 4]>) -> Vec<u8> {
    rows.into_iter()
        .flatten()
        .flat_map(f32::to_le_bytes)
        .collect()
}
