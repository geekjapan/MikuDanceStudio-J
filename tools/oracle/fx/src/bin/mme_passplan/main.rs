mod commands;
mod parameters;
mod resources;
mod run;
mod techniques;

use fx_oracles::{
    ansi_path, byte_string, c_string, in_effect_dir, CompileError, Effect, Host, Mode, Pool,
};
use std::ffi::{OsStr, OsString};
use std::fmt::Write;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::process::ExitCode;
use windows::core::PCSTR;
use windows::Win32::Globalization::{WideCharToMultiByte, CP_ACP};
use windows::Win32::Graphics::Direct3D9::*;
use windows::Win32::Storage::FileSystem::{
    GetFileAttributesA, GetFullPathNameA, INVALID_FILE_ATTRIBUTES,
};

fn space(c: char) -> bool {
    matches!(c, ' ' | '\t'..='\r')
}

struct Runtime<'a> {
    device: &'a IDirect3DDevice9,
    caps: D3DCAPS9,
    caps_available: bool,
    scratch: Option<IDirect3DSurface9>,
    path: &'a str,
}

#[derive(Default)]
struct Log {
    parse: Vec<String>,
    engine: Vec<String>,
    dialogs: Vec<String>,
    failed: bool,
}

impl Log {
    // SasLogFormat は 1024 バイトのバッファに改行ごと書き込む。
    // byte_string の 1 文字は 1 バイト。改行が切れたときは次の出力とつながる。
    fn finish_sas(&mut self) {
        let mut text = String::new();
        for line in self.parse.drain(..) {
            text.extend(line.chars().chain(['\n']).take(1023));
        }
        if !text.is_empty() {
            self.parse.push(text);
        }
    }

    fn error(&mut self, message: String) {
        self.failed = true;
        self.parse.push(format!("Error: {message}"));
    }
}

struct Report {
    root: String,
    text: String,
}

impl Report {
    fn new(root: &str) -> Self {
        let mut root = root.replace('\\', "/").to_ascii_lowercase();
        while root.len() > 1 && root.ends_with('/') {
            root.pop();
        }
        Self {
            root,
            text: String::new(),
        }
    }

    fn normalize(&self, value: &str) -> String {
        let slashed = value.replace('\\', "/");
        let lower = slashed.to_ascii_lowercase();
        let mut start = 0;
        let mut out = String::new();
        for (pos, _) in lower.match_indices(&self.root) {
            let end = pos + self.root.len();
            if !matches!(
                lower.as_bytes().get(end),
                None | Some(b'/' | b'"' | b' ' | b'(' | b':' | b'\'')
            ) {
                continue;
            }
            out.push_str(&slashed[start..pos]);
            out.push_str("<root>");
            start = end;
        }
        if start == 0 {
            return value.into();
        }
        out.push_str(&slashed[start..]);
        out
    }

    fn q(&self, value: &str) -> String {
        let mut out = String::from("\"");
        for ch in self.normalize(value).chars() {
            match ch {
                '"' | '\\' => {
                    out.push('\\');
                    out.push(ch);
                }
                ' '..='~' => out.push(ch),
                _ => write!(&mut out, "\\x{:02x}", ch as u32).unwrap(),
            }
        }
        out.push('"');
        out
    }

    fn line(&mut self, line: impl AsRef<str>) {
        self.text.push_str(line.as_ref());
        self.text.push('\n');
    }

    fn messages(&mut self, tag: &str, messages: &[String]) {
        for message in messages {
            for line in message.split(['\r', '\n']).filter(|s| !s.is_empty()) {
                self.line(format!("{tag} {}", self.q(line)));
            }
        }
    }
}

fn ansi(path: &OsStr) -> String {
    let wide: Vec<_> = path.encode_wide().collect();
    let mut bytes = vec![0; 4 * wide.len()];
    let n = unsafe { WideCharToMultiByte(CP_ACP, 0, &wide, Some(&mut bytes), None, None) };
    byte_string(&bytes[..n as usize])
}

fn local_path(path: &str) -> OsString {
    ansi_path(c_string(path).as_bytes())
}

fn full_path(path: &str, must_exist: bool) -> Option<String> {
    let mut full = [0; 260];
    unsafe {
        let count =
            GetFullPathNameA(PCSTR(c_string(path).as_ptr().cast()), Some(&mut full), None) as usize;
        if count == 0
            || count >= full.len()
            || (must_exist && GetFileAttributesA(PCSTR(full.as_ptr())) == INVALID_FILE_ATTRIBUTES)
        {
            return None;
        }
        Some(byte_string(&full[..count]))
    }
}

fn resolve_resource(path: &str) -> Option<String> {
    full_path(path, true)
}

fn float(value: f32, digits: usize) -> String {
    if !value.is_finite() || value == 0.0 {
        return match (value.is_nan(), value.is_sign_negative()) {
            (true, true) => "-nan(ind)".into(),
            (true, false) => "nan".into(),
            _ => value.to_string(),
        };
    }
    let scientific = format!("{:.*e}", digits - 1, value);
    let (mantissa, exp) = scientific.split_once('e').unwrap();
    let exp: i32 = exp.parse().unwrap();
    let shortest = |s: &str| {
        if s.contains('.') {
            s.trim_end_matches('0').trim_end_matches('.').to_owned()
        } else {
            s.to_owned()
        }
    };
    if exp < -4 || exp >= digits as i32 {
        format!("{}e{exp:+03}", shortest(mantissa))
    } else {
        shortest(&format!("{:.*}", (digits as i32 - 1 - exp) as usize, value))
    }
}

fn argb([r, g, b, a]: [f32; 4]) -> u32 {
    u32::from_be_bytes([a, r, g, b].map(|v| (v.clamp(0.0, 1.0) * 255.) as u8))
}

fn compile_error(error: CompileError) -> String {
    let name = match error.hr {
        0 => "S_OK",
        1 => "S_FALSE",
        0x80070005 => "E_ACCESSDENIED",
        0x8007000e => "E_OUTOFMEMORY",
        0x80070057 => "E_INVALIDARG",
        0x80004001 => "E_NOTIMPL",
        0x80004002 => "E_NOINTERFACE",
        0x80004003 => "E_POINTER",
        0x80004004 => "E_ABORT",
        0x80004005 => "E_FAIL",
        0x80004006 => "E_UNEXPECTED",
        0x8876086a => "D3DERR_INVALIDCALL",
        0x88760868 => "D3DERR_NOTAVAILABLE",
        0x8876086c => "D3DERR_OUTOFVIDEOMEMORY",
        0x8876086b => "D3DERR_WASSTILLDRAWING",
        0x88760829 => "D3DERR_DEVICELOST",
        0x88760824 => "D3DERR_DEVICENOTRESET",
        0x8876082b => "D3DERR_DEVICEHUNG",
        0x88760817 => "D3DERR_DRIVERINTERNALERROR",
        0x88760b59 => "D3DXERR_INVALIDDATA",
        _ => "",
    };
    error
        .message
        .unwrap_or_else(|| format!("DirectX Error: {name} [{:08X}]", error.hr))
}

fn inspect_effect(rt: &Runtime<'_>, fx: &Effect, out: &mut Report, log: &mut Log) {
    let meta = fx.inspect();
    let Some(config) = techniques::settings(fx, &meta, log) else {
        return;
    };
    let (mut resources, controls) = parameters::scan(rt, fx, &meta.parameters, log);
    let Some(techs) = techniques::scan(rt, fx, &meta.techniques, &config, log) else {
        return;
    };
    for res in &mut resources {
        if let Err(err) = res.create(rt, log) {
            log.error(err);
        }
    }
    if log.failed {
        return;
    }
    out.line("load ok");
    let draws = techs.unique.iter().any(|tech| tech.draws_geometry());
    out.line(format!(
        "effect scriptclass={} scriptorder={} posteffect={} drawsgeometry={} errors=0",
        config.class as u8,
        config.order as u8,
        u8::from(config.post_effect()),
        u8::from(draws)
    ));
    parameters::dump(out, &meta.parameters);
    out.line(format!("resources {}", resources.len()));
    for res in &resources {
        res.dump(out);
    }
    out.line(format!("controls {}", controls.len()));
    for control in controls {
        out.line(format!(
            "control {} name={} item={}",
            out.q(&control.param),
            out.q(&control.name),
            out.q(&control.item)
        ));
    }
    techniques::dump(out, &config, &techs);
    run::dump(out, rt, &resources, &techs.unique);
}

fn plan(device: &IDirect3DDevice9, root: &str, path: &str) -> String {
    let file = local_path(path);
    let file = Path::new(&file);
    let mut out = Report::new(root);
    let mut caps = D3DCAPS9::default();
    let caps_available = unsafe { device.GetDeviceCaps(&mut caps) }.is_ok();
    let version = |bits: u32| format!("{}.{}", (bits >> 8) & 255, bits & 255);
    out.line("passplan 1");
    out.line(format!("file {}", out.q(path)));
    out.line(format!(
        "device HAL backbuffer=1000x600 format=A8R8G8B8 depthstencil=D24S8 vs={} ps={} mipfilter=1",
        version(caps.VertexShaderVersion),
        version(caps.PixelShaderVersion)
    ));
    let pool = Pool::create();
    let mut scratch = None;
    if pool.is_some() {
        unsafe {
            let _ = device.CreateRenderTarget(
                16,
                16,
                D3DFMT_X8R8G8B8,
                D3DMULTISAMPLE_NONE,
                0,
                false,
                &mut scratch,
                std::ptr::null_mut(),
            );
        }
    }
    let rt = Runtime {
        device,
        caps,
        caps_available,
        scratch,
        path,
    };
    let mut log = Log::default();
    if std::fs::File::open(file).is_err() {
        out.line("load rejected");
    } else {
        log.engine.push(format!("Loading effect file: {path}"));
        in_effect_dir(file, || {
            match Effect::compile(device, file, rt.scratch.is_some(), 0x1000, pool.as_ref()) {
                Ok(fx) => {
                    inspect_effect(&rt, &fx, &mut out, &mut log);
                    log.finish_sas();
                }
                Err(error) => {
                    log.failed = true;
                    log.parse.push(compile_error(error));
                }
            }
        });
        if log.failed {
            out.line("load rejected");
            out.messages("  error", &log.parse);
        } else {
            log.engine.extend(log.parse);
        }
    }
    out.messages("messagebox", &log.dialogs);
    out.messages("enginelog", &log.engine);
    out.line("end");
    out.text
}

fn arguments() -> Option<(OsString, OsString, OsString)> {
    let mut args = std::env::args_os().skip(1).peekable();
    let (mut root, mut output, mut file) = (None, None, None);
    while let Some(arg) = args.next() {
        if arg == "--root" && args.peek().is_some() {
            root = Some(args.next()?);
        } else if arg == "--out" && args.peek().is_some() {
            output = Some(args.next()?);
        } else if file.replace(arg).is_some() {
            return None;
        }
    }
    Some((root?, output?, file?))
}

fn main() -> ExitCode {
    let Some((root, output, file)) = arguments() else {
        eprintln!("usage: mme_passplan --root <corpus-root> --out <plan> <effect.fx>\r");
        return 2.into();
    };
    let (Some(root), Some(file)) = (
        full_path(&ansi(&root), false),
        resolve_resource(&ansi(&file)),
    ) else {
        eprintln!("cannot resolve the root or the effect path\r");
        return 2.into();
    };
    let host = match Host::create(Mode::PassPlan) {
        Ok(host) => host,
        Err(hr) => {
            if let Some(hr) = hr {
                eprintln!("HAL device unavailable: 0x{:08x}\r", hr.0);
            }
            return 77.into();
        }
    };
    let text = plan(&host.device, &root, &file);
    let output = ansi(&output);
    if std::fs::write(local_path(&output), text).is_err() {
        use std::io::Write;
        let message = c_string(&format!("cannot write {output}\r\n"));
        let _ = std::io::stderr().write_all(message.as_bytes());
        return 2.into();
    }
    ExitCode::SUCCESS
}
