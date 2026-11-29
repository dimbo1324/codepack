use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};

const KILL_PROGRAMS: &[&str] = &["/bin/kill", "/usr/bin/kill"];

/// A process group of its own, so the tool and its descendants can be ended together.
pub(super) fn isolate(command: &mut Command) {
    command.process_group(0);
}

/// Signals the whole group through the `kill` program, because the system call needs
/// `unsafe`.
pub(super) fn kill_tree(pid: u32) {
    let Some(program) = KILL_PROGRAMS
        .iter()
        .find(|program| Path::new(program).is_file())
    else {
        return;
    };
    // The caller kills the direct child regardless, so a failure only leaves what the
    // tool itself started.
    let _ = Command::new(program)
        .args(["-s", "KILL", "--", &format!("-{pid}")])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}
