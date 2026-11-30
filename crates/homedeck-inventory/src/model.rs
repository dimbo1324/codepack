use serde::{Deserialize, Serialize};

use crate::os::Os;

/// Bumped when `report.json` changes in a way a consumer could notice.
pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Group {
    System,
    Hardware,
    Storage,
    Network,
    Devices,
    Power,
    Accounts,
    Software,
    Developer,
    Browsers,
    Personalization,
    Security,
    Events,
    Data,
}

/// What a section needs from the account running it. Never obtained by elevating: a
/// section that needs more than it has is skipped with its reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AdminNeed {
    No,
    /// Runs without, but some of what it lists is withheld by the OS.
    Partial,
    Required,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Ok,
    /// Some steps worked and some did not.
    Partial,
    Failed,
    TimedOut,
    /// Not run, for a reason the report states: not elevated, or not selected.
    Skipped,
    /// The OS has no equivalent. Recorded, never faked.
    Unavailable,
    Cancelled,
}

impl Status {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Partial => "partial",
            Self::Failed => "failed",
            Self::TimedOut => "timed out",
            Self::Skipped => "skipped",
            Self::Unavailable => "not available",
            Self::Cancelled => "cancelled",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SectionRecord {
    /// 1-based position in this run; also the `NN` of `sections/NN_<id>.txt`.
    pub index: usize,
    pub id: String,
    pub title: String,
    pub group: Group,
    pub status: Status,
    pub reason: Option<String>,
    pub duration_ms: u64,
    /// Relative to the result folder.
    pub file: String,
    /// Files this section wrote under `backup/` and `diagnostics/`.
    pub artifacts: Vec<String>,
    /// Files this section wrote under `SECRETS/`. Names only.
    pub secret_files: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatusCounts {
    pub ok: usize,
    pub partial: usize,
    pub failed: usize,
    pub timed_out: usize,
    pub skipped: usize,
    pub unavailable: usize,
    pub cancelled: usize,
}

impl StatusCounts {
    pub(crate) fn of(records: &[SectionRecord]) -> Self {
        let mut counts = Self::default();
        for record in records {
            match record.status {
                Status::Ok => counts.ok += 1,
                Status::Partial => counts.partial += 1,
                Status::Failed => counts.failed += 1,
                Status::TimedOut => counts.timed_out += 1,
                Status::Skipped => counts.skipped += 1,
                Status::Unavailable => counts.unavailable += 1,
                Status::Cancelled => counts.cancelled += 1,
            }
        }
        counts
    }
}

/// The content of `report.json`, and what a front end shows when the run ends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InventoryReport {
    pub schema_version: u32,
    pub tool_version: String,
    pub host: String,
    pub os: Os,
    pub arch: String,
    pub elevated: bool,
    pub include_secrets: bool,
    /// Where the result folder is, without a `\\?\` prefix.
    pub folder: String,
    pub started_at: String,
    pub started_at_unix: i64,
    pub finished_at: String,
    pub finished_at_unix: i64,
    pub duration_ms: u64,
    pub cancelled: bool,
    pub counts: StatusCounts,
    pub total_bytes: u64,
    pub sections: Vec<SectionRecord>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Started,
    Finished,
}

/// What a front end hears while a run goes on. Names and states only: no command output
/// ever travels here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InventoryProgress {
    /// 1-based.
    pub index: usize,
    pub total: usize,
    pub id: String,
    pub title: String,
    pub phase: Phase,
    pub status: Option<Status>,
}
