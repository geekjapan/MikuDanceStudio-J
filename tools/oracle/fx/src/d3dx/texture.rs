use super::{buffer_bytes, buffer_text, c_string, CompileError, Object};
use std::ffi::c_char;
use std::ptr::null_mut;
use windows::core::{IUnknown, Interface, HRESULT};
use windows::Win32::Foundation::E_FAIL;
use windows::Win32::Graphics::Direct3D9::*;

type Output = *mut Option<IDirect3DBaseTexture9>;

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
    fn D3DXCreateTexture(
        device: Object,
        w: u32,
        h: u32,
        levels: u32,
        usage: u32,
        format: D3DFORMAT,
        pool: D3DPOOL,
        out: Output,
    ) -> HRESULT;
    fn D3DXCreateCubeTexture(
        device: Object,
        w: u32,
        levels: u32,
        usage: u32,
        format: D3DFORMAT,
        pool: D3DPOOL,
        out: Output,
    ) -> HRESULT;
    fn D3DXCreateVolumeTexture(
        device: Object,
        w: u32,
        h: u32,
        d: u32,
        levels: u32,
        usage: u32,
        format: D3DFORMAT,
        pool: D3DPOOL,
        out: Output,
    ) -> HRESULT;
    fn D3DXCreateTextureFromFileExA(
        device: Object,
        path: *const c_char,
        w: u32,
        h: u32,
        levels: u32,
        usage: u32,
        format: D3DFORMAT,
        pool: D3DPOOL,
        filter: u32,
        mip_filter: u32,
        key: u32,
        info: Object,
        palette: Object,
        out: Output,
    ) -> HRESULT;
    fn D3DXCreateCubeTextureFromFileExA(
        device: Object,
        path: *const c_char,
        w: u32,
        levels: u32,
        usage: u32,
        format: D3DFORMAT,
        pool: D3DPOOL,
        filter: u32,
        mip_filter: u32,
        key: u32,
        info: Object,
        palette: Object,
        out: Output,
    ) -> HRESULT;
    fn D3DXCreateVolumeTextureFromFileExA(
        device: Object,
        path: *const c_char,
        w: u32,
        h: u32,
        d: u32,
        levels: u32,
        usage: u32,
        format: D3DFORMAT,
        pool: D3DPOOL,
        filter: u32,
        mip_filter: u32,
        key: u32,
        info: Object,
        palette: Object,
        out: Output,
    ) -> HRESULT;
    fn D3DXCompileShaderFromFileA(
        path: *const c_char,
        defines: Object,
        include: Object,
        name: *const c_char,
        profile: *const c_char,
        flags: u32,
        shader: *mut Option<IUnknown>,
        errors: *mut Option<IUnknown>,
        table: Object,
    ) -> HRESULT;
    fn D3DXCreateTextureShader(code: *const u32, shader: *mut Option<IUnknown>) -> HRESULT;
    fn D3DXFillTextureTX(texture: Object, shader: Object) -> HRESULT;
    fn D3DXFillCubeTextureTX(texture: Object, shader: Object) -> HRESULT;
    fn D3DXFillVolumeTextureTX(texture: Object, shader: Object) -> HRESULT;
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Image,
    Cube,
    Volume,
}

pub fn create(
    device: &IDirect3DDevice9,
    kind: Kind,
    [w, h, d]: [u32; 3],
    levels: u32,
    usage: u32,
    format: D3DFORMAT,
    pool: D3DPOOL,
) -> Result<IDirect3DBaseTexture9, HRESULT> {
    let mut texture = None;
    let device = device.as_raw();
    let hr = unsafe {
        match kind {
            Kind::Image => {
                D3DXCreateTexture(device, w, h, levels, usage, format, pool, &mut texture)
            }
            Kind::Cube => {
                D3DXCreateCubeTexture(device, w, levels, usage, format, pool, &mut texture)
            }
            Kind::Volume => {
                D3DXCreateVolumeTexture(device, w, h, d, levels, usage, format, pool, &mut texture)
            }
        }
    };
    if hr.is_err() {
        return Err(hr);
    }
    texture.ok_or(E_FAIL)
}

pub fn from_file(
    device: &IDirect3DDevice9,
    kind: Kind,
    path: &str,
    [w, h, d]: [u32; 3],
    levels: u32,
) -> Result<IDirect3DBaseTexture9, HRESULT> {
    let path = c_string(path);
    let mut texture = None;
    let device = device.as_raw();
    let hr = unsafe {
        match kind {
            Kind::Image => D3DXCreateTextureFromFileExA(
                device,
                path.as_ptr(),
                w,
                h,
                levels,
                0,
                D3DFMT_UNKNOWN,
                D3DPOOL_MANAGED,
                u32::MAX,
                u32::MAX,
                0,
                null_mut(),
                null_mut(),
                &mut texture,
            ),
            Kind::Cube => D3DXCreateCubeTextureFromFileExA(
                device,
                path.as_ptr(),
                w,
                levels,
                0,
                D3DFMT_UNKNOWN,
                D3DPOOL_MANAGED,
                u32::MAX,
                u32::MAX,
                0,
                null_mut(),
                null_mut(),
                &mut texture,
            ),
            Kind::Volume => D3DXCreateVolumeTextureFromFileExA(
                device,
                path.as_ptr(),
                w,
                h,
                d,
                levels,
                0,
                D3DFMT_UNKNOWN,
                D3DPOOL_MANAGED,
                u32::MAX,
                u32::MAX,
                0,
                null_mut(),
                null_mut(),
                &mut texture,
            ),
        }
    };
    if hr.is_err() {
        return Err(hr);
    }
    texture.ok_or(E_FAIL)
}

pub struct Shader(IUnknown);

impl Shader {
    pub fn compile(path: &str, function: &str, target: &str) -> Result<Self, CompileError> {
        let mut code = None;
        let mut errors = None;
        let hr = unsafe {
            D3DXCompileShaderFromFileA(
                c_string(path).as_ptr(),
                null_mut(),
                null_mut(),
                c_string(function).as_ptr(),
                c_string(target).as_ptr(),
                0,
                &mut code,
                &mut errors,
                null_mut(),
            )
        };
        let Some(code) = code.filter(|_| hr.is_ok()) else {
            return Err(CompileError {
                hr: hr.0 as u32,
                message: errors.and_then(|b| buffer_text(&b)),
            });
        };
        let mut shader = None;
        let hr =
            unsafe { D3DXCreateTextureShader(buffer_bytes(&code).as_ptr().cast(), &mut shader) };
        shader.filter(|_| hr.is_ok()).map(Self).ok_or(CompileError {
            hr: hr.0 as u32,
            message: None,
        })
    }

    pub fn fill(&self, texture: &IDirect3DBaseTexture9) -> Result<(), HRESULT> {
        let hr = unsafe {
            let fill = match texture.GetType() {
                D3DRTYPE_CUBETEXTURE => D3DXFillCubeTextureTX,
                D3DRTYPE_VOLUMETEXTURE => D3DXFillVolumeTextureTX,
                _ => D3DXFillTextureTX,
            };
            fill(texture.as_raw(), self.0.as_raw())
        };
        if hr.is_ok() {
            Ok(())
        } else {
            Err(hr)
        }
    }
}
