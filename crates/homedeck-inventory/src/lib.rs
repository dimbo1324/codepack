//! A read-only inventory of this computer, for the day it is reinstalled or replaced:
//! hardware, operating system, disks, network, devices, accounts, programs, developer
//! tools, browsers, settings, certificates, logs, and the data that is easy to lose, with
//! backups of what can be restored. One result folder, one `report.json`.
//!
//! Local only (invariant I1): every collector runs a listing command or reads a file on
//! this machine. Nothing here refreshes a package index, checks for updates or opens a
//! connection; the package-manager and tool environments are set to say so, and commands
//! that would reach out are not run.
//!
//! The source is immutable (I2): nothing is written outside the result folder, and the
//! result folder is never created inside a folder the run reads from. Links are never
//! followed (I7) and copies are bounded in size.
//!
//! Secrets never enter a report (I3). A Wi-Fi password, a disk-encryption recovery key or
//! a product key is written only into `SECRETS/`, and only when the run was asked for
//! secrets; otherwise it is not even read. Report text passes through redaction whatever
//! produced it, and environment variables are masked with the product's own rules.
//!
//! Elevation is never requested: a section that needs administrator or root rights is
//! skipped, with its reason, when the process does not have them.

mod catalog;
mod ctx;
mod engine;
mod error;
mod exec;
mod layout;
mod model;
mod options;
mod os;
mod plan;
mod safety;
mod sources;

pub use engine::run;
pub use error::{InventoryError, Result};
pub use model::{
    AdminNeed, Group, InventoryProgress, InventoryReport, Phase, SCHEMA_VERSION, SectionRecord,
    Status, StatusCounts,
};
pub use options::InventoryOptions;
pub use os::Os;
pub use plan::{
    InventoryPlan, PlannedSection, QUESTION_CONTINUE_WITHOUT_ADMIN, QUESTION_INCLUDE_SECRETS,
    QUESTION_TIMEOUT_SECS, Question, plan,
};
