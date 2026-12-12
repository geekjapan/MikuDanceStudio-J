//! What `ID3DXEffect` reports for an effect, built from the mds-fx syntax tree: the
//! top-level parameters with their descriptions, annotations, and initial values, and the
//! techniques and passes with the shader profiles they compile.
//!
//! The getters follow the D3DX9 conversion rules the runtime relies on: `GetFloat`, `GetInt`,
//! and `GetBool` read scalars only, the array getters copy as many components as there are,
//! and numbers convert between bool, int, and float.

use mds_fx::{Annotation, Effect, Initializer, StateValue, Value};

pub const CLASS_SCALAR: u8 = 0;
pub const CLASS_VECTOR: u8 = 1;
pub const CLASS_MATRIX_ROWS: u8 = 2;
pub const CLASS_MATRIX_COLUMNS: u8 = 3;
pub const CLASS_OBJECT: u8 = 4;
pub const CLASS_STRUCT: u8 = 5;

pub const TYPE_VOID: u8 = 0;
pub const TYPE_BOOL: u8 = 1;
pub const TYPE_INT: u8 = 2;
pub const TYPE_FLOAT: u8 = 3;
pub const TYPE_STRING: u8 = 4;
pub const TYPE_TEXTURE: u8 = 5;
pub const TYPE_TEXTURE2D: u8 = 7;
pub const TYPE_TEXTURE3D: u8 = 8;
pub const TYPE_TEXTURECUBE: u8 = 9;

/// `D3DXPARAMETER_DESC` without the name: class, type, rows, columns, elements.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Desc {
    pub class: u8,
    pub ty: u8,
    pub rows: u32,
    pub columns: u32,
    pub elements: u32,
}

impl Desc {
    fn components(&self) -> usize {
        (self.rows * self.columns * self.elements.max(1)) as usize
    }

    pub fn is_numeric(&self) -> bool {
        matches!(self.ty, TYPE_BOOL | TYPE_INT | TYPE_FLOAT) && self.class <= CLASS_MATRIX_COLUMNS
    }

    fn is_scalar(&self) -> bool {
        self.rows == 1 && self.columns == 1 && self.elements == 0 && self.is_numeric()
    }

    pub fn is_texture(&self) -> bool {
        (TYPE_TEXTURE..=TYPE_TEXTURECUBE).contains(&self.ty)
    }
}

/// One component of a numeric value, already in the declared type.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Num {
    Bool(bool),
    Int(i32),
    Float(f32),
}

impl Num {
    pub fn float(self) -> f32 {
        match self {
            Num::Bool(b) => f32::from(u8::from(b)),
            Num::Int(i) => i as f32,
            Num::Float(f) => f,
        }
    }

    pub fn int(self) -> i32 {
        match self {
            Num::Bool(b) => i32::from(b),
            Num::Int(i) => i,
            Num::Float(f) => f as i32,
        }
    }

    pub fn bool(self) -> bool {
        match self {
            Num::Bool(b) => b,
            Num::Int(i) => i != 0,
            Num::Float(f) => f != 0.0,
        }
    }

    fn to_type(self, ty: u8) -> Num {
        match ty {
            TYPE_BOOL => Num::Bool(self.bool()),
            TYPE_INT => Num::Int(self.int()),
            _ => Num::Float(self.float()),
        }
    }
}

/// The value D3DX holds for a parameter or annotation.
#[derive(Clone, Debug, PartialEq)]
pub enum Data {
    Str(String),
    Nums(Vec<Num>),
    /// No value, or one this model cannot evaluate.
    None,
}

/// A parameter or an annotation: both are `D3DXHANDLE`s with a description in D3DX.
#[derive(Clone, Debug)]
pub struct Item {
    pub name: String,
    pub semantic: String,
    pub desc: Desc,
    /// `D3DX_PARAMETER_SHARED` (`Flags & 1`), which the oracle prints as `literal`.
    pub shared: bool,
    pub annotations: Vec<Item>,
    pub data: Data,
}

impl Item {
    /// The annotation `name`, matched without case like `SasFindAnnotation`.
    pub fn annotation(&self, name: &str) -> Option<&Item> {
        self.annotations
            .iter()
            .find(|a| a.name.eq_ignore_ascii_case(name))
    }

    pub fn get_string(&self) -> Option<&str> {
        match &self.data {
            Data::Str(s) if self.desc.ty == TYPE_STRING && self.desc.elements == 0 => Some(s),
            _ => None,
        }
    }

    fn nums(&self) -> Option<&[Num]> {
        match &self.data {
            Data::Nums(n) if self.desc.is_numeric() => Some(n),
            _ => None,
        }
    }

    fn scalar(&self) -> Option<Num> {
        if !self.desc.is_scalar() {
            return None;
        }
        self.nums()?.first().copied()
    }

    pub fn get_float(&self) -> Option<f32> {
        self.scalar().map(Num::float)
    }

    pub fn get_int(&self) -> Option<i32> {
        self.scalar().map(Num::int)
    }

    pub fn get_bool(&self) -> Option<bool> {
        self.scalar().map(Num::bool)
    }

    /// `GetVector`: the components of a scalar or vector over `seed`.
    pub fn get_vector(&self, mut seed: [f32; 4]) -> Option<[f32; 4]> {
        if self.desc.elements != 0 || self.desc.class > CLASS_VECTOR {
            return None;
        }
        for (s, n) in seed.iter_mut().zip(self.nums()?) {
            *s = n.float();
        }
        Some(seed)
    }

    /// `GetIntArray` / `GetFloatArray` / `GetBoolArray`: at most `count` components.
    pub fn get_array(&self, count: usize) -> Option<Vec<Num>> {
        Some(self.nums()?.iter().take(count).copied().collect())
    }

    pub fn set_int(&mut self, v: i32) {
        if self.desc.is_numeric() {
            if let Data::Nums(n) = &mut self.data {
                if let Some(first) = n.first_mut() {
                    *first = Num::Int(v).to_type(self.desc.ty);
                }
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct Pass {
    pub name: String,
    pub annotations: Vec<Item>,
    /// The compiled vertex shader: profile and entry function.
    pub vs: Option<(String, String)>,
    pub ps: Option<(String, String)>,
}

#[derive(Clone, Debug)]
pub struct Technique {
    pub name: String,
    pub annotations: Vec<Item>,
    pub passes: Vec<Pass>,
}

/// The D3DX side of one compiled effect.
#[derive(Clone, Debug)]
pub struct Fx {
    pub params: Vec<Item>,
    pub techniques: Vec<Technique>,
    /// Function name and parameter texts, for the PSIZE15 input probe.
    pub functions: Vec<(String, Vec<String>)>,
}

impl Fx {
    pub fn new(effect: &Effect) -> Fx {
        let ast = &effect.ast;
        let params = ast
            .globals
            .iter()
            .filter(|g| !g.modifiers.iter().any(|m| m == "static"))
            .map(|g| {
                // `float2 K[6][9]` is one array of 54 elements.
                let elements = if g.array.is_empty() {
                    0
                } else {
                    g.array
                        .iter()
                        .map(|d| fold(d).map_or(0, |v| v.int().max(0) as u32))
                        .product()
                };
                // D3DX reports top-level effect matrices as MATRIX_ROWS even when HLSL
                // packs the shader's constants column-major.
                let mut desc = shape(&g.ty, false);
                if desc.class == CLASS_STRUCT && ast.structs.iter().any(|s| s.name == g.ty) {
                    desc.rows = 0;
                    desc.columns = 0;
                }
                desc.elements = elements;
                let data = match &g.initializer {
                    Some(Initializer::Value(v)) => data(v, &desc),
                    _ if desc.is_numeric() => {
                        Data::Nums(vec![Num::Int(0).to_type(desc.ty); desc.components()])
                    }
                    _ => Data::None,
                };
                Item {
                    name: g.name.clone(),
                    semantic: g.semantic.clone().unwrap_or_default(),
                    desc,
                    shared: g.modifiers.iter().any(|m| m == "shared"),
                    annotations: annotations(&g.annotations),
                    data,
                }
            })
            .collect();
        let techniques = ast
            .techniques
            .iter()
            .map(|t| Technique {
                name: t.name.clone().unwrap_or_default(),
                annotations: annotations(&t.annotations),
                passes: t
                    .passes
                    .iter()
                    .map(|p| {
                        let shader = |state: &str| {
                            p.states.iter().rev().find_map(|s| match &s.value {
                                StateValue::Compile(c) if s.name.eq_ignore_ascii_case(state) => {
                                    Some((c.profile.clone(), c.function.clone()))
                                }
                                _ => None,
                            })
                        };
                        Pass {
                            name: p.name.clone().unwrap_or_default(),
                            annotations: annotations(&p.annotations),
                            vs: shader("VertexShader"),
                            ps: shader("PixelShader"),
                        }
                    })
                    .collect(),
            })
            .collect();
        let functions = ast
            .functions
            .iter()
            .map(|f| (f.name.clone(), f.params.clone()))
            .collect();
        Fx {
            params,
            techniques,
            functions,
        }
    }

    /// `GetParameterByName(NULL, name)`: an exact, case-sensitive top-level name.
    pub fn param_by_name(&self, name: &str) -> Option<usize> {
        self.params.iter().position(|p| p.name == name)
    }

    pub fn technique_by_name(&self, name: &str) -> Option<usize> {
        self.techniques.iter().position(|t| t.name == name)
    }
}

/// The description of a declared type. Unknown names (user structs) are `STRUCT`/`VOID`.
pub fn shape(ty: &str, column_major: bool) -> Desc {
    let ty = ty.trim();
    let object = |ty| Desc {
        class: CLASS_OBJECT,
        ty,
        rows: 0,
        columns: 0,
        elements: 0,
    };
    let lower = ty.to_ascii_lowercase();
    let obj = match lower.as_str() {
        "string" => Some(TYPE_STRING),
        "texture" => Some(TYPE_TEXTURE),
        "texture1d" => Some(6),
        "texture2d" => Some(TYPE_TEXTURE2D),
        "texture3d" => Some(TYPE_TEXTURE3D),
        "texturecube" => Some(TYPE_TEXTURECUBE),
        "sampler" => Some(10),
        "sampler1d" => Some(11),
        "sampler2d" => Some(12),
        "sampler3d" => Some(13),
        "samplercube" => Some(14),
        "pixelshader" => Some(15),
        "vertexshader" => Some(16),
        _ => None,
    };
    if let Some(t) = obj {
        return object(t);
    }
    match mds_fx::reflect::shape(ty, column_major) {
        Some(s) => Desc {
            class: s.class,
            ty: s.ty,
            rows: u32::from(s.rows),
            columns: u32::from(s.columns),
            elements: 0,
        },
        None => Desc {
            class: CLASS_STRUCT,
            ty: TYPE_VOID,
            rows: 1,
            columns: 1,
            elements: 0,
        },
    }
}

fn annotations(list: &[Annotation]) -> Vec<Item> {
    list.iter()
        .map(|a| {
            let desc = shape(&a.ty, false);
            Item {
                name: a.name.clone(),
                semantic: String::new(),
                desc,
                shared: false,
                annotations: Vec::new(),
                data: data(&a.value, &desc),
            }
        })
        .collect()
}

/// The value of an initializer in the declared type. A single number fills a vector, as
/// HLSL promotes a scalar.
fn data(v: &Value, desc: &Desc) -> Data {
    if desc.ty == TYPE_STRING {
        return match v {
            Value::Str(s) => Data::Str(s.clone()),
            _ => Data::None,
        };
    }
    if !desc.is_numeric() {
        return Data::None;
    }
    let mut out = Vec::new();
    if !flatten(v, desc.ty, &mut out) {
        return Data::None;
    }
    let n = desc.components();
    if out.len() == 1 && n > 1 {
        out = vec![out[0]; n];
    }
    if out.len() < n {
        out.resize(n, Num::Int(0));
    }
    out.truncate(n);
    Data::Nums(out.into_iter().map(|x| x.to_type(desc.ty)).collect())
}

fn flatten(v: &Value, ty: u8, out: &mut Vec<Num>) -> bool {
    match v {
        Value::Int(i) => out.push(Num::Int(*i as i32)),
        Value::Float(f) => out.push(Num::Float(*f as f32)),
        Value::Bool(b) => out.push(Num::Bool(*b)),
        Value::Vector(items) => return items.iter().all(|i| flatten(i, ty, out)),
        Value::Expr(text) => match mds_fx::numeric::fold(text) {
            Some(n) if ty == TYPE_FLOAT => out.push(Num::Float(n.float())),
            Some(n) if ty == TYPE_BOOL => out.push(Num::Bool(n.float() != 0.0)),
            Some(n) => out.push(Num::Int(n.int())),
            None => return false,
        },
        Value::Ident(t) if t == "true" || t == "false" => out.push(Num::Bool(t == "true")),
        _ => return false,
    }
    true
}

pub fn fold(expr: &str) -> Option<Num> {
    use mds_fx::numeric::Number;
    Some(match mds_fx::numeric::fold(expr)? {
        Number::Int(i) => Num::Int(i as i32),
        Number::Unsigned(u) => Num::Int(u as i32),
        Number::Float(f) => Num::Float(f),
        Number::Bool(b) => Num::Bool(b),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes() {
        let s = |t| {
            let d = shape(t, false);
            (d.class, d.ty, d.rows, d.columns)
        };
        assert_eq!(s("float4x4"), (CLASS_MATRIX_ROWS, TYPE_FLOAT, 4, 4));
        assert_eq!(s("matrix"), (CLASS_MATRIX_ROWS, TYPE_FLOAT, 4, 4));
        assert_eq!(s("float2"), (CLASS_VECTOR, TYPE_FLOAT, 1, 2));
        assert_eq!(s("texture2D"), (CLASS_OBJECT, TYPE_TEXTURE2D, 0, 0));
        assert_eq!(s("VS_OUT"), (CLASS_STRUCT, TYPE_VOID, 1, 1));
    }

    #[test]
    fn d3dx_numeric_initializers_preserve_int_bits_and_template_shapes() {
        let src = b"static const half3 Hidden = {1,2,3};
            int Mask = (0x1000000 | 1); int Shifted = 1 << 25;
            int Octal = 010; uint Last = 4294967295u;
            int Min = (-2147483647-1); int Max = 2147483647;
            int3 Bits = { 16777217, -16777219, 0xffffffff };
            vector<half,3> V=vector<half,3>(1,2,3);
            matrix<float,2,2> M={3,4,5,6};";
        let fx = Fx::new(&Effect::parse_bytes("types.fx".as_ref(), src).unwrap());
        assert_eq!(fx.params.len(), 9);
        let param = |name| &fx.params[fx.param_by_name(name).unwrap()];
        for (name, value) in [
            ("Mask", 16777217),
            ("Shifted", 33554432),
            ("Octal", 8),
            ("Last", -1),
            ("Min", i32::MIN),
            ("Max", i32::MAX),
        ] {
            assert_eq!(param(name).get_int(), Some(value), "{name}");
        }
        assert_eq!(
            param("Bits").data,
            Data::Nums(vec![Num::Int(16777217), Num::Int(-16777219), Num::Int(-1)])
        );
        assert_eq!(param("V").desc, shape("float3", false));
        assert_eq!(param("V").get_vector([0.0; 4]), Some([1.0, 2.0, 3.0, 0.0]));
        assert_eq!(param("M").desc, shape("float2x2", false));
        assert_eq!(
            param("M").data,
            Data::Nums([3.0, 4.0, 5.0, 6.0].map(Num::Float).to_vec())
        );
    }

    #[test]
    fn d3dx_constant_references_and_effect_defaults() {
        let src = b"static const int Mask=1<<24; int WithBit=Mask|1;
            static const int N=1+2; vector<float,N> V={3,4,5};
            static const half3 HV={1,2,3}; float3 FV=HV;
            typedef float Measure; Measure Length=2.5;
            int Deferred=true?1:2; float2 Invalid={1.0/0.0,1.0};";
        let fx = Fx::new(&Effect::parse_bytes("constants.fx".as_ref(), src).unwrap());
        let param = |name| &fx.params[fx.param_by_name(name).unwrap()];
        assert_eq!(param("WithBit").get_int(), Some(16777217));
        assert_eq!(param("V").desc, shape("float3", false));
        assert_eq!(param("FV").get_vector([0.0; 4]), Some([1.0, 2.0, 3.0, 0.0]));
        assert_eq!(param("Length").get_float(), Some(2.5));
        assert_eq!(param("Deferred").get_int(), Some(0));
        assert_eq!(param("Invalid").get_vector([0.0; 4]), Some([0.0; 4]));
    }

    #[test]
    fn folds_constants() {
        assert_eq!(fold("( 3 + 1 ) * 2"), Some(Num::Int(8)));
        assert_eq!(fold("127.0 / 255.0"), Some(Num::Float(127.0f32 / 255.0)));
        assert_eq!(fold("a + 1"), None);
    }
}
