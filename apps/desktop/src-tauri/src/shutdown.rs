//! What has to happen before the application goes away, however it is asked to.
//!
//! Three paths lead out and each calls [`release`]: the window being destroyed, the
//! tray's Quit, and Tauri's final `RunEvent::Exit`. More than one of them fires on an
//! ordinary exit, so everything here is safe to repeat.

use crate::state::AppState;

/// Stops background work and undoes every pause codepack placed on another process.
pub fn release(state: &AppState) {
    // A background export holding a half-built staging directory must be told to stop,
    // or it would keep writing into a directory nobody is going to look at. The
    // pipeline's own cleanup then removes it.
    state.runs.cancel_all();
    state.watch.clear();
    // Failures are in the activity log; there is no window left to show them in, and a
    // later call tries them again.
    let _still_suspended = state.processes.resume_all_suspended();
}
