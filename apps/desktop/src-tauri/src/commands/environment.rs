//! Module "Environment": installed developer tools, environment variables and `PATH`.
//!
//! `homedeck-environment` does the inspecting and masks secrets before anything is
//! returned. It runs each tool with its version option and may wait seconds for one, so
//! it works on the blocking pool, and it is registered with [`AppState::runs`] so that
//! closing the window stops it and the processes it started.

use std::sync::Arc;

use homedeck_core::CancellationToken;
use homedeck_environment::EnvironmentReport;
use tauri::State;

use crate::error::CommandResult;
use crate::state::{AppState, RunRegistry};

use super::blocking;

#[tauri::command]
pub async fn environment_report(state: State<'_, AppState>) -> CommandResult<EnvironmentReport> {
    inspect_registered(state.runs.clone(), homedeck_environment::inspect).await
}

/// Runs `inspect` off the calling thread under a token that closing the window cancels.
async fn inspect_registered<T: Send + 'static>(
    runs: Arc<RunRegistry>,
    inspect: impl FnOnce(&CancellationToken) -> T + Send + 'static,
) -> CommandResult<T> {
    // Registered before the work is queued, so a window closed in between is noticed.
    let run = runs.scoped();
    blocking(move || Ok(inspect(run.cancel_token()))).await
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::channel;
    use std::time::{Duration, Instant};

    use super::*;

    const PATIENCE: Duration = Duration::from_secs(20);

    #[test]
    fn closing_the_window_cancels_an_inspection_in_progress() {
        let runs = Arc::new(RunRegistry::default());
        let (started, has_started) = channel();
        let registry = Arc::clone(&runs);
        let closer = std::thread::spawn(move || {
            has_started.recv_timeout(PATIENCE).unwrap();
            // What `WindowEvent::Destroyed` does.
            registry.cancel_all();
        });

        let cancelled = tauri::async_runtime::block_on(inspect_registered(runs, move |cancel| {
            started.send(()).unwrap();
            let deadline = Instant::now() + PATIENCE;
            while !cancel.is_cancelled() && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(5));
            }
            cancel.is_cancelled()
        }))
        .unwrap();

        closer.join().unwrap();
        assert!(cancelled);
    }

    #[test]
    fn a_finished_inspection_leaves_nothing_registered() {
        let runs = Arc::new(RunRegistry::default());
        let token = tauri::async_runtime::block_on(inspect_registered(
            Arc::clone(&runs),
            CancellationToken::clone,
        ))
        .unwrap();
        runs.cancel_all();
        assert!(!token.is_cancelled(), "the run was still registered");
    }

    #[test]
    fn the_report_serializes_with_the_contract_fields() {
        let cancel = CancellationToken::new();
        cancel.cancel();
        // Cancelled up front: no tool is run, and the shape is the same.
        let report = homedeck_environment::inspect(&cancel);
        let json = serde_json::to_value(report).unwrap();
        for field in ["os", "arch", "tools", "variables", "path_entries"] {
            assert!(json.get(field).is_some(), "{field} is missing");
        }
    }
}
