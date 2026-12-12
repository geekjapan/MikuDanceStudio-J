mod d3dx;
pub use d3dx::*;

use std::ffi::{OsStr, OsString};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use windows::core::{w, HRESULT, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::Globalization::{MultiByteToWideChar, CP_ACP, CP_UTF8};
use windows::Win32::Graphics::Direct3D9::*;
use windows::Win32::Storage::FileSystem::GetFullPathNameW;
use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, WS_OVERLAPPED};

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Reflect,
    PassPlan,
}

struct Window(HWND);

impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.0);
        }
    }
}

pub struct Host {
    pub device: IDirect3DDevice9,
    pub kind: &'static str,
    _window: Window,
}

impl Host {
    pub fn create(mode: Mode) -> Result<Self, Option<HRESULT>> {
        let (title, width, height) = match mode {
            Mode::Reflect => (w!("fx_reflect"), 64, 64),
            Mode::PassPlan => (w!("mme_passplan"), 1000, 600),
        };
        let window = Window(unsafe {
            CreateWindowExW(
                Default::default(),
                w!("STATIC"),
                title,
                WS_OVERLAPPED,
                0,
                0,
                width,
                height,
                None,
                None,
                None,
                None,
            )
            .map_err(|_| None)?
        });
        let d3d = unsafe { Direct3DCreate9(D3D_SDK_VERSION) }.ok_or(None)?;
        let mut pp = D3DPRESENT_PARAMETERS {
            Windowed: true.into(),
            SwapEffect: D3DSWAPEFFECT_DISCARD,
            hDeviceWindow: window.0,
            ..Default::default()
        };
        let flags = match mode {
            Mode::Reflect => D3DCREATE_SOFTWARE_VERTEXPROCESSING,
            Mode::PassPlan => {
                pp.BackBufferWidth = width as u32;
                pp.BackBufferHeight = height as u32;
                pp.BackBufferFormat = D3DFMT_A8R8G8B8;
                pp.BackBufferCount = 1;
                pp.EnableAutoDepthStencil = true.into();
                pp.AutoDepthStencilFormat = D3DFMT_D24S8;
                pp.PresentationInterval = D3DPRESENT_INTERVAL_IMMEDIATE as u32;
                D3DCREATE_HARDWARE_VERTEXPROCESSING
            }
        };
        let mut create = |kind| {
            let mut device = None;
            unsafe {
                d3d.CreateDevice(
                    D3DADAPTER_DEFAULT,
                    kind,
                    window.0,
                    flags as u32,
                    &mut pp,
                    &mut device,
                )
                .map_err(|err| Some(err.code()))?;
            }
            device.ok_or(None)
        };
        let (device, kind) = match create(D3DDEVTYPE_HAL) {
            Ok(d) => (d, "hal"),
            Err(_) if mode == Mode::Reflect => (create(D3DDEVTYPE_NULLREF)?, "nullref"),
            Err(hr) => return Err(hr),
        };
        Ok(Self {
            device,
            kind,
            _window: window,
        })
    }
}

fn wide(path: &OsStr) -> Vec<u16> {
    path.encode_wide().chain([0]).collect()
}

fn decode_path(codepage: u32, bytes: &[u8]) -> OsString {
    let mut wide = vec![0; bytes.len()];
    let n = unsafe { MultiByteToWideChar(codepage, Default::default(), bytes, Some(&mut wide)) };
    OsString::from_wide(&wide[..n as usize])
}

pub fn ansi_path(bytes: &[u8]) -> OsString {
    decode_path(CP_ACP, bytes)
}

pub fn utf8_path(bytes: &[u8]) -> OsString {
    decode_path(CP_UTF8, bytes)
}

pub fn absolute(path: &OsStr) -> Option<PathBuf> {
    let mut result = [0; 1040];
    let size =
        unsafe { GetFullPathNameW(PCWSTR(wide(path).as_ptr()), Some(&mut result), None) } as usize;
    (size > 0 && size < result.len()).then(|| PathBuf::from(OsString::from_wide(&result[..size])))
}

// D3DX resolves relative #include lines and texture files in the process directory.
pub fn in_effect_dir<T>(file: &Path, load: impl FnOnce() -> T) -> T {
    let saved = std::env::current_dir().ok();
    if let (Some(parent), Some(_)) = (file.parent(), &saved) {
        let _ = std::env::set_current_dir(parent);
    }
    let result = load();
    if let Some(saved) = saved {
        let _ = std::env::set_current_dir(saved);
    }
    result
}
