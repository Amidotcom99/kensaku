//! Thin wrapper around the library CLI implementation.
//!
//! Kept console-only: no `windows_subsystem` attribute, no Tauri startup.

fn main() {
    kensaku_lib::util::process::disable_onnx_telemetry();
    std::process::exit(kensaku_lib::cli::run(std::env::args()));
}
