//! DxOpenNI に渡すウィンドウ専用の D3D9 デバイス。
//! egui の保管領域には識別子のみを渡し、COM と DLL の操作を UI スレッドに限定する。
use crate::{dll::OpenNi, sensor::DepthImage, Sensor, Version};
use std::cell::RefCell;
use std::ffi::{c_void, CStr};
use std::path::Path;
use std::thread::{self, ThreadId};
use windows::core::Interface;
use windows::Win32::{Foundation::HWND, Graphics::Direct3D9::*};

struct Active {
    sensor: Option<OpenNi>,
    device: IDirect3DDevice9,
}

impl Drop for Active {
    fn drop(&mut self) {
        // OpenNIClean はデバイスを解放する前に呼ぶ。
        if let Some(sensor) = self.sensor.take() {
            sensor.stop();
        }
    }
}

thread_local! {
    static ACTIVE: RefCell<Option<Active>> = const {RefCell::new(None)};
}

pub struct WindowSensor {
    owner: ThreadId,
    version: Version,
}

impl WindowSensor {
    /// # Safety
    /// hwnd はこのスレッドの実ウィンドウで、停止まで有効であること。
    pub unsafe fn start(
        dir: &Path,
        hwnd: *mut c_void,
        english: bool,
        path: Option<&CStr>,
    ) -> Result<Self, String> {
        if hwnd.is_null() || ACTIVE.with_borrow(Option::is_some) {
            return Err("Kinect window unavailable".into());
        }
        let d3d = unsafe { Direct3DCreate9(D3D_SDK_VERSION) }.ok_or("Direct3DCreate9 failed")?;
        let mut params = D3DPRESENT_PARAMETERS {
            Windowed: true.into(),
            hDeviceWindow: HWND(hwnd),
            BackBufferCount: 1,
            SwapEffect: D3DSWAPEFFECT_DISCARD,
            ..Default::default()
        };
        let mut device = None;
        unsafe {
            d3d.CreateDevice(
                0,
                D3DDEVTYPE_HAL,
                HWND(hwnd),
                (D3DCREATE_SOFTWARE_VERTEXPROCESSING
                    | D3DCREATE_MULTITHREADED
                    | D3DCREATE_FPU_PRESERVE) as u32,
                &mut params,
                &mut device,
            )
        }
        .map_err(|e| e.to_string())?;
        let device = device.ok_or("Direct3D9 device unavailable")?;
        let sensor =
            unsafe { OpenNi::start(dir, hwnd, english, device.as_raw(), path) }.map_err(|e| {
                e.message().map_or_else(
                    || e.to_string(),
                    |m| if english { m.en } else { m.jp }.to_owned(),
                )
            })?;
        let version = sensor.version;
        ACTIVE.with_borrow_mut(|slot| {
            *slot = Some(Active {
                sensor: Some(sensor),
                device,
            })
        });
        Ok(Self {
            owner: thread::current().id(),
            version,
        })
    }

    fn with<R>(&self, f: impl FnOnce(&OpenNi, &IDirect3DDevice9) -> R) -> R {
        assert_eq!(self.owner, thread::current().id());
        ACTIVE.with_borrow(|slot| {
            let active = slot.as_ref().expect("active sensor");
            f(
                active.sensor.as_ref().expect("active sensor"),
                &active.device,
            )
        })
    }
}

impl Drop for WindowSensor {
    fn drop(&mut self) {
        if thread::current().id() == self.owner {
            let _ = ACTIVE.try_with(|slot| slot.take());
        }
    }
}

impl Sensor for WindowSensor {
    fn version(&self) -> Version {
        self.version
    }
    fn is_tracking(&mut self) -> bool {
        self.with(|sensor, _| sensor.is_tracking())
    }
    fn joint(&mut self, id: i32, slot: &mut [f32; 3]) {
        self.with(|sensor, _| sensor.joint(id, slot))
    }
    fn draw_depth_map(&mut self, draw: bool) {
        self.with(|sensor, _| sensor.draw_depth_map(draw))
    }
    fn depth_image(&mut self) -> Option<DepthImage> {
        self.with(|sensor, device| {
            let raw = sensor.depth_texture();
            // 旧 ComposeCallbackTexture と同じく DLL 所有のテクスチャを借りる。
            let texture = unsafe { IDirect3DTexture9::from_raw_borrowed(&raw) }?;
            let surface = unsafe { texture.GetSurfaceLevel(0) }.ok()?;
            let mut desc = D3DSURFACE_DESC::default();
            unsafe { surface.GetDesc(&mut desc) }.ok()?;
            let bgra = match desc.Format {
                D3DFMT_X8R8G8B8 | D3DFMT_A8R8G8B8 => true,
                D3DFMT_X8B8G8R8 | D3DFMT_A8B8G8R8 => false,
                _ => return None,
            };
            let surface = if desc.Usage & D3DUSAGE_RENDERTARGET as u32 != 0 {
                let mut copy = None;
                unsafe {
                    device.CreateOffscreenPlainSurface(
                        desc.Width,
                        desc.Height,
                        desc.Format,
                        D3DPOOL_SYSTEMMEM,
                        &mut copy,
                        std::ptr::null_mut(),
                    )
                }
                .ok()?;
                let copy = copy?;
                unsafe { device.GetRenderTargetData(&surface, &copy) }.ok()?;
                copy
            } else {
                surface
            };
            let mut lock = D3DLOCKED_RECT::default();
            unsafe { surface.LockRect(&mut lock, std::ptr::null(), D3DLOCK_READONLY as u32) }
                .ok()?;
            // 正のピッチだけを扱い、最終行の後のパディングには触れない。
            let image = unsafe {
                crate::sensor::copy_surface(
                    lock.pBits.cast(),
                    lock.Pitch,
                    desc.Width as usize,
                    desc.Height as usize,
                    bgra,
                )
            };
            unsafe { surface.UnlockRect() }.ok()?;
            image
        })
    }
    fn stop(self: Box<Self>) {
        drop(self);
    }
}
