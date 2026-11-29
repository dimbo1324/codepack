use std::collections::VecDeque;
use std::io::BufRead;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

/// How long [`Incoming::poll`] waits for a line, and how long a running call's loop
/// sleeps once input has closed — short enough that a cancellation is acted on promptly.
pub(super) const POLL_INTERVAL: Duration = Duration::from_millis(25);

/// Reads lines from `input` and forwards them until the input ends or nobody is
/// listening. The body of the reader thread, shared by [`run`] and [`serve`].
pub(super) fn forward_lines(
    input: &mut (dyn BufRead + Send),
    sender: &Sender<std::io::Result<String>>,
) {
    let mut line = String::new();
    loop {
        line.clear();
        match input.read_line(&mut line) {
            // End of input: the client closed the pipe, which is a normal shutdown.
            // Dropping the sender is what tells the loop.
            Ok(0) => break,
            Ok(_) => {
                if sender.send(Ok(line.clone())).is_err() {
                    break;
                }
            }
            Err(error) => {
                let _ = sender.send(Err(error));
                break;
            }
        }
    }
}

/// Lines waiting to be handled: from the reader thread, and from mid-call arrivals.
pub(super) struct Incoming<'a> {
    lines: &'a Receiver<std::io::Result<String>>,
    /// Read while a tool call was running, to be handled in arrival order once it ends.
    pub(super) queued: VecDeque<String>,
    /// The reader thread has stopped: end of input, or the error below.
    pub(super) closed: bool,
    /// A read failure, reported once the current call has been answered. Answering
    /// first matters — the client is blocked on that response, and dropping it to
    /// report an error nobody is reading would be the worse of the two.
    pub(super) error: Option<std::io::Error>,
}

impl<'a> Incoming<'a> {
    pub(super) fn new(lines: &'a Receiver<std::io::Result<String>>) -> Self {
        Self {
            lines,
            queued: VecDeque::new(),
            closed: false,
            error: None,
        }
    }

    fn absorb(&mut self, message: std::io::Result<String>) {
        match message {
            Ok(line) => self.queued.push_back(line),
            Err(error) => {
                self.error = Some(error);
                self.closed = true;
            }
        }
    }

    /// The next line, waiting for one if necessary. `None` ends the session.
    pub(super) fn next_line(&mut self) -> Option<String> {
        if let Some(line) = self.queued.pop_front() {
            return Some(line);
        }
        if self.closed {
            return None;
        }
        match self.lines.recv() {
            Ok(message) => {
                self.absorb(message);
                self.queued.pop_front()
            }
            Err(_) => {
                self.closed = true;
                None
            }
        }
    }

    /// Whatever has arrived, without waiting long. For use while a call is running.
    ///
    /// What is already in hand comes first, and only then does `closed` end the answer.
    /// The other order would drop a line that arrived just before the input closed —
    /// including a `notifications/cancelled`, the one message this function exists to
    /// catch.
    pub(super) fn poll(&mut self) -> Option<String> {
        if let Some(line) = self.queued.pop_front() {
            return Some(line);
        }
        if self.closed {
            return None;
        }
        match self.lines.recv_timeout(POLL_INTERVAL) {
            Ok(message) => {
                self.absorb(message);
                self.queued.pop_front()
            }
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => {
                self.closed = true;
                None
            }
        }
    }
}
