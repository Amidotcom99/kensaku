use std::process::Command;

/// Prevents a console window from flashing on screen when spawning a
/// console application (tesseract, pdftoppm, external extractors) on
/// Windows. On other platforms this is a no-op.
pub fn hide_console(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    {
        let _ = cmd;
    }
}

/// Turns off the usage telemetry in Microsoft's official ONNX Runtime builds.
///
/// The runtime can create a persistent device ID and send an initialization
/// event before its telemetry API is callable, so the opt-out has to be in the
/// environment before the library loads. Call this first in `main`, while the
/// process is still single-threaded.
pub fn disable_onnx_telemetry() {
    // SAFETY: callers run this before any other thread exists.
    unsafe { std::env::set_var("ORT_DISABLE_TELEMETRY", "1") };
}
