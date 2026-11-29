//! Module 2, "System": read-only views of running processes and occupied ports.
//!
//! Marked `async` so the OS table reads run on Tauri's worker pool rather than the main
//! thread: opening every process for its path and memory takes long enough on Windows to
//! stall the window if done there.

use codepack_system::{PortInfo, ProcessInfo, SystemSnapshot};

use crate::error::CommandResult;

#[tauri::command(async)]
pub fn list_processes() -> CommandResult<Vec<ProcessInfo>> {
    Ok(codepack_system::list_processes()?)
}

#[tauri::command(async)]
pub fn list_ports() -> CommandResult<Vec<PortInfo>> {
    Ok(codepack_system::list_ports()?)
}

#[tauri::command(async)]
pub fn system_snapshot() -> CommandResult<SystemSnapshot> {
    Ok(codepack_system::snapshot()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_snapshot_sees_this_process_and_serializes_for_the_webview() {
        let snapshot = system_snapshot().unwrap();
        assert!(
            snapshot
                .processes
                .iter()
                .any(|p| p.pid == std::process::id())
        );
        let json = serde_json::to_value(&snapshot).unwrap();
        assert!(json["processes"].is_array());
        assert!(json["ports"].is_array());
        assert!(json["taken_at_unix"].is_i64());
    }

    #[test]
    fn a_listening_socket_shows_up_with_its_owner() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let ports = list_ports().unwrap();
        let found = ports
            .iter()
            .find(|p| p.local_port == port && p.state.as_deref() == Some("LISTEN"))
            .expect("the listener must be listed");
        assert_eq!(found.pid, Some(std::process::id()));
        let json = serde_json::to_value(found).unwrap();
        assert_eq!(json["protocol"], "tcp");
    }

    #[test]
    fn processes_are_listed() {
        assert!(!list_processes().unwrap().is_empty());
    }
}
