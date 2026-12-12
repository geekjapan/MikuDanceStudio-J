use std::{
    io::Write,
    mem::size_of,
    ptr::{null, null_mut},
};
use windows::{
    core::{w, Result, BOOL},
    Wdk::System::SystemServices::RtlGetVersion,
    Win32::{
        Foundation::HWND,
        Graphics::Direct3D9::*,
        System::{
            LibraryLoader::GetModuleHandleW, RemoteDesktop::ProcessIdToSessionId,
            SystemInformation::OSVERSIONINFOW,
        },
        UI::WindowsAndMessaging::*,
    },
};

struct Window(HWND);
impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.0);
        }
    }
}

fn log<T>(name: &str, result: Result<T>) -> Result<T> {
    let code = result.as_ref().err().map_or(0, |e| e.code().0);
    let status = if result.is_ok() {
        "supported"
    } else {
        "unsupported"
    };
    println!("{name} HRESULT=0x{code:08X} status={status}");
    let _ = std::io::stdout().flush();
    result
}

fn text(bytes: &[i8]) -> String {
    let data: Vec<_> = bytes
        .iter()
        .take_while(|&&b| b != 0)
        .map(|&b| b as u8)
        .collect();
    String::from_utf8_lossy(&data).into_owned()
}

pub fn run() -> Result<bool> {
    println!("diagnostic=HAL_SWVP_only; no REF/WARP/9On12 requested; not RTX3090 equivalence");
    unsafe {
        let mut session = 0;
        let found = ProcessIdToSessionId(std::process::id(), &mut session).is_ok();
        println!(
            "session_query={} session={session} remote={} screen={}x{}",
            u8::from(found),
            GetSystemMetrics(SM_REMOTESESSION),
            GetSystemMetrics(SM_CXSCREEN),
            GetSystemMetrics(SM_CYSCREEN)
        );
        let mut os = OSVERSIONINFOW {
            dwOSVersionInfoSize: size_of::<OSVERSIONINFOW>() as u32,
            ..Default::default()
        };
        RtlGetVersion(&mut os).ok()?;
        println!(
            "os={}.{}.{} platform={}",
            os.dwMajorVersion, os.dwMinorVersion, os.dwBuildNumber, os.dwPlatformId
        );
        let window = Window(CreateWindowExW(
            Default::default(),
            w!("STATIC"),
            w!("D3D9 capability diagnostic"),
            WS_OVERLAPPED,
            0,
            0,
            640,
            360,
            None,
            None,
            Some(GetModuleHandleW(None)?.into()),
            None,
        )?);
        let Some(d3d) = Direct3DCreate9(D3D_SDK_VERSION) else {
            println!("FAIL/unsupported: Direct3DCreate9");
            return Ok(false);
        };
        let mut a = D3DADAPTER_IDENTIFIER9::default();
        log(
            "GetAdapterIdentifier",
            d3d.GetAdapterIdentifier(0, 0, &mut a),
        )?;
        let guid = a.DeviceIdentifier;
        print!("adapter={} driver={} device={} driver_version={:016X} vendor={} device_id={} subsystem={} revision={} whql={} guid=",text(&a.Description),text(&a.Driver),text(&a.DeviceName),{a.DriverVersion},{a.VendorId},{a.DeviceId},{a.SubSysId},{a.Revision},{a.WHQLLevel});
        print!(
            "{:08x}{:04x}{:04x}",
            guid.data1.swap_bytes(),
            guid.data2.swap_bytes(),
            guid.data3.swap_bytes()
        );
        for b in guid.data4 {
            print!("{b:02x}");
        }
        println!();
        let mut mode = D3DDISPLAYMODE::default();
        log(
            "GetAdapterDisplayMode",
            d3d.GetAdapterDisplayMode(0, &mut mode),
        )?;
        println!(
            "display={}x{} refresh={} format={}",
            mode.Width, mode.Height, mode.RefreshRate, mode.Format.0
        );
        let mut p = D3DPRESENT_PARAMETERS {
            BackBufferWidth: 128,
            BackBufferHeight: 128,
            BackBufferFormat: D3DFMT_A8R8G8B8,
            BackBufferCount: 1,
            SwapEffect: D3DSWAPEFFECT_DISCARD,
            hDeviceWindow: window.0,
            Windowed: BOOL(1),
            EnableAutoDepthStencil: BOOL(1),
            AutoDepthStencilFormat: D3DFMT_D24S8,
            PresentationInterval: D3DPRESENT_INTERVAL_IMMEDIATE as u32,
            ..Default::default()
        };
        let mut dev = None;
        log(
            "CreateDevice_HAL_SWVP_snapshot_fixture_noMSAA",
            d3d.CreateDevice(
                0,
                D3DDEVTYPE_HAL,
                window.0,
                D3DCREATE_SOFTWARE_VERTEXPROCESSING as u32,
                &mut p,
                &mut dev,
            ),
        )?;
        let Some(dev) = dev else { return Ok(false) };
        println!("presentation backbuffer={}x{} format={} count={} swap={} windowed={} depth={} msaa={} quality={} flags=0x{:08X} interval=0x{:08}",p.BackBufferWidth,p.BackBufferHeight,p.BackBufferFormat.0,p.BackBufferCount,p.SwapEffect.0,p.Windowed.0,p.AutoDepthStencilFormat.0,p.MultiSampleType.0,p.MultiSampleQuality,p.Flags,p.PresentationInterval);
        let mut c = D3DDEVICE_CREATION_PARAMETERS::default();
        let mut ok = log("GetCreationParameters", dev.GetCreationParameters(&mut c)).is_ok();
        println!(
            "creation adapter={} device_type={} behavior=0x{:08X} window={:016X}",
            c.AdapterOrdinal, c.DeviceType.0, c.BehaviorFlags, c.hFocusWindow.0 as usize
        );
        let mut caps = D3DCAPS9::default();
        log("GetDeviceCaps", dev.GetDeviceCaps(&mut caps))?;
        println!(
            "caps vs=0x{:08X} ps=0x{:08X} max_texture={}x{} texture_filter=0x{:08X}",
            caps.VertexShaderVersion,
            caps.PixelShaderVersion,
            caps.MaxTextureWidth,
            caps.MaxTextureHeight,
            caps.TextureFilterCaps
        );
        print!("caps_bytes=");
        // D3DCAPS9 は 4 バイトの整数・浮動小数点数のみで構成される。
        const _: () = assert!(size_of::<D3DCAPS9>() == 304);
        for b in std::slice::from_raw_parts(
            std::ptr::from_ref(&caps).cast::<u8>(),
            size_of::<D3DCAPS9>(),
        ) {
            print!("{b:02x}");
        }
        println!();
        ok &= caps.VertexShaderVersion >= 0xfffe0300 && caps.PixelShaderVersion >= 0xffff0300;
        for format in [D3DFMT_X8R8G8B8, D3DFMT_A8R8G8B8, D3DFMT_D24S8, D3DFMT_D24X8] {
            for sample in [
                D3DMULTISAMPLE_8_SAMPLES,
                D3DMULTISAMPLE_4_SAMPLES,
                D3DMULTISAMPLE_2_SAMPLES,
                D3DMULTISAMPLE_NONMASKABLE,
                D3DMULTISAMPLE_NONE,
            ] {
                let mut quality = 0;
                let result = d3d.CheckDeviceMultiSampleType(
                    0,
                    D3DDEVTYPE_HAL,
                    format,
                    true,
                    sample,
                    &mut quality,
                );
                print!(
                    "MSAA format={} sample={} quality_levels={quality} ",
                    format.0, sample.0
                );
                let _ = log("CheckDeviceMultiSampleType", result);
            }
        }
        for (name, usage) in [
            ("R32F_render_target", D3DUSAGE_RENDERTARGET),
            ("R32F_filter_query", D3DUSAGE_QUERY_FILTER),
        ] {
            ok &= log(
                name,
                d3d.CheckDeviceFormat(
                    0,
                    D3DDEVTYPE_HAL,
                    mode.Format,
                    usage as u32,
                    D3DRTYPE_TEXTURE,
                    D3DFMT_R32F,
                ),
            )
            .is_ok();
        }
        ok &= log(
            "R32F_D24X8_match",
            d3d.CheckDepthStencilMatch(0, D3DDEVTYPE_HAL, mode.Format, D3DFMT_R32F, D3DFMT_D24X8),
        )
        .is_ok();
        ok &= readback(
            &dev,
            caps.MaxTextureWidth.min(2048),
            caps.MaxTextureHeight.min(2048),
        )
        .unwrap_or(false);
        println!("diagnostic_result={}; MSAA queries are per-mode evidence, filtering query is not sampled shader proof",if ok {"supported"} else {"FAIL/unsupported"});
        Ok(ok)
    }
}

fn readback(dev: &IDirect3DDevice9, w: u32, h: u32) -> Result<bool> {
    unsafe {
        let mut texture = None;
        log(
            "CreateTexture_R32F",
            dev.CreateTexture(
                w,
                h,
                1,
                D3DUSAGE_RENDERTARGET as u32,
                D3DFMT_R32F,
                D3DPOOL_DEFAULT,
                &mut texture,
                null_mut(),
            ),
        )?;
        let Some(texture) = texture else {
            return Ok(false);
        };
        let mut d = D3DSURFACE_DESC::default();
        let mut ok = log("GetLevelDesc", texture.GetLevelDesc(0, &mut d)).is_ok();
        println!(
            "R32F_level0 format={} width={} height={} type={} usage={} pool={} msaa={} quality={}",
            d.Format.0,
            d.Width,
            d.Height,
            d.Type.0,
            d.Usage,
            d.Pool.0,
            d.MultiSampleType.0,
            d.MultiSampleQuality
        );
        let surface = log("GetSurfaceLevel", texture.GetSurfaceLevel(0));
        let mut depth = None;
        let mut dest = None;
        ok &= log(
            "CreateDepthStencilSurface_D24X8",
            dev.CreateDepthStencilSurface(
                w,
                h,
                D3DFMT_D24X8,
                D3DMULTISAMPLE_NONE,
                0,
                false,
                &mut depth,
                null_mut(),
            ),
        )
        .is_ok();
        ok &= log(
            "CreateSystemMem_R32F",
            dev.CreateOffscreenPlainSurface(
                w,
                h,
                D3DFMT_R32F,
                D3DPOOL_SYSTEMMEM,
                &mut dest,
                null_mut(),
            ),
        )
        .is_ok();
        let (Some(depth), Some(dest)) = (depth, dest) else {
            return Ok(false);
        };
        let surface = surface?;
        ok &= log("UnbindDepth", dev.SetDepthStencilSurface(None)).is_ok();
        ok &= log("BindR32F", dev.SetRenderTarget(0, &surface)).is_ok();
        ok &= log("BindD24X8", dev.SetDepthStencilSurface(&depth)).is_ok();
        ok &= log(
            "ClearR32F",
            dev.Clear(
                0,
                null(),
                (D3DCLEAR_TARGET | D3DCLEAR_ZBUFFER) as u32,
                u32::MAX,
                1.0,
                0,
            ),
        )
        .is_ok();
        log(
            "GetRenderTargetData_R32F",
            dev.GetRenderTargetData(&surface, &dest),
        )?;
        let mut rect = D3DLOCKED_RECT::default();
        log(
            "LockRect_R32F",
            dest.LockRect(&mut rect, null(), D3DLOCK_READONLY as u32),
        )?;
        if rect.pBits.is_null() || rect.Pitch < 4 {
            ok = false;
        } else {
            let value = rect.pBits.cast::<f32>().read_unaligned();
            println!(
                "R32F_readback pitch={} first_float={value} expected=1",
                rect.Pitch
            );
            ok &= value == 1.0;
        }
        log("UnlockRect_R32F", dest.UnlockRect())?;
        Ok(ok)
    }
}
