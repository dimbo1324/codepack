//! What this machine offers a developer: operating system, installed tool versions,
//! environment variables and the entries of `PATH`.
//!
//! Local only (invariant I1): the single thing executed is each listed tool with its
//! version argument, with the update checks and on-demand downloads of those tools
//! switched off. Nothing is written or changed.
//!
//! Secrets never enter a report (invariant I3). A variable that looks secret by its name
//! or its value carries [`MASK`] instead, with `masked` set; a tool's output is reduced
//! to its version number; and a path that looks secret is replaced by the same mask.

mod host;
mod masking;
mod paths;
mod report;
mod tools;

use std::time::Duration;

use homedeck_core::CancellationToken;

pub use host::Host;
pub use masking::MASK;
pub use report::{EnvVar, EnvironmentReport, PathEntry, ToolInfo};

/// Every variable of `host`, sorted by name without regard to case, with the ones that
/// look secret replaced by [`MASK`]. Runs nothing: this is [`inspect_host`] without the
/// tool probes, for a caller that only needs the variables.
pub fn masked_variables(host: &Host, cancel: &CancellationToken) -> Vec<EnvVar> {
    report::variables(host, cancel)
}

/// Free text that may be a credential: itself, or [`MASK`] when it looks like one.
pub fn mask_text(text: &str) -> String {
    masking::text(text)
}

const DEFAULT_PROBE_TIMEOUT: Duration = Duration::from_secs(10);

/// Limits applied while running the tools.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbeOptions {
    /// How long one tool may run before it is killed and reported as `timeout`.
    pub timeout: Duration,
}

impl Default for ProbeOptions {
    fn default() -> Self {
        Self {
            timeout: DEFAULT_PROBE_TIMEOUT,
        }
    }
}

/// Inspects this process's own environment. Blocks while the tools run.
///
/// A cancelled inspection returns early with whatever was complete: a tool whose probe
/// did not finish is left out rather than given a status it did not earn.
pub fn inspect(cancel: &CancellationToken) -> EnvironmentReport {
    inspect_host(&Host::current(), &ProbeOptions::default(), cancel)
}

/// [`inspect`] against a supplied environment, which decides the variables reported and,
/// through its `PATH`, which executables can be found at all.
pub fn inspect_host(
    host: &Host,
    options: &ProbeOptions,
    cancel: &CancellationToken,
) -> EnvironmentReport {
    EnvironmentReport {
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        tools: tools::probe_all(host, options.timeout, cancel),
        variables: report::variables(host, cancel),
        path_entries: paths::entries(host, cancel),
    }
}
