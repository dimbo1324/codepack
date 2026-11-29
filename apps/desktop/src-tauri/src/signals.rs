//! `SIGTERM`, `SIGINT` and `SIGHUP` on Unix: the ways a session, a service manager or a
//! closing terminal asks the application to stop. Without a handler each ends the process
//! at once, and any process homedeck had paused stays paused.
//!
//! The first signal asks the application to exit, which runs [`crate::shutdown::release`]
//! through `RunEvent::Exit` like any other exit. A second one means that did not happen in
//! time (or the user is insistent): the cleanup is run here and the process ends.

use std::io;

use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
use signal_hook::iterator::Signals;
use tauri::{AppHandle, Manager, Runtime};

use crate::shutdown;
use crate::state::AppState;

const REPEATED_SIGNAL_EXIT_CODE: i32 = 130;

pub(crate) fn install<R: Runtime>(app: &AppHandle<R>) -> io::Result<()> {
    let handle = app.clone();
    let mut first = true;
    listen(move || {
        if std::mem::take(&mut first) {
            handle.exit(0);
        } else {
            shutdown::release(&handle.state::<AppState>());
            std::process::exit(REPEATED_SIGNAL_EXIT_CODE);
        }
    })
}

/// Calls `on_signal` on a background thread for every one of the three signals.
fn listen(mut on_signal: impl FnMut() + Send + 'static) -> io::Result<()> {
    let mut signals = Signals::new([SIGTERM, SIGINT, SIGHUP])?;
    std::thread::Builder::new()
        .name("exit-signals".to_string())
        .spawn(move || {
            for _signal in signals.forever() {
                on_signal();
            }
        })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::channel;
    use std::time::Duration;

    use signal_hook::low_level::raise;

    use super::*;

    #[test]
    fn each_of_the_three_signals_reaches_the_callback_and_the_process_survives() {
        let (sender, received) = channel();
        listen(move || sender.send(()).unwrap()).unwrap();
        for signal in [SIGTERM, SIGINT, SIGHUP] {
            raise(signal).unwrap();
            received
                .recv_timeout(Duration::from_secs(10))
                .unwrap_or_else(|error| panic!("signal {signal} was not delivered: {error}"));
        }
    }
}
