use super::{Log, Report};
use fx_oracles::{Effect, Handle, Parameter, Technique};

pub struct Binding<'a> {
    pub name: String,
    pub handle: Handle<'a>,
}

impl<'a> From<Parameter<'a>> for Binding<'a> {
    fn from(param: Parameter<'a>) -> Self {
        Self {
            name: param.name,
            handle: param.handle,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Slot {
    Color(usize),
    Depth,
}

pub enum Action<'a> {
    Pass(usize),
    Target(Slot, Option<Binding<'a>>, i32),
    ClearColor(Binding<'a>),
    ClearDepth(Binding<'a>),
    Clear(u32),
    DrawGeometry,
    DrawBuffer,
    External,
    Loop(Binding<'a>),
    Index(Binding<'a>),
    End,
}

impl Action<'_> {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Pass(_) => "Pass",
            Self::Target(Slot::Color(slot), _, _) => [
                "RenderColorTarget0",
                "RenderColorTarget1",
                "RenderColorTarget2",
                "RenderColorTarget3",
            ][*slot],
            Self::Target(Slot::Depth, _, _) => "RenderDepthStencilTarget",
            Self::ClearColor(_) => "ClearSetColor",
            Self::ClearDepth(_) => "ClearSetDepth",
            Self::Clear(_) => "Clear",
            Self::DrawGeometry => "DrawGeometry",
            Self::DrawBuffer => "DrawBuffer",
            Self::External => "ScriptExternal",
            Self::Loop(_) => "LoopByCount",
            Self::Index(_) => "LoopGetIndex",
            Self::End => "LoopEnd",
        }
    }
}

pub struct Command<'a> {
    pub action: Action<'a>,
    text: String,
}

pub fn dump(out: &mut Report, list: &[Command<'_>], indent: &str) {
    for (index, cmd) in list.iter().enumerate() {
        let param = |name: &str, value: i32| format!("param={} value={value}", out.q(name));
        let operand = match &cmd.action {
            Action::Pass(i) => format!("pass={} index={i}", out.q(&cmd.text)),
            Action::Target(_, binding, element) => {
                param(binding.as_ref().map_or("-", |b| b.name.as_str()), *element)
            }
            Action::ClearColor(p) | Action::ClearDepth(p) | Action::Loop(p) | Action::Index(p) => {
                param(&p.name, 0)
            }
            Action::Clear(flags) => param("-", *flags as i32),
            _ => param("-", 0),
        };
        out.line(format!(
            "{indent}cmd {index} {} {operand} text={}",
            cmd.action.name(),
            out.q(&cmd.text)
        ));
    }
}

fn target<'a>(fx: &'a Effect, slot: Slot, value: &str) -> Result<Action<'a>, String> {
    if value.is_empty() {
        return Ok(Action::Target(slot, None, 0));
    }
    let (name, face) = value
        .split_once('[')
        .filter(|(_, index)| {
            index.ends_with(']') && matches!(index.as_bytes().first(), Some(b'0'..=b'5'))
        })
        .map_or((value, -1), |(name, index)| {
            (name, i32::from(index.as_bytes()[0] - b'0'))
        });
    let p = fx
        .named(name)
        .ok_or_else(|| format!("unknown texture name: {value}"))?;
    let (semantic, description) = match slot {
        Slot::Color(_) => ("RENDERCOLORTARGET", "color"),
        Slot::Depth => ("RENDERDEPTHSTENCILTARGET", "depth stencil"),
    };
    if !p.semantic.eq_ignore_ascii_case(semantic)
        || p.ty != 5 && p.ty != if face >= 0 { 9 } else { 7 }
    {
        return Err(format!("invalid render {description} target: {value}"));
    }
    Ok(Action::Target(slot, Some(p.into()), face))
}

pub fn identifier(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn token<'a>(
    fx: &'a Effect,
    tech: &Technique<'_>,
    pass: bool,
    key: &str,
    value: &str,
    whole: &str,
    warn: impl FnOnce(String),
) -> Result<Option<Action<'a>>, String> {
    let slot = match key {
        "rendercolortarget" | "rendercolortarget0" => Some(Slot::Color(0)),
        "rendercolortarget1" => Some(Slot::Color(1)),
        "rendercolortarget2" => Some(Slot::Color(2)),
        "rendercolortarget3" => Some(Slot::Color(3)),
        "renderdepthstenciltarget" => Some(Slot::Depth),
        _ => None,
    };
    if let Some(slot) = slot {
        return target(fx, slot, value).map(Some);
    }
    let number = || fx.named(value).filter(|p| (1..=3).contains(&p.ty));
    let warn = |message| {
        warn(message);
        Ok(None)
    };
    match key {
        "clearsetcolor" => number()
            .filter(|p| p.class == 1 && p.columns == 4)
            .map(|p| Some(Action::ClearColor(p.into())))
            .ok_or_else(|| format!("type of clear color must be 'float4': {value}")),
        "clearsetdepth" => number()
            .map(|p| Some(Action::ClearDepth(p.into())))
            .ok_or_else(|| format!("type of clear depth must be 'float': {value}")),
        "clear" => match value.to_ascii_lowercase().as_str() {
            "color" => Ok(Some(Action::Clear(1))),
            "depth" => Ok(Some(Action::Clear(6))),
            _ => warn(format!("unknown clear type: {whole}")),
        },
        "scriptexternal" if !pass => {
            if value.eq_ignore_ascii_case("color") {
                Ok(Some(Action::External))
            } else {
                warn(format!("unknown script external type: {value}"))
            }
        }
        "loopbycount" | "loopgetindex" if !pass => {
            let count = key == "loopbycount";
            let kind = if count { "count" } else { "index" };
            let p = number()
                .filter(|p| p.class <= 1 && p.columns == 1)
                .ok_or_else(|| format!("type of loop {kind} must be 'int' or 'bool': {value}"))?;
            Ok(Some(if count {
                Action::Loop(p.into())
            } else {
                Action::Index(p.into())
            }))
        }
        "loopend" if !pass => Ok(Some(Action::End)),
        "draw" if pass => match value.to_ascii_lowercase().as_str() {
            "geometry" => Ok(Some(Action::DrawGeometry)),
            "buffer" => Ok(Some(Action::DrawBuffer)),
            _ => warn(format!("unknown draw type: {whole}")),
        },
        "pass" if !pass => tech
            .passes
            .iter()
            .position(|p| p.name == value)
            .map(|i| Some(Action::Pass(i)))
            .ok_or_else(|| format!("unknown pass name: {value}")),
        "renderport" => Ok(None),
        _ => warn(format!("unsupported script command: {whole}")),
    }
}

pub fn compile<'a>(
    fx: &'a Effect,
    tech: &Technique<'_>,
    pass: Option<&str>,
    script: &str,
    log: &mut Log,
) -> Result<Vec<Command<'a>>, ()> {
    let suffix = match pass {
        Some(pass) => format!("(pass: {pass}, technique: {})", tech.name),
        None => format!("(technique: {})", tech.name),
    };
    let mut list = Vec::new();
    let mut failed = false;
    for (index, part) in script.split(';').enumerate() {
        // SasNormalizeScriptExec はセミコロンの前後だけを詰める。
        // 先頭の不正なコマンドを報告する場合、先頭の空白は残る。
        let rest = if index == 0 {
            part.trim_end_matches(super::space)
        } else {
            part.trim_matches(super::space)
        };
        let whole = rest.trim_start_matches(super::space);
        if whole.is_empty() {
            continue;
        }
        let parts = whole
            .split_once('=')
            .map(|(key, value)| {
                (
                    key.trim_end_matches(super::space),
                    value.trim_start_matches(super::space),
                )
            })
            .filter(|(key, value)| {
                identifier(key) && !value.chars().any(|c| c == '=' || super::space(c))
            });
        let Some((key, value)) = parts else {
            log.error(format!("script syntax error: {rest}  {suffix}"));
            return Err(());
        };
        match token(
            fx,
            tech,
            pass.is_some(),
            &key.to_ascii_lowercase(),
            value,
            whole,
            |warning| log.parse.push(format!("Warning: {warning}  {suffix}")),
        ) {
            Ok(Some(action)) => list.push(Command {
                action,
                text: value.into(),
            }),
            Ok(None) => (),
            Err(msg) => {
                log.error(format!("{msg}  {suffix}"));
                failed = true;
            }
        }
    }
    if failed {
        Err(())
    } else {
        Ok(list)
    }
}
