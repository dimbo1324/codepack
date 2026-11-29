use std::io::{ErrorKind, Read};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use codepack_core::CancellationToken;

/// A version banner fits many times over; anything beyond this is discarded.
pub(super) const OUTPUT_CAP_BYTES: usize = 64 * 1024;
const CHUNK_BYTES: usize = 4096;
const CANCEL_CHECK_INTERVAL: Duration = Duration::from_millis(10);

/// One pipe being drained on its own thread, so a chatty tool never blocks on a full
/// pipe and a silent grandchild holding it open never blocks the caller.
pub(super) struct Capture {
    buffer: Arc<Mutex<Vec<u8>>>,
    done: Receiver<()>,
}

impl Capture {
    pub(super) fn start(pipe: Option<impl Read + Send + 'static>) -> Self {
        let buffer = Arc::new(Mutex::new(Vec::new()));
        let (sender, done) = mpsc::channel();
        if let Some(pipe) = pipe {
            let sink = Arc::clone(&buffer);
            // A thread that cannot be started drops the sender, so `finish` returns at
            // once with nothing.
            let _ = std::thread::Builder::new().spawn(move || {
                drain(pipe, &sink);
                // The receiver is gone when the caller stopped waiting.
                let _ = sender.send(());
            });
        }
        Self { buffer, done }
    }

    /// What arrived by the time the pipe closed, by `deadline`, or by cancellation.
    pub(super) fn finish(self, deadline: Instant, cancel: &CancellationToken) -> Vec<u8> {
        while !cancel.is_cancelled() && Instant::now() < deadline {
            match self.done.recv_timeout(CANCEL_CHECK_INTERVAL) {
                Err(RecvTimeoutError::Timeout) => {}
                Ok(()) | Err(RecvTimeoutError::Disconnected) => break,
            }
        }
        std::mem::take(&mut *self.buffer.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

fn drain(mut pipe: impl Read, sink: &Mutex<Vec<u8>>) {
    let mut chunk = [0u8; CHUNK_BYTES];
    loop {
        match pipe.read(&mut chunk) {
            Ok(0) => break,
            Ok(read) => {
                let mut buffer = sink.lock().unwrap_or_else(PoisonError::into_inner);
                let room = OUTPUT_CAP_BYTES.saturating_sub(buffer.len());
                buffer.extend_from_slice(&chunk[..read.min(room)]);
            }
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(_) => break,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::sync::mpsc::Sender;

    use super::*;

    fn collect(pipe: Option<impl Read + Send + 'static>) -> Vec<u8> {
        let deadline = Instant::now() + Duration::from_secs(60);
        Capture::start(pipe).finish(deadline, &CancellationToken::new())
    }

    /// Yields its text, says so, then stays open until the test lets go of `_open`.
    struct HeldOpen {
        text: Option<&'static [u8]>,
        delivered: Sender<()>,
        closed: Receiver<()>,
    }

    impl Read for HeldOpen {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            if let Some(text) = self.text.take() {
                buffer[..text.len()].copy_from_slice(text);
                return Ok(text.len());
            }
            let _ = self.delivered.send(());
            let _ = self.closed.recv();
            Ok(0)
        }
    }

    fn held_open() -> (HeldOpen, Receiver<()>, Sender<()>) {
        let (delivered, arrived) = mpsc::channel();
        let (open, closed) = mpsc::channel();
        let pipe = HeldOpen {
            text: Some(b"tool 1.0"),
            delivered,
            closed,
        };
        (pipe, arrived, open)
    }

    #[test]
    fn output_is_capped_while_the_pipe_is_still_drained() {
        let long = io::repeat(b'a').take((OUTPUT_CAP_BYTES * 4) as u64);

        let captured = collect(Some(long));

        assert_eq!(captured.len(), OUTPUT_CAP_BYTES);
    }

    #[test]
    fn a_short_output_is_kept_whole() {
        let captured = collect(Some(&b"tool 1.0"[..]));

        assert_eq!(captured, b"tool 1.0");
    }

    #[test]
    fn an_absent_pipe_yields_nothing_at_once() {
        let captured = collect(None::<io::Empty>);

        assert!(captured.is_empty());
    }

    #[test]
    fn a_pipe_held_open_gives_up_at_the_deadline_with_what_arrived() {
        let (pipe, arrived, _open) = held_open();
        let capture = Capture::start(Some(pipe));
        arrived.recv().unwrap();

        let captured = capture.finish(Instant::now(), &CancellationToken::new());

        assert_eq!(captured, b"tool 1.0");
    }

    #[test]
    fn cancelling_stops_the_wait_for_a_pipe_held_open() {
        let (pipe, arrived, _open) = held_open();
        let capture = Capture::start(Some(pipe));
        arrived.recv().unwrap();
        let cancel = CancellationToken::new();
        cancel.cancel();
        let started = Instant::now();

        let captured = capture.finish(started + Duration::from_secs(600), &cancel);

        assert_eq!(captured, b"tool 1.0");
        assert!(started.elapsed() < Duration::from_secs(60));
    }
}
