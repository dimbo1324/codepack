//! Reading a finished export back: its project profile, and handing one of its reports
//! to the operating system.

use crate::commands::ValidatedResultPath;
use crate::error::{CommandError, CommandResult, code};

use super::bundle::extract_validated_bundle;

/// Finds a bundle file by name, checking the layouts an export can produce.
pub(super) fn find_in_bundle(
    bundle_dir: &std::path::Path,
    relative: &[&str],
) -> Option<std::path::PathBuf> {
    // Reports live under `reports/insights/`; the manifest and project profile sit at the
    // bundle root. A bundle whose project directory was included nests everything one
    // level down under the project name, so the root's single subdirectory is tried too.
    let mut roots = vec![bundle_dir.to_path_buf()];
    if let Ok(entries) = std::fs::read_dir(bundle_dir) {
        for entry in entries.flatten() {
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                roots.push(entry.path());
            }
        }
    }

    for root in roots {
        for candidate in relative {
            let path = root.join(candidate);
            if path.is_file() {
                return Some(path);
            }
        }
    }
    None
}

/// Reads back the `PROJECT_PROFILE.json` a past export wrote, for the Analytics page.
///
/// `result_path` is whatever the run recorded — an archive, or an archive-set directory.
/// The profile is read from inside it; see [`super::extracted_bundle_dir_at`] for why extraction
/// is necessary rather than looking beside the file.
#[tauri::command(async)]
pub fn read_project_profile(
    result_path: String,
) -> CommandResult<crate::dto::ProjectProfileSummary> {
    let paths = homedeck_core::AppPaths::resolve()?;
    read_project_profile_at(&paths, &result_path)
}

/// [`read_project_profile`] against an explicit [`homedeck_core::AppPaths`] — the form
/// every test in this module uses, so that reading a profile back is tested along with
/// the validation step audit 2026-09-07 (S-1) found missing here entirely: before this
/// pass, this command extracted and read whatever directory or archive path the webview
/// supplied, with no check that any export had ever produced it.
///
/// `pub` rather than `pub(crate)` for the same reason as [`super::run_to_completion`]:
/// the wizard-flow integration test in `tests/end_to_end.rs` records its run against a
/// temporary database, so reading it back afterwards has to go through that same
/// explicit [`homedeck_core::AppPaths`] rather than the real one `AppPaths::resolve()`
/// would give the public command.
pub fn read_project_profile_at(
    paths: &homedeck_core::AppPaths,
    result_path: &str,
) -> CommandResult<crate::dto::ProjectProfileSummary> {
    let validated = ValidatedResultPath::resolve(paths, result_path)?;
    let bundle_dir = extract_validated_bundle(paths, &validated)?;
    let profile_file = find_in_bundle(&bundle_dir, &["PROJECT_PROFILE.json"]).ok_or_else(|| {
        CommandError::coded(
            code::PROFILE_MISSING,
            "this export contains no PROJECT_PROFILE.json; the run may have been cancelled \
             before its analytics step ran",
        )
    })?;

    let text = std::fs::read_to_string(&profile_file)?;
    let value: serde_json::Value = serde_json::from_str(&text)?;
    let counts = &value["counts"];

    Ok(crate::dto::ProjectProfileSummary {
        project_type: string_at(&value, "project_type"),
        detected_stack: string_array_at(&value, "detected_stack"),
        risk_level: string_at(&value, "risk_level"),
        risk_reasons: string_array_at(&value, "risk_reasons"),
        files: counts["files"].as_u64().unwrap_or(0) as usize,
        folders: counts["folders"].as_u64().unwrap_or(0) as usize,
        total_size_bytes: counts["total_size_bytes"].as_u64().unwrap_or(0),
    })
}

fn string_at(value: &serde_json::Value, key: &str) -> String {
    value[key].as_str().unwrap_or_default().to_string()
}

fn string_array_at(value: &serde_json::Value, key: &str) -> Vec<String> {
    value[key]
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

/// Extracts the bundle and opens one report from it with the OS's default handler.
///
/// Opened from the extracted directory, not a temporary copy, so an HTML page's
/// relative links to the other reports resolve and the user can actually browse them.
/// Shared by [`open_dashboard`] and the three S12 report-opening commands below —
/// each of those is a one-line wrapper naming its own file and its own "not generated"
/// message, rather than a fourth copy of extraction, bundle-layout lookup, and
/// OS-handler dispatch.
///
/// Validates `result_path` itself now (audit 2026-09-07, S-1): all four callers used to
/// reach this directly with no check that the path they were handed was ever an export
/// this installation produced, which is the whole isolation the webview's empty
/// filesystem capability was meant to provide, given away by the one function every
/// report-opening command funnels through.
pub(super) fn open_bundle_report(
    paths: &homedeck_core::AppPaths,
    result_path: &str,
    candidates: &[&str],
    not_found_message: &str,
) -> CommandResult<()> {
    let validated = ValidatedResultPath::resolve(paths, result_path)?;
    let bundle_dir = extract_validated_bundle(paths, &validated)?;
    let file = find_in_bundle(&bundle_dir, candidates)
        .ok_or_else(|| CommandError::coded(code::REPORT_MISSING, not_found_message))?;

    // Handing a path to the OS handler is the most powerful thing this shell does, so the
    // file is confined to the directory that was just validated and extracted. The lookup
    // walks subdirectories, and a symlink inside an archive would otherwise be a way out
    // of it — the containment is checked on canonicalised paths rather than assumed from
    // how the lookup happens to work today.
    let resolved = file.canonicalize().map_err(|source| CommandError {
        code: crate::error::io_code(&source),
        ..CommandError::new(format!("cannot open {}: {source}", file.display()))
    })?;
    let root = bundle_dir.canonicalize().unwrap_or(bundle_dir);
    if !resolved.starts_with(&root) {
        return Err(CommandError::coded(
            code::OUTSIDE_BUNDLE,
            format!(
                "{} lies outside the extracted bundle and will not be opened",
                homedeck_core::display_path(&resolved)
            ),
        ));
    }

    tauri_plugin_opener::open_path(resolved.display().to_string(), None::<&str>)
        .map_err(CommandError::new)
}

/// Opens `REPORT_DASHBOARD.html`.
#[tauri::command(async)]
pub fn open_dashboard(result_path: String) -> CommandResult<()> {
    let paths = homedeck_core::AppPaths::resolve()?;
    open_bundle_report(
        &paths,
        &result_path,
        &[
            "reports/insights/REPORT_DASHBOARD.html",
            "REPORT_DASHBOARD.html",
        ],
        "this export contains no REPORT_DASHBOARD.html; the run may have been cancelled \
         before its reports were written",
    )
}

/// Opens `PROJECT_OVERVIEW.html` (stage S12, BLUEPRINT §B.9): the plain-language
/// overview for a reader with no code access.
#[tauri::command(async)]
pub fn open_project_overview(result_path: String) -> CommandResult<()> {
    let paths = homedeck_core::AppPaths::resolve()?;
    open_bundle_report(
        &paths,
        &result_path,
        &[
            "reports/insights/PROJECT_OVERVIEW.html",
            "PROJECT_OVERVIEW.html",
        ],
        "this export contains no PROJECT_OVERVIEW.html; the run may have been cancelled \
         before its reports were written",
    )
}

/// Opens `ONBOARDING_GUIDE.md` (stage S12).
#[tauri::command(async)]
pub fn open_onboarding_guide(result_path: String) -> CommandResult<()> {
    let paths = homedeck_core::AppPaths::resolve()?;
    open_bundle_report(
        &paths,
        &result_path,
        &[
            "reports/insights/ONBOARDING_GUIDE.md",
            "ONBOARDING_GUIDE.md",
        ],
        "this export contains no ONBOARDING_GUIDE.md; the run may have been cancelled \
         before its reports were written",
    )
}

/// Opens `REVIEW_CHECKLIST.md` (stage S12).
#[tauri::command(async)]
pub fn open_review_checklist(result_path: String) -> CommandResult<()> {
    let paths = homedeck_core::AppPaths::resolve()?;
    open_bundle_report(
        &paths,
        &result_path,
        &[
            "reports/insights/REVIEW_CHECKLIST.md",
            "REVIEW_CHECKLIST.md",
        ],
        "this export contains no REVIEW_CHECKLIST.md; the run may have been cancelled \
         before its reports were written",
    )
}
