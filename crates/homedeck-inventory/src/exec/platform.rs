//! The two things that differ per OS when running a command: not showing a window, and
//! ending a command together with everything it started.

use std::process::{Command, Stdio};

#[cfg(windows)]
pub(super) fn isolate(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    /// Without it every console tool started from the desktop app flashes a window.
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
pub(super) fn isolate(command: &mut Command) {
    use std::os::unix::process::CommandExt;
    command.process_group(0);
}

/// The system's own `taskkill`, addressed absolutely: ending a tree otherwise needs raw
/// Windows calls, and `unsafe` is not available here.
#[cfg(windows)]
pub(super) fn kill_tree(pid: u32) {
    let Some(root) = std::env::var_os("SystemRoot") else {
        return;
    };
    let taskkill = std::path::PathBuf::from(root)
        .join("System32")
        .join("taskkill.exe");
    let mut command = Command::new(taskkill);
    command
        .args(["/T", "/F", "/PID", &pid.to_string()])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    isolate(&mut command);
    // The caller kills the direct child regardless.
    let _ = command.status();
}

#[cfg(not(windows))]
pub(super) fn kill_tree(pid: u32) {
    const KILL_PROGRAMS: &[&str] = &["/bin/kill", "/usr/bin/kill"];
    let Some(program) = KILL_PROGRAMS
        .iter()
        .find(|program| std::path::Path::new(program).is_file())
    else {
        return;
    };
    let _ = Command::new(program)
        .args(["-s", "KILL", "--", &format!("-{pid}")])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}
