use super::commands::{Action, Binding, Command, Slot};
use super::resources::{describe, surface, Resource, Semantic};
use super::techniques::Compiled;
use super::{argb, Report, Runtime};
use windows::core::{Interface, HRESULT};
use windows::Win32::Foundation::E_FAIL;
use windows::Win32::Graphics::Direct3D9::*;

struct Bindings {
    color: [Option<IDirect3DSurface9>; 4],
    depth: Option<IDirect3DSurface9>,
    viewport: D3DVIEWPORT9,
}

impl Bindings {
    fn read(device: &IDirect3DDevice9) -> Self {
        let mut viewport = D3DVIEWPORT9::default();
        unsafe {
            let _ = device.GetViewport(&mut viewport);
            Self {
                color: std::array::from_fn(|i| device.GetRenderTarget(i as u32).ok()),
                depth: device.GetDepthStencilSurface().ok(),
                viewport,
            }
        }
    }
}

struct Scene<'a> {
    rt: &'a Runtime<'a>,
    resources: &'a [Resource<'a>],
    known: Vec<(IDirect3DSurface9, String)>,
}

impl<'a> Scene<'a> {
    fn new(rt: &'a Runtime<'a>, resources: &'a [Resource<'a>]) -> Self {
        let mut known = vec![];
        let mut add = |s: Option<IDirect3DSurface9>, name: String| {
            if let Some(s) = s {
                known.push((s, name));
            }
        };
        let main = Bindings::read(rt.device);
        add(main.color[0].clone(), "main".into());
        add(main.depth, "main.depth".into());
        add(rt.scratch.clone(), "scratch".into());
        for res in resources {
            if let Some(depth) = &res.depth {
                add(
                    Some(depth.clone()),
                    if res.semantic == Semantic::Depth {
                        res.name.clone()
                    } else {
                        format!("{}.depth", res.name)
                    },
                );
            }
            if let Some(texture) = &res.texture {
                match unsafe { texture.GetType() } {
                    D3DRTYPE_TEXTURE => add(surface(texture, -1).ok(), res.name.clone()),
                    D3DRTYPE_CUBETEXTURE => {
                        for face in 0..6 {
                            add(surface(texture, face).ok(), format!("{}[{face}]", res.name));
                        }
                    }
                    _ => (),
                }
            }
        }
        Self {
            rt,
            resources,
            known,
        }
    }

    fn bindings(&self) -> String {
        let current = Bindings::read(self.rt.device);
        let name = |surface: &Option<IDirect3DSurface9>| {
            let Some(s) = surface else {
                return "none";
            };
            self.known
                .iter()
                .find(|(k, _)| k.as_raw() == s.as_raw())
                .map_or("other", |(_, name)| name.as_str())
        };
        let colors = current.color.each_ref().map(name);
        let v = current.viewport;
        format!(
            "rt0={} rt1={} rt2={} rt3={} ds={} viewport={}x{}+{}+{}",
            colors[0],
            colors[1],
            colors[2],
            colors[3],
            name(&current.depth),
            v.Width,
            v.Height,
            v.X,
            v.Y
        )
    }

    fn resolve(
        &self,
        slot: Slot,
        binding: &Binding<'_>,
        face: i32,
    ) -> Result<Option<IDirect3DSurface9>, HRESULT> {
        let Some(texture) = binding.handle.texture()? else {
            return if slot == Slot::Color(0) {
                self.rt.scratch.clone().map(Some).ok_or(HRESULT(1))
            } else {
                Ok(None)
            };
        };
        if slot == Slot::Depth {
            self.resources
                .iter()
                .find(|r| {
                    r.semantic == Semantic::Depth
                        && r.texture
                            .as_ref()
                            .is_some_and(|t| t.as_raw() == texture.as_raw())
                })
                .map(|r| r.depth.clone())
                .ok_or(HRESULT(1))
        } else {
            surface(&texture, face).map(Some)
        }
    }
}

struct Run<'a> {
    scene: &'a Scene<'a>,
    technique: &'a Compiled<'a>,
    saved: Bindings,
    viewport: D3DVIEWPORT9,
    redirected: u8,
    clear_color: u32,
    clear_depth: f32,
    suspended: bool,
    draws: u32,
    messages: Vec<String>,
}

impl Run<'_> {
    fn redirect(
        &mut self,
        slot: Slot,
        binding: Option<&Binding<'_>>,
        face: i32,
    ) -> Result<(), HRESULT> {
        let device = self.scene.rt.device;
        let target = if let Some(p) = binding {
            self.scene.resolve(slot, p, face)?
        } else {
            match slot {
                Slot::Color(i) => self.saved.color[i].clone(),
                Slot::Depth => self.saved.depth.clone(),
            }
        };
        let bit = match slot {
            Slot::Color(i) => {
                if i == 0 && target.is_none() {
                    return Err(HRESULT(1));
                }
                unsafe {
                    device
                        .SetRenderTarget(i as u32, target.as_ref())
                        .map_err(|e| e.code())?;
                }
                if i == 0 {
                    if binding.is_none() {
                        self.viewport = self.saved.viewport;
                    } else if let Some(desc) = target.as_ref().and_then(describe) {
                        self.viewport.X = 0;
                        self.viewport.Y = 0;
                        self.viewport.Width = desc.Width;
                        self.viewport.Height = desc.Height;
                    }
                }
                1 << (i + 1)
            }
            Slot::Depth => {
                unsafe {
                    device
                        .SetDepthStencilSurface(target.as_ref())
                        .map_err(|e| e.code())?;
                }
                1
            }
        };
        if binding.is_some() {
            self.redirected |= bit;
        } else {
            self.redirected &= !bit;
        }
        unsafe {
            let _ = device.SetViewport(&self.viewport);
        }
        Ok(())
    }

    fn restore(&self) {
        if self.redirected == 0 {
            return;
        }
        let device = self.scene.rt.device;
        unsafe {
            for (i, s) in self.saved.color.iter().enumerate() {
                if self.redirected & (1 << (i + 1)) != 0 && (i != 0 || s.is_some()) {
                    let _ = device.SetRenderTarget(i as u32, s.as_ref());
                }
            }
            if self.redirected & 1 != 0 {
                let _ = device.SetDepthStencilSurface(self.saved.depth.as_ref());
            }
            let _ = device.SetViewport(&self.saved.viewport);
        }
    }

    fn apply(&mut self, action: &Action<'_>) -> Result<(), HRESULT> {
        match action {
            Action::Target(slot, p, face) => {
                if let Err(hr) = self.redirect(*slot, p.as_ref(), *face) {
                    let name = p.as_ref().map_or("", |p| p.name.as_str());
                    let suffix = if hr.0 == 1 {
                        String::new()
                    } else {
                        format!(" [{:08X}]", hr.0)
                    };
                    self.messages.push(format!("{}:", self.scene.rt.path));
                    self.messages.push(format!(
                        "Error: invalid render target: {}={name}{suffix}  (technique: {})",
                        action.name(),
                        self.technique.native.name
                    ));
                    return Err(hr);
                }
            }
            Action::ClearColor(p) => {
                if let Some(v) = p.handle.floats(4) {
                    self.clear_color = argb([v[0], v[1], v[2], v[3]]);
                }
            }
            Action::ClearDepth(p) => self.clear_depth = p.handle.floats(1).map_or(1., |v| v[0]),
            Action::Clear(flags) => unsafe {
                let color = if flags & 1 != 0 { self.clear_color } else { 0 };
                let depth = if flags & 2 != 0 { self.clear_depth } else { 1. };
                let _ = self
                    .scene
                    .rt
                    .device
                    .Clear(0, std::ptr::null(), *flags, color, depth, 0);
            },
            _ => (),
        }
        Ok(())
    }

    fn draw(&mut self, out: &mut Report, index: usize, kind: &str) {
        self.technique.native.select();
        self.draws += 1;
        out.line(format!(
            "    draw {kind} pass={index} {} {}",
            out.q(self.technique.passes[index].name),
            self.scene.bindings()
        ));
    }

    fn pass(&mut self, out: &mut Report, index: usize) -> Result<(), HRESULT> {
        let p = &self.technique.passes[index];
        if p.script.is_none() {
            self.draw(out, index, "geometry");
        } else {
            for cmd in &p.commands {
                match &cmd.action {
                    Action::DrawGeometry => self.draw(out, index, "geometry"),
                    Action::DrawBuffer => self.draw(out, index, "buffer"),
                    action => self.apply(action)?,
                }
            }
        }
        Ok(())
    }

    fn walk(&mut self, out: &mut Report) -> Result<(), HRESULT> {
        let tech = self.technique;
        if !tech.scripted {
            for i in 0..tech.passes.len() {
                if let Err(hr) = self.pass(out, i) {
                    self.failure("technique pass loop", -1, "PassCommands", hr);
                    return Err(hr);
                }
            }
            return Ok(());
        }
        let mut loops = Vec::<Loop>::new();
        let mut i = 0;
        while i < tech.commands.len() {
            let action = &tech.commands[i].action;
            let result = match action {
                Action::Pass(index) => self.pass(out, *index),
                Action::External => {
                    if !self.suspended {
                        self.suspended = true;
                        out.line(format!("    suspend {}", self.scene.bindings()));
                    }
                    Ok(())
                }
                Action::Loop(p) => {
                    let count = p.handle.int().unwrap_or_default();
                    if count <= 0 {
                        i = skip(&tech.commands, i);
                        continue;
                    }
                    loops.push(Loop {
                        first: i + 1,
                        iteration: 0,
                        count,
                    });
                    Ok(())
                }
                Action::Index(p) => {
                    p.handle
                        .set_int(loops.last().map_or(0, |frame| frame.iteration));
                    Ok(())
                }
                Action::End => {
                    if let Some(frame) = loops.last_mut() {
                        frame.iteration += 1;
                        if frame.iteration < frame.count {
                            i = frame.first;
                            continue;
                        }
                        loops.pop();
                    }
                    Ok(())
                }
                _ => self.apply(action),
            };
            if let Err(hr) = result {
                let phase = if matches!(action, Action::Pass(_)) {
                    "Pass command loop"
                } else {
                    "script command"
                };
                self.failure(phase, i as i32, action.name(), hr);
                return Err(if self.suspended { hr } else { E_FAIL });
            }
            i += 1;
        }
        Ok(())
    }

    fn failure(&mut self, phase: &str, index: i32, command: &str, hr: HRESULT) {
        self.messages.push(format!("Error: script run failed, effect disabled (runFailed latch): {phase}, command {index} ({command}), hr=0x{:08X}  {}", hr.0,self.scene.rt.path));
    }
}

struct Loop {
    first: usize,
    iteration: i32,
    count: i32,
}

fn skip(commands: &[Command<'_>], index: usize) -> usize {
    let mut depth = 1;
    for (i, cmd) in commands.iter().enumerate().skip(index + 1) {
        match cmd.action {
            Action::Loop(_) => depth += 1,
            Action::End => depth -= 1,
            _ => (),
        }
        if depth == 0 {
            return i + 1;
        }
    }
    commands.len()
}

pub fn dump(
    out: &mut Report,
    rt: &Runtime<'_>,
    resources: &[Resource<'_>],
    techs: &[Compiled<'_>],
) {
    let scene = Scene::new(rt, resources);
    out.line("runs");
    for technique in techs.iter().filter(|t| !t.passes.is_empty()) {
        out.line(format!("  run {}", out.q(&technique.native.name)));
        unsafe {
            let _ = rt.device.BeginScene();
        }
        let saved = Bindings::read(rt.device);
        let mut run = Run {
            scene: &scene,
            technique,
            viewport: saved.viewport,
            saved,
            redirected: 0,
            clear_color: 0,
            clear_depth: 1.,
            suspended: false,
            draws: 0,
            messages: vec![],
        };
        out.line(format!("    start {}", scene.bindings()));
        let result = run.walk(out);
        run.restore();
        out.line(format!("    end {}", scene.bindings()));
        unsafe {
            let _ = rt.device.EndScene();
        }
        out.line(format!(
            "    result suspended={} draws={} hr=0x{:08x} runfailed={}",
            u8::from(run.suspended),
            run.draws,
            result.err().map_or(0, |e| e.0),
            u8::from(result.is_err())
        ));
        out.messages("    log", &run.messages);
    }
}
