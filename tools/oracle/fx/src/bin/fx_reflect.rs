use fx_oracles::{
    absolute, ansi_path, byte_string, in_effect_dir, utf8_path, Effect, Host, Mode, Parameter,
    Value,
};
use std::ffi::{OsStr, OsString};
use std::fmt::Write;
use std::process::ExitCode;

fn quoted(text: &str) -> String {
    let mut result = String::from("\"");
    for c in text.chars() {
        match c {
            '"' | '\\' => {
                result.push('\\');
                result.push(c);
            }
            ' '..='\u{7f}' => result.push(c),
            _ => write!(result, "\\u{:04x}", c as u32).unwrap(),
        }
    }
    result.push('"');
    result
}

fn list<T>(items: &[T], render: impl Fn(&T) -> String) -> String {
    let values = items.iter().map(render).collect::<Vec<_>>();
    format!("[{}]", values.join(","))
}

fn parameter(p: &Parameter<'_>, annotation: bool) -> String {
    if !p.valid {
        return r#"{"error":"GetParameterDesc"}"#.into();
    }
    let mut out = format!(
        r#"{{"name":{},"semantic":{},"class":{},"type":{},"rows":{},"columns":{},"elements":{},"bytes":{},"flags":"0x{:08x}","#,
        quoted(&p.name),
        quoted(&p.semantic),
        p.class,
        p.ty,
        p.rows,
        p.columns,
        p.elements,
        p.bytes,
        p.flags
    );
    if annotation {
        let value = match p.value() {
            Value::String(s) => quoted(&s),
            Value::Float(v) => list(&v, |n| format!(r#""0x{:08x}""#, n.to_bits())),
            Value::Int(v) => list(&v, i32::to_string),
            Value::Empty => "[]".into(),
            Value::Unknown => "null".into(),
            Value::Failed => "[null]".into(),
        };
        write!(out, r#""value":{value}"#).unwrap();
    } else {
        write!(out, r#""annotations":{}"#, annotations(&p.annotations)).unwrap();
        if p.class == 5 && p.elements == 0 {
            write!(
                out,
                r#","members":{}"#,
                list(&p.members, |m| parameter(m, false))
            )
            .unwrap();
        }
    }
    out.push('}');
    out
}

fn annotations(items: &[Parameter<'_>]) -> String {
    list(items, |p| parameter(p, true))
}

fn reflect(fx: &Effect) -> String {
    let meta = fx.inspect();
    let parameters = list(&meta.parameters, |p| parameter(p, false));
    let techniques = list(&meta.techniques, |t| {
        let passes = list(&t.passes, |p| {
            format!(
                r#"{{"name":{},"annotations":{},"vs":{},"ps":{}}}"#,
                quoted(&p.name),
                annotations(&p.annotations),
                p.vs.is_some(),
                p.ps.is_some()
            )
        });
        format!(
            r#"{{"name":{},"valid":"0x{:08x}","annotations":{},"passes":{passes}}}"#,
            quoted(&t.name),
            t.valid,
            annotations(&t.annotations)
        )
    });
    format!(
        r#""result":"ok","creator":{},"parameters":{parameters},"techniques":{techniques}"#,
        quoted(&meta.creator)
    )
}

fn process(host: &Host, file: &OsStr, flags: u32, mipmap: bool) -> String {
    let Some(path) = absolute(file) else {
        return r#""result":"error","hr":"0x00000000","error":"fx_reflect: path too long or invalid""#.into();
    };
    in_effect_dir(&path, || {
        match Effect::compile(&host.device, &path, mipmap, flags, None) {
            Ok(effect) => reflect(&effect),
            Err(err) => format!(
                r#""result":"error","hr":"0x{:08x}","error":{}"#,
                err.hr,
                quoted(err.message.as_deref().unwrap_or("no D3DX error text"))
            ),
        }
    })
}

fn read_list(path: &OsStr) -> Vec<OsString> {
    // The legacy --list path passes UTF-8 bytes to the ANSI CRT. The file contents use UTF-8.
    let narrow = ansi_path(path.to_string_lossy().as_bytes());
    let bytes = std::fs::read(narrow).unwrap_or_default();
    bytes
        .strip_prefix(b"\xef\xbb\xbf")
        .unwrap_or(&bytes)
        .split(|&b| b == b'\n')
        .filter_map(|line| {
            let end = line.iter().rposition(|&b| !matches!(b, b'\r' | b' '))? + 1;
            // 不正な UTF-8 の置換単位も旧版と同じ Windows API に合わせる。
            let name = line[..end].split(|&b| b == 0).next().unwrap_or_default();
            Some(utf8_path(name))
        })
        .collect()
}

fn main() -> ExitCode {
    let mut mipmap = true;
    let mut flags = 0x1000;
    let mut files = vec![];
    let mut args = std::env::args_os().skip(1).peekable();
    while let Some(arg) = args.next() {
        if arg == "--no-mipmap" {
            mipmap = false;
        } else if arg == "--software-noopt" {
            flags |= 0xc0;
        } else if arg == "--list" && args.peek().is_some() {
            let path = args.next().unwrap();
            let lines = read_list(&path);
            if lines.is_empty() {
                eprintln!("fx_reflect: cannot read list {}\r", path.to_string_lossy());
                return 2.into();
            }
            files.extend(lines);
        } else {
            files.push(arg);
        }
    }
    if files.is_empty() {
        eprintln!(
            "usage: fx_reflect [--no-mipmap] [--software-noopt] <file.fx>... [--list paths.txt]\r"
        );
        return 2.into();
    }
    let host = match Host::create(Mode::Reflect) {
        Ok(host) => host,
        Err(error) => {
            if let Some(hr) = error {
                eprintln!("fx_reflect: CreateDevice failed 0x{:08x}\r", hr.0);
            } else {
                eprintln!("fx_reflect: cannot create window or Direct3D 9\r");
            }
            return 3.into();
        }
    };
    println!(
        r#"{{"fx_reflect":1,"device":"{}","flags":"0x{flags:08x}","mipmap":{mipmap}}}"#,
        host.kind
    );
    for file in files {
        let label = quoted(&byte_string(file.to_string_lossy().as_bytes()));
        println!(
            r#"{{"file":{label},{}}}"#,
            process(&host, &file, flags, mipmap)
        );
    }
    ExitCode::SUCCESS
}
