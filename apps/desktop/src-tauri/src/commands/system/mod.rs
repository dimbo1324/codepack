//! Module "System": what is running, which ports are taken, and opening one of them.
//!
//! The reads run on the blocking pool: opening every process for its path, memory and
//! counters takes long enough on Windows to stall the window if done on its thread.
//! Changing a process is [`crate::commands::process`]'s job, not this module's.

pub mod sampling;

use homedeck_system::{PortInfo, ProcessSample};
use tauri::State;

use crate::dto::SystemSnapshotReport;
use crate::error::{CommandError, CommandResult, code};
use crate::state::AppState;

use super::blocking;

/// The only host a port is ever opened on. The webview supplies a number, never a URL.
const LOOPBACK_HOST: &str = "127.0.0.1";

#[tauri::command]
pub async fn system_snapshot(state: State<'_, AppState>) -> CommandResult<SystemSnapshotReport> {
    let sampler = state.sampler.clone();
    blocking(move || sampler.snapshot()).await
}

#[tauri::command]
pub async fn list_processes(state: State<'_, AppState>) -> CommandResult<Vec<ProcessSample>> {
    let sampler = state.sampler.clone();
    blocking(move || sampler.processes()).await
}

#[tauri::command(async)]
pub fn list_ports() -> CommandResult<Vec<PortInfo>> {
    Ok(homedeck_system::list_ports()?)
}

/// The address `open_local_port` opens, refusing anything that is not a port number.
///
/// The argument is wider than `u16` so that an out-of-range number is refused here, with
/// a sentence, rather than by the argument decoder.
pub fn local_port_url(port: i64) -> CommandResult<String> {
    let valid = u16::try_from(port)
        .ok()
        .filter(|&port| port != 0)
        .ok_or_else(|| {
            CommandError::coded(
                code::INVALID_PORT,
                format!(
                    "{port} is not a port number: it must be between 1 and {}",
                    u16::MAX
                ),
            )
        })?;
    Ok(format!("http://{LOOPBACK_HOST}:{valid}"))
}

/// Opens `http://127.0.0.1:<port>` in the default browser.
///
/// The URL is built here, so this needs no capability that would let the webview open an
/// address of its own choosing.
#[tauri::command(async)]
pub fn open_local_port(port: i64) -> CommandResult<()> {
    let url = local_port_url(port)?;
    tauri_plugin_opener::open_url(url, None::<&str>).map_err(CommandError::new)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_valid_port_becomes_a_loopback_address_and_nothing_else() {
        assert_eq!(local_port_url(1).unwrap(), "http://127.0.0.1:1");
        assert_eq!(local_port_url(5173).unwrap(), "http://127.0.0.1:5173");
        assert_eq!(local_port_url(65_535).unwrap(), "http://127.0.0.1:65535");
    }

    #[test]
    fn a_number_that_is_not_a_port_is_refused() {
        for port in [0, -1, 65_536, 70_000, i64::MIN, i64::MAX] {
            let error = local_port_url(port).unwrap_err();
            assert!(
                error.message.contains("between 1 and 65535"),
                "{port}: {}",
                error.message
            );
        }
    }

    #[test]
    fn the_command_refuses_a_bad_port_before_anything_is_opened() {
        assert!(open_local_port(0).is_err());
        assert!(open_local_port(65_536).is_err());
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
}
