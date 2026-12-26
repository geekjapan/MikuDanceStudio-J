//! The shaders of a window that lets agents in compile in a process of their own.

use super::vkd3d_lib;
use mds_shader::vkd3d::{Target, Vkd3d};
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

fn program(library: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mds-app"));
    command.arg("--vkd3d-worker").arg(library);
    command
}

static STARTED: AtomicUsize = AtomicUsize::new(0);

fn counted(library: &Path) -> Command {
    STARTED.fetch_add(1, Ordering::Relaxed);
    program(library)
}

fn vertex(body: &str) -> String {
    format!("float4x4 WVP; float4 VS(float4 p : POSITION) : POSITION {{ return {body}; }}")
}

#[test]
fn a_shader_that_crashes_the_library_is_an_error_and_the_next_one_compiles() {
    let lib = vkd3d_lib();
    let here = match Vkd3d::open(&lib) {
        Ok(vk) => vk,
        Err(e) => {
            eprintln!("SKIP: vkd3d-shader not loaded: {e} (not a pass)");
            return;
        }
    };
    let there = Vkd3d::open(&lib).unwrap().apart(program);
    let good = vertex("mul(p, WVP)");
    let same = || {
        for target in [Target::SpirvBinary, Target::D3dAsm, Target::D3dBytecode] {
            let compile = |vk: &Vkd3d| vk.compile_hlsl(&good, "good", "vs_3_0", "VS", target);
            let compiled = compile(&there);
            assert!(compiled.is_ok(), "{compiled:?}");
            assert_eq!(compiled, compile(&here));
        }
        let scan = |vk: &Vkd3d| vk.scan_hlsl(&good, "good", "vs_3_0", "VS").unwrap();
        assert_eq!(scan(&there), scan(&here));
        assert!(!scan(&there).outputs.is_empty());
    };
    same();
    // A slip that takes the library, and the process that it is in, down.
    let bad = vertex("mul(p == WVP)");
    let compiled = there.compile_hlsl(&bad, "bad", "vs_3_0", "VS", Target::SpirvBinary);
    assert_eq!(compiled.unwrap_err().summary(), "vkd3d-shader crashed");
    assert!(there.scan_hlsl(&bad, "bad", "vs_3_0", "VS").is_err());
    same();
    // What the library itself refuses comes with its reason.
    let wrong = |vk: &Vkd3d| vk.compile_hlsl("no", "wrong", "vs_3_0", "VS", Target::SpirvBinary);
    assert!(wrong(&here).is_err());
    assert_eq!(wrong(&there), wrong(&here));
}

/// The same shader comes again with every object that has the effect and with every device.
#[test]
fn a_shader_that_broke_the_library_is_not_tried_again() {
    if !super::access::ready() {
        return;
    }
    let bad = vertex("mul(p == WVP) * 2");
    let compile = || {
        let vk = Vkd3d::open(&vkd3d_lib()).unwrap().apart(counted);
        let compiled = vk.compile_hlsl(&bad, "bad", "vs_3_0", "VS", Target::SpirvBinary);
        compiled.unwrap_err().summary()
    };
    assert_eq!(compile(), "vkd3d-shader crashed");
    assert_eq!(STARTED.load(Ordering::Relaxed), 1);
    assert_eq!(compile(), "vkd3d-shader crashed");
    assert_eq!(STARTED.load(Ordering::Relaxed), 1);
}

/// This one takes all the memory there is, faster than any patience ends it.
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
#[test]
fn a_shader_without_end_does_not_take_the_memory() {
    if !super::access::ready() {
        return;
    }
    let endless = format!("float a[-1]; {}", vertex("mul(p, WVP) + a[0]"));
    let vk = Vkd3d::open(&vkd3d_lib()).unwrap().apart(program);
    let compiled = vk.compile_hlsl(&endless, "endless", "vs_3_0", "VS", Target::SpirvBinary);
    assert_eq!(
        compiled.unwrap_err().summary(),
        "vkd3d-shader took more than 4 GB"
    );
}

/// The window may be killed while it waits for a shader.
#[test]
fn the_process_ends_with_the_one_that_asked() {
    if !super::access::ready() {
        return;
    }
    // Long, and with little memory.
    let slow = "float4 t; float4 PS() : COLOR { float4 c = t; \
        [unroll] for (int i = 0; i < 300; i++) { \
        [unroll] for (int j = 0; j < 60; j++) { c = c * t + i; } } return c; }";
    let mut request = vec![Target::SpirvBinary as u8];
    for text in [slow, "slow", "ps_3_0", "PS"] {
        request.extend((text.len() as u32).to_le_bytes());
        request.extend(text.as_bytes());
    }
    let mut command = program(&vkd3d_lib());
    command.stdin(Stdio::piped()).stdout(Stdio::piped());
    let mut child = command.spawn().unwrap();
    let mut to = child.stdin.take().unwrap();
    to.write_all(&(request.len() as u32).to_le_bytes()).unwrap();
    to.write_all(&request).unwrap();
    std::thread::sleep(Duration::from_secs(1));
    assert!(child.try_wait().unwrap().is_none(), "it still compiles");
    drop(to);
    let end = Instant::now() + Duration::from_secs(3);
    while child.try_wait().unwrap().is_none() {
        if Instant::now() > end {
            child.kill().unwrap();
            panic!("it goes on alone");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let mut answer = Vec::new();
    child.stdout.unwrap().read_to_end(&mut answer).unwrap();
    assert!(answer.is_empty(), "it was done before");
}
