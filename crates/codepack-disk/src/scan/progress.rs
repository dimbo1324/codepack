use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

pub(super) const PROGRESS_INTERVAL: Duration = Duration::from_millis(100);

/// Counts files and forwards the count at most once per interval.
pub(super) struct Progress<'a> {
    callback: &'a (dyn Fn(u64) + Sync),
    interval: Duration,
    files_seen: AtomicU64,
    /// Held while the callback runs, which serialises calls and keeps them monotonic.
    last_report: Mutex<Instant>,
}

impl<'a> Progress<'a> {
    pub(super) fn new(callback: &'a (dyn Fn(u64) + Sync), interval: Duration) -> Self {
        Self {
            callback,
            interval,
            files_seen: AtomicU64::new(0),
            last_report: Mutex::new(Instant::now()),
        }
    }

    pub(super) fn file_seen(&self) {
        self.files_seen.fetch_add(1, Ordering::SeqCst);
        // A worker never waits to report: if another one is reporting, this tick is
        // covered by the next.
        if let Ok(mut last) = self.last_report.try_lock()
            && last.elapsed() >= self.interval
        {
            *last = Instant::now();
            (self.callback)(self.files_seen.load(Ordering::SeqCst));
        }
    }
}
