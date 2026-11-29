//! Read-only inspection of the processes running on this machine and the TCP/UDP ports
//! they hold, through each operating system's own interfaces: `/proc` on Linux,
//! Toolhelp32 and IP Helper on Windows, libproc on macOS.
//!
//! Nothing here opens a connection or changes system state. A process the current user
//! may not inspect is still listed, with the fields the OS withheld left `None`.

mod join;
mod model;

#[cfg(any(target_os = "linux", test))]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
mod unsupported;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
use linux as platform;
#[cfg(target_os = "macos")]
use macos as platform;
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
use unsupported as platform;
#[cfg(windows)]
use windows as platform;

use std::time::{SystemTime, UNIX_EPOCH};

pub use model::{PortInfo, ProcessInfo, Protocol, SystemError, SystemSnapshot};

/// Every visible process, sorted by pid.
pub fn list_processes() -> Result<Vec<ProcessInfo>, SystemError> {
    let mut processes = platform::processes()?;
    join::sort_processes(&mut processes);
    Ok(processes)
}

/// Every TCP and UDP socket, IPv4 and IPv6, sorted by protocol, local port and local
/// address, with the owning process's name filled in where the pid is known.
pub fn list_ports() -> Result<Vec<PortInfo>, SystemError> {
    let processes = platform::processes()?;
    Ok(join::finish_ports(platform::sockets()?, &processes))
}

/// Processes and ports read together, so the port list's names come from the same
/// process list the snapshot carries.
pub fn snapshot() -> Result<SystemSnapshot, SystemError> {
    let processes = list_processes()?;
    let ports = join::finish_ports(platform::sockets()?, &processes);
    Ok(SystemSnapshot {
        processes,
        ports,
        taken_at_unix: unix_now(),
    })
}

fn unix_now() -> i64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(after) => i64::try_from(after.as_secs()).unwrap_or(i64::MAX),
        Err(before) => i64::try_from(before.duration().as_secs()).map_or(i64::MIN, |secs| -secs),
    }
}
