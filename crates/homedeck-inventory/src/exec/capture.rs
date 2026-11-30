use std::io::{ErrorKind, Read};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use homedeck_core::CancellationToken;

/// A listing is read by people; anything past this is dropped and the report says so.
pub(super) const OUTPUT_CAP_BYTES: usize = 16 * 1024 * 1024;
const CHUNK_BYTES: usize = 16 * 1024;
const CANCEL_CHECK_INTERVAL: Duration = Duration::from_millis(10);

/// One pipe drained on its own thread, so a chatty tool never blocks on a full pipe and a
/// grandchild holding the pipe open never blocks the caller.
pub(super) struct Capture {
    buffer: Arc<Mutex<Vec<u8>>>,
    truncated: Arc<AtomicBool>,
    done: Receiver<()>,
}

impl Capture {
    pub(super) fn start(pipe: Option<impl Read + Send + 'static>) -> Self {
        let buffer = Arc::new(Mutex::new(Vec::new()));
        let truncated = Arc::new(AtomicBool::new(false));
        let (sender, done) = mpsc::channel();
        if let Some(pipe) = pipe {
            let sink = Arc::clone(&buffer);
            let cut = Arc::clone(&truncated);
            // A thread that cannot start drops the sender, so `finish` returns at once.
            let _ = std::thread::Builder::new().spawn(move || {
                drain(pipe, &sink, &cut);
                let _ = sender.send(());
            });
        }
        Self {
            buffer,
            truncated,
            done,
        }
    }

    /// What arrived by the time the pipe closed, by `deadline`, or by cancellation.
    pub(super) fn finish(self, deadline: Instant, cancel: &CancellationToken) -> (Vec<u8>, bool) {
        while !cancel.is_cancelled() && Instant::now() < deadline {
            match self.done.recv_timeout(CANCEL_CHECK_INTERVAL) {
                Err(RecvTimeoutError::Timeout) => {}
                Ok(()) | Err(RecvTimeoutError::Disconnected) => break,
            }
        }
        let bytes =
            std::mem::take(&mut *self.buffer.lock().unwrap_or_else(PoisonError::into_inner));
        (bytes, self.truncated.load(Ordering::SeqCst))
    }
}

fn drain(mut pipe: impl Read, sink: &Mutex<Vec<u8>>, truncated: &AtomicBool) {
    let mut chunk = vec![0u8; CHUNK_BYTES];
    loop {
        match pipe.read(&mut chunk) {
            Ok(0) => break,
            Ok(read) => {
                let mut buffer = sink.lock().unwrap_or_else(PoisonError::into_inner);
                let room = OUTPUT_CAP_BYTES.saturating_sub(buffer.len());
                if read > room {
                    truncated.store(true, Ordering::SeqCst);
                }
                buffer.extend_from_slice(&chunk[..read.min(room)]);
            }
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(_) => break,
        }
    }
}
