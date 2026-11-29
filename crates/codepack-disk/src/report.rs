use serde::Serialize;

const DEFAULT_TOP_CHILDREN: usize = 100;
const DEFAULT_TOP_FILES: usize = 50;
const DEFAULT_TOP_RECLAIMABLE: usize = 100;

/// How many of the largest items of each kind a report keeps. Totals always cover
/// everything walked, whatever these limits cut from the lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiskScanOptions {
    pub top_children: usize,
    pub top_files: usize,
    pub top_reclaimable: usize,
}

impl Default for DiskScanOptions {
    fn default() -> Self {
        Self {
            top_children: DEFAULT_TOP_CHILDREN,
            top_files: DEFAULT_TOP_FILES,
            top_reclaimable: DEFAULT_TOP_RECLAIMABLE,
        }
    }
}

/// One file or directory with everything it contains.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DiskEntry {
    /// Absolute path; a name that is not valid Unicode is rendered lossily.
    pub path: String,
    pub bytes: u64,
    pub files: u64,
    pub is_dir: bool,
}

/// A directory that a build tool or package manager can recreate. Only the outermost
/// one of a nest is listed, so the entries never overlap.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Reclaimable {
    pub path: String,
    pub bytes: u64,
    pub files: u64,
    /// `node_modules`, `rust_target`, `python_venv`, `python_cache`, `build_output`,
    /// `gradle_cache`, `dotnet_build` or `maven_target`.
    pub category: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DiskReport {
    pub root: String,
    pub total_bytes: u64,
    pub total_files: u64,
    /// The largest immediate children of the root, largest first.
    pub children: Vec<DiskEntry>,
    pub largest_files: Vec<DiskEntry>,
    pub reclaimable: Vec<Reclaimable>,
    pub unreadable: u64,
    pub skipped_links: u64,
}
