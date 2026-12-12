pub mod texture;

use std::ffi::{c_char, c_void, CStr, CString};
use std::path::Path;
use std::ptr::{null, null_mut};
use windows::core::{IUnknown, IUnknown_Vtbl, Interface, HRESULT};
use windows::Win32::Graphics::Direct3D9::{IDirect3DBaseTexture9, IDirect3DDevice9};

type Object = *mut c_void;
type RawHandle = *const c_void;

#[repr(C)]
struct Define {
    name: *const c_char,
    value: *const c_char,
}

#[repr(C)]
#[derive(Default)]
struct EffectDesc {
    creator: *const c_char,
    parameters: u32,
    techniques: u32,
    functions: u32,
}

#[repr(C)]
#[derive(Default)]
struct ParamDesc {
    name: *const c_char,
    semantic: *const c_char,
    class: u32,
    ty: u32,
    rows: u32,
    columns: u32,
    elements: u32,
    annotations: u32,
    members: u32,
    flags: u32,
    bytes: u32,
}

#[repr(C)]
#[derive(Default)]
struct TechniqueDesc {
    name: *const c_char,
    passes: u32,
    annotations: u32,
}

#[repr(C)]
#[derive(Default)]
struct PassDesc {
    name: *const c_char,
    annotations: u32,
    vs: *const u32,
    ps: *const u32,
}

#[repr(C)]
struct BufferVtbl {
    base: IUnknown_Vtbl,
    data: unsafe extern "system" fn(Object) -> *const u8,
    size: unsafe extern "system" fn(Object) -> u32,
}

// ID3DXBaseEffect + ID3DXEffect. The skipped COM slots are pointer-sized.
#[repr(C)]
struct EffectVtbl {
    base: IUnknown_Vtbl,
    desc: unsafe extern "system" fn(Object, *mut EffectDesc) -> HRESULT,
    param_desc: unsafe extern "system" fn(Object, RawHandle, *mut ParamDesc) -> HRESULT,
    technique_desc: unsafe extern "system" fn(Object, RawHandle, *mut TechniqueDesc) -> HRESULT,
    pass_desc: unsafe extern "system" fn(Object, RawHandle, *mut PassDesc) -> HRESULT,
    function_desc: usize,
    param: unsafe extern "system" fn(Object, RawHandle, u32) -> RawHandle,
    param_by_name: unsafe extern "system" fn(Object, RawHandle, *const c_char) -> RawHandle,
    other_params: [usize; 2],
    technique: unsafe extern "system" fn(Object, u32) -> RawHandle,
    technique_by_name: unsafe extern "system" fn(Object, *const c_char) -> RawHandle,
    pass: unsafe extern "system" fn(Object, RawHandle, u32) -> RawHandle,
    pass_and_functions: [usize; 3],
    annotation: unsafe extern "system" fn(Object, RawHandle, u32) -> RawHandle,
    annotation_by_name: unsafe extern "system" fn(Object, RawHandle, *const c_char) -> RawHandle,
    values: [usize; 3],
    get_bool: unsafe extern "system" fn(Object, RawHandle, *mut i32) -> HRESULT,
    set_bools: usize,
    get_bools: unsafe extern "system" fn(Object, RawHandle, *mut i32, u32) -> HRESULT,
    set_int: unsafe extern "system" fn(Object, RawHandle, i32) -> HRESULT,
    get_int: unsafe extern "system" fn(Object, RawHandle, *mut i32) -> HRESULT,
    set_ints: usize,
    get_ints: unsafe extern "system" fn(Object, RawHandle, *mut i32, u32) -> HRESULT,
    set_float: usize,
    get_float: unsafe extern "system" fn(Object, RawHandle, *mut f32) -> HRESULT,
    set_floats: usize,
    get_floats: unsafe extern "system" fn(Object, RawHandle, *mut f32, u32) -> HRESULT,
    set_vector: usize,
    get_vector: unsafe extern "system" fn(Object, RawHandle, *mut [f32; 4]) -> HRESULT,
    matrices_and_vectors: [usize; 15],
    get_string: unsafe extern "system" fn(Object, RawHandle, *mut *const c_char) -> HRESULT,
    set_texture: unsafe extern "system" fn(Object, RawHandle, Object) -> HRESULT,
    get_texture:
        unsafe extern "system" fn(Object, RawHandle, *mut Option<IDirect3DBaseTexture9>) -> HRESULT,
    shaders_and_pool: [usize; 4],
    set_technique: unsafe extern "system" fn(Object, RawHandle) -> HRESULT,
    current_technique: usize,
    validate: unsafe extern "system" fn(Object, RawHandle) -> HRESULT,
}

#[cfg_attr(
    target_pointer_width = "64",
    link(name = "d3dx9_43", kind = "raw-dylib")
)]
#[cfg_attr(
    target_pointer_width = "32",
    link(
        name = "d3dx9_32",
        kind = "raw-dylib",
        import_name_type = "undecorated"
    )
)]
unsafe extern "system" {
    fn D3DXCreateEffectPool(pool: *mut Option<IUnknown>) -> HRESULT;
    fn D3DXCreateEffectFromFileW(
        device: Object,
        path: *const u16,
        defines: *const Define,
        include: Object,
        flags: u32,
        pool: Object,
        effect: *mut Option<IUnknown>,
        errors: *mut Option<IUnknown>,
    ) -> HRESULT;
    fn D3DXGetShaderVersion(shader: *const u32) -> u32;
    fn D3DXGetShaderInputSemantics(
        shader: *const u32,
        semantics: *mut [u32; 2],
        count: *mut u32,
    ) -> HRESULT;
}

/// D3DX strings can contain arbitrary Shift-JIS bytes. Keep one scalar per byte
/// until the output writer escapes it, including invalid byte sequences.
pub fn byte_string(bytes: &[u8]) -> String {
    bytes.iter().copied().map(char::from).collect()
}

pub fn c_string(s: &str) -> CString {
    CString::new(s.chars().map(|c| c as u8).collect::<Vec<_>>()).unwrap()
}

unsafe fn text(ptr: *const c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    byte_string(CStr::from_ptr(ptr).to_bytes())
}

fn buffer_bytes(buffer: &IUnknown) -> &[u8] {
    unsafe {
        let ptr = buffer.as_raw();
        let table = &**ptr.cast::<*const BufferVtbl>();
        let size = (table.size)(ptr);
        let bytes = (table.data)(ptr);
        if size == 0 || bytes.is_null() {
            return &[];
        }
        std::slice::from_raw_parts(bytes, size as usize)
    }
}

fn buffer_text(buffer: &IUnknown) -> Option<String> {
    let data = buffer_bytes(buffer);
    (!data.is_empty()).then(|| byte_string(data.split(|&b| b == 0).next().unwrap_or_default()))
}

pub struct Pool(IUnknown);

impl Pool {
    pub fn create() -> Option<Self> {
        let mut pool = None;
        unsafe {
            D3DXCreateEffectPool(&mut pool).ok().ok()?;
        }
        pool.map(Self)
    }
}

pub struct CompileError {
    pub hr: u32,
    pub message: Option<String>,
}

pub struct Effect(IUnknown);

#[derive(Clone, Copy)]
pub struct Handle<'a> {
    fx: &'a Effect,
    raw: RawHandle,
}

pub struct Metadata<'a> {
    pub creator: String,
    pub parameters: Vec<Parameter<'a>>,
    pub techniques: Vec<Technique<'a>>,
}

pub struct Parameter<'a> {
    pub handle: Handle<'a>,
    pub valid: bool,
    pub name: String,
    pub semantic: String,
    pub class: u32,
    pub ty: u32,
    pub rows: u32,
    pub columns: u32,
    pub elements: u32,
    pub flags: u32,
    pub bytes: u32,
    pub annotations: Vec<Parameter<'a>>,
    pub members: Vec<Parameter<'a>>,
}

pub enum Value {
    String(String),
    Float(Vec<f32>),
    Int(Vec<i32>),
    Failed,
    Unknown,
    Empty,
}

pub struct Technique<'a> {
    pub handle: Handle<'a>,
    pub name: String,
    pub valid: u32,
    pub annotations: Vec<Parameter<'a>>,
    pub passes: Vec<Pass<'a>>,
}

pub struct Pass<'a> {
    pub name: String,
    pub annotations: Vec<Parameter<'a>>,
    pub vs: Option<u16>,
    pub ps: Option<u16>,
    pub psize15: bool,
}

impl Effect {
    pub fn compile(
        device: &IDirect3DDevice9,
        path: &Path,
        mipmap: bool,
        flags: u32,
        pool: Option<&Pool>,
    ) -> Result<Self, CompileError> {
        let defines = [
            Define {
                name: c"_INDEX".as_ptr(),
                value: c"PSIZE15".as_ptr(),
            },
            Define {
                name: if mipmap {
                    c"MME_MIPMAP".as_ptr()
                } else {
                    null()
                },
                value: if mipmap { c"".as_ptr() } else { null() },
            },
            Define {
                name: null(),
                value: null(),
            },
        ];
        let mut effect = None;
        let mut errors = None;
        let hr = unsafe {
            D3DXCreateEffectFromFileW(
                device.as_raw(),
                super::wide(path.as_os_str()).as_ptr(),
                defines.as_ptr(),
                null_mut(),
                flags,
                pool.map_or(null_mut(), |p| p.0.as_raw()),
                &mut effect,
                &mut errors,
            )
        };
        if let Some(effect) = effect.filter(|_| hr.is_ok()) {
            return Ok(Self(effect));
        }
        let message = errors.and_then(|buffer| buffer_text(&buffer));
        Err(CompileError {
            hr: hr.0 as u32,
            message,
        })
    }

    fn table(&self) -> &EffectVtbl {
        unsafe { &**self.0.as_raw().cast::<*const EffectVtbl>() }
    }

    pub fn inspect(&self) -> Metadata<'_> {
        let mut desc = EffectDesc::default();
        let ptr = self.0.as_raw();
        unsafe {
            let _ = (self.table().desc)(ptr, &mut desc);
            Metadata {
                creator: text(desc.creator),
                parameters: (0..desc.parameters)
                    .map(|i| self.parameter((self.table().param)(ptr, null(), i)))
                    .collect(),
                techniques: (0..desc.techniques)
                    .map(|i| self.technique((self.table().technique)(ptr, i)))
                    .collect(),
            }
        }
    }

    pub fn named(&self, name: &str) -> Option<Parameter<'_>> {
        let raw = unsafe {
            (self.table().param_by_name)(self.0.as_raw(), null(), c_string(name).as_ptr())
        };
        (!raw.is_null()).then(|| self.parameter(raw))
    }

    pub fn find_technique(&self, meta: &Metadata<'_>, name: &str) -> Option<usize> {
        let raw =
            unsafe { (self.table().technique_by_name)(self.0.as_raw(), c_string(name).as_ptr()) };
        meta.techniques.iter().position(|t| t.handle.raw == raw)
    }

    fn annotations(&self, owner: RawHandle, count: u32) -> Vec<Parameter<'_>> {
        (0..count)
            .map(|i| {
                self.parameter(unsafe { (self.table().annotation)(self.0.as_raw(), owner, i) })
            })
            .collect()
    }

    fn parameter(&self, raw: RawHandle) -> Parameter<'_> {
        let mut d = ParamDesc::default();
        let ptr = self.0.as_raw();
        unsafe {
            let valid = (self.table().param_desc)(ptr, raw, &mut d).is_ok();
            Parameter {
                handle: Handle { fx: self, raw },
                valid,
                name: text(d.name),
                semantic: text(d.semantic),
                class: d.class,
                ty: d.ty,
                rows: d.rows,
                columns: d.columns,
                elements: d.elements,
                flags: d.flags,
                bytes: d.bytes,
                annotations: self.annotations(raw, d.annotations),
                members: if d.class == 5 && d.elements == 0 {
                    (0..d.members)
                        .map(|i| self.parameter((self.table().param)(ptr, raw, i)))
                        .collect()
                } else {
                    vec![]
                },
            }
        }
    }

    fn technique(&self, raw: RawHandle) -> Technique<'_> {
        let mut d = TechniqueDesc::default();
        let ptr = self.0.as_raw();
        unsafe {
            let _ = (self.table().technique_desc)(ptr, raw, &mut d);
            Technique {
                handle: Handle { fx: self, raw },
                name: text(d.name),
                valid: (self.table().validate)(ptr, raw).0 as u32,
                annotations: self.annotations(raw, d.annotations),
                passes: (0..d.passes)
                    .map(|i| self.pass((self.table().pass)(ptr, raw, i)))
                    .collect(),
            }
        }
    }

    fn pass(&self, raw: RawHandle) -> Pass<'_> {
        let mut d = PassDesc::default();
        unsafe {
            let _ = (self.table().pass_desc)(self.0.as_raw(), raw, &mut d);
            let mut count = 0;
            let mut psize15 = false;
            if !d.vs.is_null()
                && D3DXGetShaderInputSemantics(d.vs, null_mut(), &mut count).is_ok()
                && count > 0
            {
                let mut inputs = vec![[0; 2]; count as usize];
                psize15 = D3DXGetShaderInputSemantics(d.vs, inputs.as_mut_ptr(), &mut count)
                    .is_ok()
                    && inputs.contains(&[4, 15]);
            }
            Pass {
                name: text(d.name),
                annotations: self.annotations(raw, d.annotations),
                vs: (!d.vs.is_null()).then(|| D3DXGetShaderVersion(d.vs) as u16),
                ps: (!d.ps.is_null()).then(|| D3DXGetShaderVersion(d.ps) as u16),
                psize15,
            }
        }
    }
}

impl Technique<'_> {
    pub fn select(&self) {
        let h = self.handle;
        unsafe {
            let _ = (h.fx.table().set_technique)(h.fx.0.as_raw(), h.raw);
        }
    }
}

impl Parameter<'_> {
    pub fn annotation(&self, name: &str) -> Option<&Self> {
        self.annotations
            .iter()
            .find(|a| a.name.eq_ignore_ascii_case(name))
    }

    pub fn value(&self) -> Value {
        if self.ty == 4 && self.elements == 0 {
            return self.handle.string().map_or(Value::Unknown, Value::String);
        }
        let count = self
            .rows
            .saturating_mul(self.columns)
            .saturating_mul(self.elements.max(1));
        if self.class > 3 || !(1..=64).contains(&count) {
            return Value::Unknown;
        }
        match self.ty {
            1 | 2 => self
                .handle
                .ints(count, self.ty == 1)
                .map_or(Value::Failed, Value::Int),
            3 => self
                .handle
                .floats(count)
                .map_or(Value::Failed, Value::Float),
            _ => Value::Empty,
        }
    }
}

impl Handle<'_> {
    pub fn string(self) -> Option<String> {
        let mut ptr = null();
        unsafe {
            (self.fx.table().get_string)(self.fx.0.as_raw(), self.raw, &mut ptr)
                .ok()
                .ok()?;
            (!ptr.is_null()).then(|| text(ptr))
        }
    }

    pub fn script(self) -> String {
        let raw = unsafe {
            (self.fx.table().annotation_by_name)(self.fx.0.as_raw(), self.raw, c"Script".as_ptr())
        };
        if raw.is_null() {
            String::new()
        } else {
            Self { raw, ..self }.string().unwrap_or_default()
        }
    }

    pub fn boolean(self) -> Option<bool> {
        let mut value = 0;
        unsafe {
            (self.fx.table().get_bool)(self.fx.0.as_raw(), self.raw, &mut value)
                .is_ok()
                .then_some(value != 0)
        }
    }

    pub fn int(self) -> Option<i32> {
        let mut value = 0;
        unsafe {
            (self.fx.table().get_int)(self.fx.0.as_raw(), self.raw, &mut value)
                .is_ok()
                .then_some(value)
        }
    }

    pub fn set_int(self, value: i32) {
        unsafe {
            let _ = (self.fx.table().set_int)(self.fx.0.as_raw(), self.raw, value);
        }
    }

    pub fn float(self) -> Option<f32> {
        let mut value = 0.;
        unsafe {
            (self.fx.table().get_float)(self.fx.0.as_raw(), self.raw, &mut value)
                .is_ok()
                .then_some(value)
        }
    }

    pub fn vector(self) -> Option<[f32; 4]> {
        let mut value = [0.; 4];
        unsafe {
            (self.fx.table().get_vector)(self.fx.0.as_raw(), self.raw, &mut value)
                .is_ok()
                .then_some(value)
        }
    }

    pub fn dimensions(self) -> Option<[i32; 3]> {
        let mut values = [-1; 3];
        unsafe {
            (self.fx.table().get_ints)(self.fx.0.as_raw(), self.raw, values.as_mut_ptr(), 3)
                .is_ok()
                .then_some(values)
        }
    }

    fn ints(self, count: u32, boolean: bool) -> Option<Vec<i32>> {
        let mut values = vec![0; count as usize];
        let get = if boolean {
            self.fx.table().get_bools
        } else {
            self.fx.table().get_ints
        };
        unsafe {
            get(self.fx.0.as_raw(), self.raw, values.as_mut_ptr(), count)
                .is_ok()
                .then_some(values)
        }
    }

    pub fn floats(self, count: u32) -> Option<Vec<f32>> {
        let mut values = vec![0.; count as usize];
        unsafe {
            (self.fx.table().get_floats)(self.fx.0.as_raw(), self.raw, values.as_mut_ptr(), count)
                .is_ok()
                .then_some(values)
        }
    }

    pub fn set_texture(self, texture: &IDirect3DBaseTexture9) {
        unsafe {
            let _ = (self.fx.table().set_texture)(self.fx.0.as_raw(), self.raw, texture.as_raw());
        }
    }

    pub fn texture(self) -> Result<Option<IDirect3DBaseTexture9>, HRESULT> {
        let mut texture = None;
        let hr =
            unsafe { (self.fx.table().get_texture)(self.fx.0.as_raw(), self.raw, &mut texture) };
        if hr.is_ok() {
            Ok(texture)
        } else {
            Err(hr)
        }
    }
}
