use super::commands::{self, Action, Command};
use super::parameters::annotation;
use super::{float, Log, Report, Runtime};
use fx_oracles::{Effect, Metadata, Technique};
use std::collections::BTreeMap;

const MODES: [&str; 5] = ["object", "object_ss", "shadow", "edge", "zplot"];

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Class {
    #[default]
    Object,
    Scene,
    Either,
}

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Order {
    #[default]
    Standard,
    Pre,
    Post,
}

#[derive(Default)]
pub struct Settings {
    pub class: Class,
    pub order: Order,
    candidates: Vec<usize>,
}

impl Settings {
    pub fn post_effect(&self) -> bool {
        self.class != Class::Object && self.order == Order::Post
    }
}

pub fn settings(fx: &Effect, meta: &Metadata<'_>, log: &mut Log) -> Option<Settings> {
    let mut config = Settings {
        candidates: (0..meta.techniques.len()).collect(),
        ..Default::default()
    };
    let Some(p) = meta
        .parameters
        .iter()
        .find(|p| p.semantic.eq_ignore_ascii_case("STANDARDSGLOBAL"))
    else {
        return Some(config);
    };
    let name = &p.name;
    let version = p.handle.float().unwrap_or(0.);
    if version <= 0.0 {
        log.error(format!("SAS version is invalid. (parameter: '{name}')"));
        return None;
    }
    if version != 0.8 {
        log.error(format!(
            "SAS version '{}' is not supported. (parameter: '{name}')",
            float(version, 6)
        ));
        return None;
    }
    if let Some(v) = annotation(p, "ScriptOutput", false, log) {
        if !v.eq_ignore_ascii_case("color") {
            log.error(format!(
                "output type '{v}' is not supported. (parameter: {name})"
            ));
            return None;
        }
    }
    if let Some(v) = annotation(p, "ScriptClass", false, log) {
        config.class = match v.to_ascii_lowercase().as_str() {
            "object" => Class::Object,
            "scene" => Class::Scene,
            "sceneorobject" => Class::Either,
            _ => {
                log.error(format!(
                    "effect class '{v}' is not supported. (parameter: {name})"
                ));
                return None;
            }
        };
    }
    if let Some(v) = annotation(p, "ScriptOrder", false, log) {
        config.order = match v.to_ascii_lowercase().as_str() {
            "standard" => Order::Standard,
            "preprocess" => Order::Pre,
            "postprocess" => Order::Post,
            _ => {
                log.error(format!(
                    "effect order '{v}' is not supported. (parameter: {name})"
                ));
                return None;
            }
        };
    }
    if let Some(mut script) = annotation(p, "Script", false, log) {
        config.candidates.clear();
        script.retain(|c| !super::space(c));
        for token in script.split(';').filter(|s| !s.is_empty()) {
            let Some((key, value)) = token
                .split_once('=')
                .filter(|(k, _)| commands::identifier(k))
            else {
                log.error(format!("script syntax error: {token}  (parameter: {name})"));
                return None;
            };
            if !key.eq_ignore_ascii_case("technique") {
                log.parse.push(format!(
                    "Warning: unsupported script command: {token}  (parameter: {name})"
                ));
                continue;
            }
            let unknown = |candidate: &str| {
                format!("unknown technique name: {candidate}  (parameter: {name})")
            };
            if let Some((_, list)) = value.split_once('?') {
                for candidate in list.split(':').filter(|s| !s.is_empty()) {
                    if let Some(index) = fx.find_technique(meta, candidate) {
                        config.candidates.push(index);
                    } else {
                        log.parse.push(format!("Warning: {}", unknown(candidate)));
                    }
                }
            } else if !value.is_empty() {
                let Some(index) = fx.find_technique(meta, value) else {
                    log.error(unknown(value));
                    return None;
                };
                config.candidates.push(index);
            }
        }
    }
    Some(config)
}

pub struct Pass<'a> {
    pub name: &'a str,
    pub script: Option<String>,
    pub commands: Vec<Command<'a>>,
    custom: bool,
    psize15: bool,
    mix: bool,
}

pub struct Compiled<'a> {
    pub native: &'a Technique<'a>,
    pub passes: Vec<Pass<'a>>,
    pub scripted: bool,
    pub commands: Vec<Command<'a>>,
    mode: usize,
    usage: [Option<bool>; 3],
    subsets: Option<BTreeMap<i32, i32>>,
    caps: bool,
}

impl Compiled<'_> {
    pub fn draws_geometry(&self) -> bool {
        self.passes
            .iter()
            .flat_map(|p| &p.commands)
            .any(|c| matches!(c.action, Action::DrawGeometry))
    }
}

fn subset_number(s: &str) -> Option<i32> {
    let s = s.trim_matches(super::space);
    let s = s.strip_prefix('+').unwrap_or(s);
    let (digits, base) = if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        (hex, 16)
    } else if s.starts_with('0') {
        (s, 8)
    } else {
        (s, 10)
    };
    if digits.is_empty() || !digits.chars().all(|c| c.is_digit(base)) {
        return None;
    }
    Some(i32::from_str_radix(digits, base).unwrap_or(i32::MAX))
}

fn ranges(value: &str) -> Option<BTreeMap<i32, i32>> {
    let mut result = BTreeMap::new();
    for token in value.trim_matches(super::space).split_terminator(',') {
        let (first, last) = if let Some((first, last)) = token.split_once('-') {
            (
                subset_number(first)?,
                if last.trim_matches(super::space).is_empty() {
                    i32::MAX
                } else {
                    subset_number(last)?
                },
            )
        } else {
            let num = subset_number(token)?;
            (num, num)
        };
        result.insert(first, last);
    }
    if result.is_empty() {
        result.insert(i32::MAX, i32::MAX);
    }
    Some(result)
}

pub struct Techniques<'a> {
    pub unique: Vec<Compiled<'a>>,
    order: Vec<usize>,
}

pub fn scan<'a>(
    rt: &Runtime<'_>,
    fx: &'a Effect,
    techniques: &'a [Technique<'a>],
    config: &Settings,
    log: &mut Log,
) -> Option<Techniques<'a>> {
    let mut unique = vec![];
    let mut order = vec![];
    let mut positions = vec![None; techniques.len()];
    for &index in &config.candidates {
        if let Some(pos) = positions[index] {
            order.push(pos);
            continue;
        }
        positions[index] = Some(unique.len());
        order.push(unique.len());
        let native = &techniques[index];
        let name = &native.name;
        let mut tech = Compiled {
            native,
            passes: vec![],
            scripted: false,
            commands: vec![],
            mode: 0,
            usage: [None; 3],
            subsets: None,
            caps: rt.caps_available,
        };
        let mut script = None;
        let mut invalid = false;
        for a in &native.annotations {
            let key = a.name.to_ascii_lowercase();
            let field = match key.as_str() {
                "mmdpass" => "MmdPass",
                "subset" => "Subset",
                "script" => "Script",
                "usetexture" | "usespheremap" | "usetoon" => {
                    let slot = match key.as_str() {
                        "usetexture" => 0,
                        "usespheremap" => 1,
                        _ => 2,
                    };
                    if let Some(v) = a.handle.boolean() {
                        tech.usage[slot] = Some(v);
                    } else {
                        log.error(format!(
                            "type of annotation '{}' is invalid. (technique: {name})",
                            a.name
                        ));
                        invalid = true;
                    }
                    continue;
                }
                _ => continue,
            };
            let Some(value) = a.handle.string() else {
                log.error(format!(
                    "type of annotation '{field}' is invalid. (technique: {name})"
                ));
                invalid = true;
                continue;
            };
            match field {
                "MmdPass" => {
                    if let Some(mode) = MODES.iter().position(|s| s.eq_ignore_ascii_case(&value)) {
                        tech.mode = mode;
                    } else {
                        log.error(format!("unknown pass mode: {value}  (technique: {name})"));
                        invalid = true;
                    }
                }
                "Subset" => {
                    tech.subsets = ranges(&value);
                    if tech.subsets.is_none() {
                        log.error(format!(
                            "invalid subset range: '{value}' (technique: {name})"
                        ));
                        invalid = true;
                    }
                }
                _ => script = Some(value),
            }
        }
        for pass in &native.passes {
            let vs = pass.vs.unwrap_or(0);
            let ps = pass.ps.unwrap_or(0);
            tech.caps &=
                vs <= rt.caps.VertexShaderVersion as u16 && ps <= rt.caps.PixelShaderVersion as u16;
            let mix = vs.max(ps) < 0x300 || vs == ps;
            if !mix {
                let msg = format!(
                    "Error: vs_3_0 or ps_3_0 may not be used with any other shader versions. (pass: {}, technique: {name})",
                    pass.name
                );
                log.dialogs.push(format!("{}\n\n{msg}", rt.path));
                log.engine.push(msg);
            }
            let mut body = None;
            for a in pass
                .annotations
                .iter()
                .filter(|a| a.name.eq_ignore_ascii_case("Script"))
            {
                body = a.handle.string();
                if body.is_none() {
                    log.error(format!(
                        "type of annotation 'Script' is invalid. (pass: {}, technique: {name})",
                        pass.name
                    ));
                    invalid = true;
                }
            }
            tech.passes.push(Pass {
                name: &pass.name,
                script: body,
                commands: vec![],
                custom: pass.vs.is_some() || pass.ps.is_some(),
                psize15: pass.psize15,
                mix,
            });
        }
        if let Some(script) = script {
            tech.scripted = true;
            match commands::compile(fx, native, None, &script, log) {
                Ok(cmds) => tech.commands = cmds,
                Err(()) => invalid = true,
            }
        }
        for pass in &mut tech.passes {
            if let Some(script) = &pass.script {
                match commands::compile(fx, native, Some(pass.name), script, log) {
                    Ok(cmds) => pass.commands = cmds,
                    Err(()) => invalid = true,
                }
            }
        }
        if invalid {
            return None;
        }
        unique.push(tech);
    }
    Some(Techniques { unique, order })
}

fn subset_text(subsets: &Option<BTreeMap<i32, i32>>) -> String {
    match subsets {
        None => "all".into(),
        Some(map) => map
            .iter()
            .map(|(first, last)| format!("{first}-{last}"))
            .collect::<Vec<_>>()
            .join(","),
    }
}

fn select(
    out: &Report,
    candidates: &[&Compiled<'_>],
    mode: usize,
    subset: i32,
    usage: u8,
) -> String {
    let mut fallback = None;
    for t in candidates {
        if t.mode != mode
            || t.subsets
                .as_ref()
                .is_some_and(|m| !m.iter().any(|(&a, &b)| a <= subset && subset <= b))
        {
            continue;
        }
        if t.usage
            .iter()
            .enumerate()
            .any(|(bit, state)| state.is_some_and(|v| v != (usage & (1 << bit) != 0)))
        {
            continue;
        }
        if t.native.valid == 0 {
            return out.q(&t.native.name);
        }
        fallback = Some(&t.native.name);
    }
    fallback.map_or_else(|| "-".into(), |name| format!("{}!", out.q(name)))
}

pub fn dump(out: &mut Report, config: &Settings, plan: &Techniques<'_>) {
    let techs = &plan.unique;
    let candidates: Vec<_> = plan.order.iter().map(|&index| &techs[index]).collect();
    let mut order = String::from("technique_order");
    for t in &candidates {
        order.push(' ');
        order.push_str(&out.q(&t.native.name));
    }
    out.line(order);
    out.line(format!("techniques {}", techs.len()));
    for t in techs {
        let [tex, sphere, toon] = t.usage.map(|v| match v {
            None => "any",
            Some(true) => "1",
            Some(false) => "0",
        });
        out.line(format!(
            "technique {} mmdpass={} usetexture={tex} usespheremap={sphere} usetoon={toon} subset={} hardware={} shadercaps={} shadermix={} script={} empty={} passes={}",
            out.q(&t.native.name),
            MODES[t.mode],
            subset_text(&t.subsets),
            u8::from(t.native.valid == 0),
            u8::from(t.caps),
            u8::from(t.passes.iter().all(|p| p.mix)),
            u8::from(t.scripted),
            u8::from(t.passes.is_empty()),
            t.passes.len()
        ));
        if t.scripted {
            out.line(format!("  script {}", out.q(&t.native.handle.script())));
        }
        commands::dump(out, &t.commands, "  ");
        for (index, p) in t.passes.iter().enumerate() {
            out.line(format!(
                "  pass {index} {} script={} custom={} psize15={} shadermix={}",
                out.q(p.name),
                u8::from(p.script.is_some()),
                u8::from(p.custom),
                u8::from(p.psize15),
                u8::from(p.mix)
            ));
            if let Some(script) = &p.script {
                out.line(format!("    script {}", out.q(script)));
            }
            commands::dump(out, &p.commands, "    ");
        }
    }
    let clamped = config.class == Class::Scene || config.order != Order::Standard;
    let materials = if clamped {
        1
    } else {
        let max = techs
            .iter()
            .filter_map(|t| t.subsets.as_ref())
            .flat_map(|m| m.values().copied())
            .max()
            .unwrap_or(0);
        max.wrapping_add(2).min(256)
    };
    out.line(format!(
        "selection subsets={materials} clamped={}",
        u8::from(clamped)
    ));
    out.line("  # name! = the technique matched but is invalid (fallback); - = no technique");
    out.line("  # modes 0 and 1 list the eight Use* states: index = usetexture | usespheremap<<1 | usetoon<<2");
    for (mode, name) in MODES.iter().enumerate() {
        if mode != 0 && config.order != Order::Standard {
            break;
        }
        let mut previous = String::new();
        let mut start = 0;
        for subset in 0..=materials {
            let row = if subset == materials {
                String::new()
            } else {
                (0..if mode < 2 { 8 } else { 1 })
                    .map(|usage| select(out, &candidates, mode, subset, usage))
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            if subset > 0 && row != previous {
                out.line(format!("  select {name} {start}-{} {previous}", subset - 1));
                start = subset;
            }
            previous = row;
        }
    }
}
