use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// Without it every console tool started from the desktop app flashes a window.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub(super) fn isolate(command: &mut Command) {
    command.creation_flags(CREATE_NO_WINDOW);
}

/// The system's own `taskkill`, addressed absolutely, because ending a process tree
/// otherwise needs raw Windows calls.
pub(super) fn kill_tree(pid: u32) {
    let Some(system_root) = std::env::var_os("SystemRoot") else {
        return;
    };
    let taskkill = PathBuf::from(system_root)
        .join("System32")
        .join("taskkill.exe");
    let mut command = Command::new(taskkill);
    command
        .args(["/T", "/F", "/PID", &pid.to_string()])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    isolate(&mut command);
    // The caller kills the direct child regardless, so a failure only leaves what the
    // tool itself started.
    let _ = command.status();
}
