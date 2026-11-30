use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{InventoryError, Result};
use crate::layout::Layout;
use crate::model::{InventoryReport, SectionRecord};
use crate::options::InventoryOptions;

use super::docs;

/// One section after it ran, with the text it produced.
pub(super) struct Finished {
    pub record: SectionRecord,
    pub text: String,
    pub started_at: String,
    /// Files folded into the combined report.
    pub combined: Vec<PathBuf>,
}

pub(super) fn make_dir(path: &Path) -> Result<()> {
    fs::create_dir_all(path).map_err(|source| InventoryError::Write {
        path: path.to_path_buf(),
        source,
    })
}

fn write_text(path: &Path, text: &str) -> Result<()> {
    fs::write(path, text).map_err(|source| InventoryError::Write {
        path: path.to_path_buf(),
        source,
    })
}

/// Writes every file that describes the run. The report passed in gets each section's
/// file name and the folder's size filled in on the way.
pub(super) fn write_all(
    layout: &Layout,
    report: &mut InventoryReport,
    finished: &[Finished],
    options: &InventoryOptions,
) -> Result<()> {
    for (record, section) in report.sections.iter_mut().zip(finished) {
        record.file = format!("sections/{:02}_{}.txt", record.index, record.id);
        write_text(
            &layout.root().join(&record.file),
            &docs::section_file(record, &section.started_at, &section.text),
        )?;
    }

    let full = full_report(report, finished);
    write_text(&layout.root().join("Full_Report.txt"), &full)?;
    write_text(
        &layout.root().join("Combined_Report.txt"),
        &combined_report(layout, &full, finished, options.max_file_bytes),
    )?;
    write_text(&layout.root().join("Summary.txt"), &docs::summary(report))?;
    write_text(&layout.root().join("README.txt"), &docs::readme(report))?;
    if report.sections.iter().any(|s| !s.secret_files.is_empty()) {
        write_text(&layout.secrets().join("README.txt"), docs::secrets_readme())?;
    }

    report.total_bytes = folder_bytes(layout.root());
    let json = serde_json::to_string_pretty(report).map_err(|error| InventoryError::Write {
        path: layout.root().join("report.json"),
        source: std::io::Error::other(error),
    })?;
    write_text(&layout.root().join("report.json"), &json)
}

fn full_report(report: &InventoryReport, finished: &[Finished]) -> String {
    let mut text = format!(
        "================================================\n\
         \x20       SYSTEM INVENTORY REPORT\n\
         \x20       Computer: {}   User: {}\n\
         \x20       Date: {}   Administrator: {}\n\
         ================================================\n",
        report.host,
        std::env::var("USERNAME")
            .or_else(|_| std::env::var("USER"))
            .unwrap_or_default(),
        report.started_at,
        if report.elevated { "yes" } else { "no" },
    );
    for section in finished {
        text.push_str(&docs::banner(&section.record.title));
        text.push_str(&section.text);
        if !section.text.ends_with('\n') {
            text.push('\n');
        }
    }
    text.push_str("\n================================================\n        END OF REPORT\n================================================\n");
    text
}

/// The full report with the exported lists after it. Nothing from `SECRETS/` goes in.
fn combined_report(
    layout: &Layout,
    full: &str,
    finished: &[Finished],
    max_file_bytes: u64,
) -> String {
    let mut text = full.to_string();
    for path in finished.iter().flat_map(|section| &section.combined) {
        if layout.is_inside_secrets(path) {
            continue;
        }
        let Ok(metadata) = fs::metadata(path) else {
            continue;
        };
        if metadata.len() > max_file_bytes {
            continue;
        }
        let Ok(bytes) = fs::read(path) else {
            continue;
        };
        text.push_str("\n\n========================================\n");
        text.push_str(&format!("   FILE: {}\n", layout.relative(path)));
        text.push_str("========================================\n\n");
        text.push_str(&String::from_utf8_lossy(&bytes));
    }
    text
}

fn folder_bytes(root: &Path) -> u64 {
    walkdir::WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .flatten()
        .filter(|entry| entry.file_type().is_file())
        .filter_map(|entry| entry.metadata().ok())
        .map(|metadata| metadata.len())
        .sum()
}
