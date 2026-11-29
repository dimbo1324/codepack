use homedeck_core::CancellationToken;
use serde::Serialize;

use crate::host::Host;
use crate::masking;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ToolInfo {
    pub id: String,
    pub name: String,
    pub version: Option<String>,
    pub path: Option<String>,
    /// `found`, `missing`, `error` or `timeout`.
    pub status: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EnvVar {
    pub name: String,
    /// The value, or [`crate::MASK`] when `masked`.
    pub value: String,
    pub masked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PathEntry {
    pub path: String,
    pub exists: bool,
    /// Set on every occurrence after the first.
    pub duplicate: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EnvironmentReport {
    pub os: String,
    pub arch: String,
    pub tools: Vec<ToolInfo>,
    pub variables: Vec<EnvVar>,
    pub path_entries: Vec<PathEntry>,
}

/// Every variable, sorted by name without regard to case, secrets masked.
pub(crate) fn variables(host: &Host, cancel: &CancellationToken) -> Vec<EnvVar> {
    let mut variables = Vec::new();
    for (name, value) in host.variables() {
        if cancel.is_cancelled() {
            break;
        }
        let name = name.to_string_lossy();
        // Windows keeps per-drive working directories in hidden `=C:` entries.
        if name.starts_with('=') {
            continue;
        }
        variables.push(masking::variable(&name, &value.to_string_lossy()));
    }
    variables.sort_by_cached_key(|variable| (variable.name.to_lowercase(), variable.name.clone()));
    variables
}
