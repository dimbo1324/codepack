//! Read-only disk usage analysis: what a folder weighs, which of its parts weigh the
//! most, and which directories can be rebuilt from what sits beside them.
//!
//! Nothing here writes, renames or deletes (invariant I2), and no link is ever followed
//! (invariant I7): symlinks, junctions and every other reparse point are counted in
//! [`DiskReport::skipped_links`] and left alone.
//!
//! Sizes are apparent file sizes in bytes (invariant I4): the length each file reports,
//! not the blocks it occupies, so a hard-linked file counts once per name and a sparse
//! file counts at its full length. Directories themselves weigh nothing.
//!
//! Memory is bounded by the requested top-N sizes and by the directories awaiting a
//! visit, never by the number of files.

mod detect;
mod error;
mod report;
mod scan;
mod top;

pub use error::DiskError;
pub use report::{DiskEntry, DiskReport, DiskScanOptions, Reclaimable};
pub use scan::scan;
