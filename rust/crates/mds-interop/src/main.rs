fn main() -> std::process::ExitCode {
    match mds_interop::run(&std::env::args().skip(1).collect::<Vec<_>>()) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("mds-interop: {e:#}");
            std::process::ExitCode::FAILURE
        }
    }
}
