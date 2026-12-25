//! `mds-app [<pmm>]` opens the window (on the empty startup scene without a PMM);
//! `mds-app --agent-listen [<pmm>]` opens one that lets agents in;
//! `mds-app --frame-dump <pmm> <out-dir> <frame>...` writes the frames as PNG without one.

mod window;

use mds_app::dump;
use mds_render::{Gpu, ShadowMapSize};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.first().is_some_and(|a| a == "--agent") {
        return mds_app::agent::cli::main(&args[1..]);
    }
    if args.first().is_some_and(|a| a == "--vkd3d-worker") {
        let library = args.get(1).map(std::path::Path::new).unwrap_or("".as_ref());
        return match mds_shader::apart::serve(library) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("mds-app: {e}");
                ExitCode::FAILURE
            }
        };
    }
    if args.first().is_some_and(|a| a == "--agent-listen") {
        let opened = mds_app::agent::cli::listening(&args[1..]);
        return match opened.and_then(|(pmm, allowed)| window::run(pmm, false, Some(allowed))) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("mds-app: {e}");
                ExitCode::FAILURE
            }
        };
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("--interop") => mds_interop::run(&args[1..]).map_err(|e| format!("{e:#}")),
        Some("--virtual-kinect") if args.len() <= 2 => window::run(args.get(1).map(Into::into), true, None),
        Some("--mds-msaa-probe") => dump::run_msaa_probe(&args[1..]),
        Some("--mds-edge-probe") => dump::run_probe(&args[1..], dump::Probe::Edge),
        Some("--mds-ground-probe") => dump::run_probe(&args[1..], dump::Probe::Ground),
        Some("--mds-mesh-dump") => dump::run_mesh(&args[1..]),
        Some("--mds-script") => mds_app::script::run(&args[1..]),
        Some("--mds-trace") => dump::run_trace(&args[1..]),
        Some("--frame-dump") => frame_dump(&args[1..], dump::Mode::Continuous),
        Some("--mds-mme-dump") => frame_dump(&args[1..], dump::Mode::Mme),
        Some("--mds-frame-dump") => {
            frame_dump(&args[1..], dump::Mode::Requested(ShadowMapSize::Texels2048))
        }
        Some("--mds-frame-dump-4096") => {
            frame_dump(&args[1..], dump::Mode::Requested(ShadowMapSize::Texels4096))
        }
        Some(flag) if flag.starts_with('-') => {
            Err("usage: mds-app [--virtual-kinect] [<pmm>] | {--frame-dump|--mds-frame-dump|--mds-frame-dump-4096|--mds-mme-dump} <pmm> <out-dir> <frame>... | --mds-trace <pmm> <out> <frames> | --mds-mesh-dump <pmm> <out-dir> <file>... | --mds-msaa-probe <pmm> <out> | {--mds-edge-probe|--mds-ground-probe} <pmm> <out> <frame>... | --mds-script <script> <out-dir> | --agent {read|help|render|export|run|mcp|api|sessions} ... (run edits; --agent --help) | --agent-listen [<pmm>]".into())
        }
        pmm => window::run(pmm.map(Into::into), false, None),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            let tool = if args.first().is_some_and(|a| a == "--mds-script") {
                "mds-script"
            } else {
                "mds-app"
            };
            eprintln!("{tool}: {e}");
            ExitCode::FAILURE
        }
    }
}

fn frame_dump(args: &[String], mode: dump::Mode) -> Result<(), String> {
    let mut request = dump::parse_mode(args, mode)?;
    if let Some(v) = std::env::var_os("MDS_FRAME_DUMP_PICTURE_VIEWPORT") {
        request.picture_viewport = Some(dump::parse_viewport(&v.to_string_lossy())?);
    }
    let gpu = Gpu::new()?.ok_or("no wgpu adapter")?;
    dump::run_mode(&gpu, &request, mode)
}
