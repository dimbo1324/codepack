//! Finding each listed tool on `PATH` and asking it for its version.

mod resolve;
mod run;
mod table;
mod version;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use homedeck_core::CancellationToken;

use crate::host::Host;
use crate::masking;
use crate::report::ToolInfo;
use resolve::Resolver;
use run::{Outcome, Probe};
use table::{TOOLS, ToolSpec};

/// How many tools run at once. Starting a runtime such as the JVM or .NET is heavy
/// enough that launching the whole table together would cause false timeouts.
const MAX_CONCURRENT_PROBES: usize = 8;

#[derive(Debug, Clone, Copy)]
enum Status {
    Found,
    Missing,
    Error,
    Timeout,
}

impl Status {
    fn as_str(self) -> &'static str {
        match self {
            Self::Found => "found",
            Self::Missing => "missing",
            Self::Error => "error",
            Self::Timeout => "timeout",
        }
    }
}

/// Probes the table concurrently and returns the finished probes in table order.
///
/// Plain threads rather than the rayon pool: each one spends its life waiting on a child
/// process and would otherwise hold a worker that an export needs.
pub(crate) fn probe_all(
    host: &Host,
    timeout: Duration,
    cancel: &CancellationToken,
) -> Vec<ToolInfo> {
    let resolver = Resolver::new(host);
    let next = AtomicUsize::new(0);
    let finished = Mutex::new(Vec::with_capacity(TOOLS.len()));

    std::thread::scope(|scope| {
        for _ in 0..MAX_CONCURRENT_PROBES {
            scope.spawn(|| {
                while !cancel.is_cancelled() {
                    let index = next.fetch_add(1, Ordering::SeqCst);
                    let Some(spec) = TOOLS.get(index) else {
                        break;
                    };
                    if let Some(info) = probe(spec, &resolver, timeout, cancel) {
                        finished
                            .lock()
                            .unwrap_or_else(PoisonError::into_inner)
                            .push((index, info));
                    }
                }
            });
        }
    });

    let mut finished = finished
        .into_inner()
        .unwrap_or_else(PoisonError::into_inner);
    finished.sort_by_key(|(index, _)| *index);
    finished.into_iter().map(|(_, info)| info).collect()
}

/// `None` when the probe was cancelled before it could conclude anything.
fn probe(
    spec: &ToolSpec,
    resolver: &Resolver,
    timeout: Duration,
    cancel: &CancellationToken,
) -> Option<ToolInfo> {
    let info = |status: Status, version: Option<String>, path: Option<String>| ToolInfo {
        id: spec.id.to_string(),
        name: spec.name.to_string(),
        version,
        path,
        status: status.as_str().to_string(),
    };
    let Some(executable) = resolver.resolve(spec.executables) else {
        return Some(info(Status::Missing, None, None));
    };
    let probe = Probe {
        executable: &executable,
        arguments: spec.arguments,
        search_path: resolver.search_path(),
        timeout,
    };
    let (status, version) = match probe.run(cancel) {
        Outcome::Cancelled => return None,
        Outcome::TimedOut => (Status::Timeout, None),
        Outcome::Failed => (Status::Error, None),
        Outcome::Exited { success, output } => {
            let version = version::parse(&output, spec.version_marker);
            if success || (spec.usage_exits_nonzero && version.is_some()) {
                (Status::Found, version)
            } else {
                (Status::Error, None)
            }
        }
    };
    Some(info(status, version, Some(masking::path(&executable))))
}
