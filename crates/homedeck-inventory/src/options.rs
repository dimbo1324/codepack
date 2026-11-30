use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

use serde::{Deserialize, Serialize};

const DEFAULT_MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;
const DEFAULT_MAX_SECTION_COPY_BYTES: u64 = 1024 * 1024 * 1024;

/// The answers to the two questions [`crate::plan`] reports, and the limits of a run.
///
/// The one-minute countdown that defaults each question to yes lives in the front ends;
/// the engine takes the answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct InventoryOptions {
    /// Where the result folder is created. Default: the Desktop.
    pub destination: Option<PathBuf>,
    /// When not elevated: run anyway, skipping what needs it. `false` refuses the run.
    pub continue_without_admin: bool,
    /// Write Wi-Fi passwords, recovery keys and product keys into `SECRETS/`. Off, none
    /// is read, let alone written.
    pub include_secrets: bool,
    /// Section ids to run. Empty means every section.
    pub sections: Vec<String>,
    /// Overrides every section's time budget, in seconds.
    pub section_timeout_secs: Option<u64>,
    /// Per-section time budgets, in seconds, by section id.
    pub section_timeouts: BTreeMap<String, u64>,
    /// A file larger than this is not copied; the report says so.
    pub max_file_bytes: u64,
    /// The most one section may copy into the result folder.
    pub max_section_copy_bytes: u64,
}

impl Default for InventoryOptions {
    fn default() -> Self {
        Self {
            destination: None,
            continue_without_admin: true,
            include_secrets: false,
            sections: Vec::new(),
            section_timeout_secs: None,
            section_timeouts: BTreeMap::new(),
            max_file_bytes: DEFAULT_MAX_FILE_BYTES,
            max_section_copy_bytes: DEFAULT_MAX_SECTION_COPY_BYTES,
        }
    }
}

impl InventoryOptions {
    pub(crate) fn timeout_for(&self, id: &str, default: Duration) -> Duration {
        self.section_timeouts
            .get(id)
            .or(self.section_timeout_secs.as_ref())
            .map_or(default, |seconds| Duration::from_secs(*seconds))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_per_section_budget_beats_the_global_one_which_beats_the_default() {
        let mut options = InventoryOptions {
            section_timeout_secs: Some(30),
            ..InventoryOptions::default()
        };
        options.section_timeouts.insert("cpu".into(), 5);
        let default = Duration::from_secs(90);

        assert_eq!(options.timeout_for("cpu", default), Duration::from_secs(5));
        assert_eq!(options.timeout_for("gpu", default), Duration::from_secs(30));
        assert_eq!(
            InventoryOptions::default().timeout_for("gpu", default),
            default
        );
    }

    #[test]
    fn the_defaults_never_include_secrets() {
        assert!(!InventoryOptions::default().include_secrets);
        assert!(InventoryOptions::default().continue_without_admin);
    }
}
