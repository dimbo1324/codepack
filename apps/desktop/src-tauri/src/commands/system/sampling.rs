//! The one [`Sampler`] of the application, safe to ask from several commands at once.
//!
//! The OS enumeration is slow and runs **outside** the lock; only the arithmetic against
//! the previous reading is done inside it. That lets two readings arrive out of order, or
//! almost together (the overview and the process list refreshing at once). Feeding either
//! to the sampler would divide a counter difference by next to no time, or by a negative
//! one, so a reading that is not clearly newer than the last accepted one is shown with
//! that reading's rates and changes nothing.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use codepack_system::{ProcessInfo, ProcessSample, Sampler};

use crate::dto::SystemSnapshotReport;
use crate::error::CommandResult;

/// The shortest interval rates are computed over. Processor time advances in steps of
/// about 16 ms on Windows, so a much shorter interval reads as either idle or saturated.
/// Below the second a front end waits before its second reading.
pub const MIN_SAMPLE_INTERVAL: Duration = Duration::from_millis(500);

#[derive(Debug, Clone, Copy, Default)]
struct Rates {
    cpu_percent: Option<f32>,
    disk_read_per_sec: Option<u64>,
    disk_write_per_sec: Option<u64>,
}

/// A pid with its start time, so a reused pid inherits nothing.
type Key = (u32, Option<u64>);

#[derive(Default)]
struct Inner {
    sampler: Sampler,
    taken: Option<Instant>,
    rates: HashMap<Key, Rates>,
}

pub struct SystemSampler {
    inner: Mutex<Inner>,
    min_interval: Duration,
}

impl Default for SystemSampler {
    fn default() -> Self {
        Self::with_min_interval(MIN_SAMPLE_INTERVAL)
    }
}

impl SystemSampler {
    pub fn with_min_interval(min_interval: Duration) -> Self {
        Self {
            inner: Mutex::default(),
            min_interval,
        }
    }

    /// Processes and ports, the processes with their rates.
    pub fn snapshot(&self) -> CommandResult<SystemSnapshotReport> {
        let taken = Instant::now();
        let snapshot = codepack_system::snapshot()?;
        Ok(SystemSnapshotReport {
            processes: self.rate(snapshot.processes, taken, snapshot.logical_cpus),
            ports: snapshot.ports,
            taken_at_unix: snapshot.taken_at_unix,
            logical_cpus: snapshot.logical_cpus,
            total_memory_bytes: snapshot.total_memory_bytes,
            available_memory_bytes: snapshot.available_memory_bytes,
        })
    }

    pub fn processes(&self) -> CommandResult<Vec<ProcessSample>> {
        let taken = Instant::now();
        let processes = codepack_system::list_processes()?;
        Ok(self.rate(processes, taken, codepack_system::logical_cpus()))
    }

    /// Adds rates to a reading whose enumeration started at `taken`.
    pub fn rate(
        &self,
        processes: Vec<ProcessInfo>,
        taken: Instant,
        logical_cpus: u32,
    ) -> Vec<ProcessSample> {
        // A panic mid-sample can only lose the previous reading, which costs one round
        // of rates; refusing every later reading would be worse.
        let mut inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);

        let too_close = inner
            .taken
            .is_some_and(|last| taken.saturating_duration_since(last) < self.min_interval);
        if too_close {
            return processes
                .into_iter()
                .map(|info| {
                    let rates = inner
                        .rates
                        .get(&(info.pid, info.started_at_ms))
                        .copied()
                        .unwrap_or_default();
                    ProcessSample {
                        info,
                        cpu_percent: rates.cpu_percent,
                        disk_read_per_sec: rates.disk_read_per_sec,
                        disk_write_per_sec: rates.disk_write_per_sec,
                    }
                })
                .collect();
        }

        let samples = inner.sampler.sample(processes, taken, logical_cpus);
        inner.taken = Some(taken);
        inner.rates = samples
            .iter()
            .map(|sample| {
                (
                    (sample.info.pid, sample.info.started_at_ms),
                    Rates {
                        cpu_percent: sample.cpu_percent,
                        disk_read_per_sec: sample.disk_read_per_sec,
                        disk_write_per_sec: sample.disk_write_per_sec,
                    },
                )
            })
            .collect();
        samples
    }
}

#[cfg(test)]
mod tests;
