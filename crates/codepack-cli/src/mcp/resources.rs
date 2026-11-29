//! The reports of a bundle this session produced, offered as MCP resources.
//!
//! ## Why they exist
//!
//! Before this, an agent that called `codepack_export` got a summary and a path, and
//! then had to leave the protocol to read anything — shelling out, or asking the user.
//! The thirty reports the export just wrote are exactly what it wanted, so it can now
//! read them over the same pipe.
//!
//! ## Why only what this server wrote
//!
//! `resources/read` takes a URI from the client, and a server that opened whatever URI
//! it was handed would be a file-reading service wearing a scanner's name — reachable by
//! anything that can speak to the pipe, including a prompt-injected model. So the
//! registry is the authority: a URI is readable only because a `codepack_export` call in
//! *this* session registered it, and anything else is refused without touching the disk.
//!
//! The registry is per-process and is not persisted. A new session starts empty, which
//! is the honest state: it has produced nothing yet.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};

use codepack_core::CancellationToken;
use serde_json::{Value, json};

/// Extensions worth offering. Every one is a text artifact a model can read; an archive
/// or an image would only be a path it cannot use.
const OFFERED: [&str; 6] = ["json", "md", "txt", "sarif", "html", "mmd"];

/// Ceiling on how many files one bundle contributes, so a pathological export cannot
/// turn `resources/list` into a directory dump.
const MAX_RESOURCES: usize = 500;

/// Where a registered artifact actually is.
///
/// Both cases are real. A run that keeps its staging folder leaves the reports on disk;
/// the default run deletes it as soon as the archive is written, and then the bundle
/// *is* the archive — which is the case the first version of this module missed, so
/// `resources/list` came back empty after every ordinary export.
#[derive(Debug, Clone)]
enum Location {
    OnDisk(PathBuf),
    InArchive { archive: PathBuf, entry: String },
}

static REGISTRY: LazyLock<Mutex<BTreeMap<String, Location>>> =
    LazyLock::new(|| Mutex::new(BTreeMap::new()));

fn registry() -> std::sync::MutexGuard<'static, BTreeMap<String, Location>> {
    REGISTRY.lock().unwrap_or_else(|error| error.into_inner())
}

impl Location {
    fn name(&self) -> String {
        match self {
            Location::OnDisk(path) => path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default(),
            Location::InArchive { entry, .. } => {
                entry.rsplit('/').next().unwrap_or(entry).to_string()
            }
        }
    }

    fn mime(&self) -> &'static str {
        match self {
            Location::OnDisk(path) => mime_for(path),
            Location::InArchive { entry, .. } => mime_for(Path::new(entry)),
        }
    }

    fn read(&self) -> std::result::Result<String, String> {
        match self {
            Location::OnDisk(path) => {
                std::fs::read_to_string(path).map_err(|error| error.to_string())
            }
            Location::InArchive { archive, entry } => read_archive_entry(archive, entry),
        }
    }
}

/// Reads one member of a produced archive.
///
/// Only ever called with an entry name this module itself recorded from that archive's
/// own directory, so nothing here is a path a client chose.
fn read_archive_entry(archive: &Path, entry: &str) -> std::result::Result<String, String> {
    codepack_archive::read_bundle_entry_to_string(archive, entry, &CancellationToken::new())
        .map_err(|error| error.to_string())
}

/// A URI naming one artifact of one bundle.
///
/// `codepack://` rather than `file://`: these are not arbitrary files, they are this
/// session's own output, and a scheme of their own says so — a client cannot mistake the
/// list for permission to ask for anything else on the disk.
fn uri_for(staging: &Path, file: &Path) -> Option<String> {
    let relative = file.strip_prefix(staging).ok()?;
    let mut parts = Vec::new();
    for component in relative.components() {
        parts.push(component.as_os_str().to_string_lossy().into_owned());
    }
    Some(format!("codepack://bundle/{}", parts.join("/")))
}

fn is_offered(path: &Path) -> bool {
    path.extension()
        .map(|value| value.to_string_lossy().to_lowercase())
        .is_some_and(|extension| OFFERED.contains(&extension.as_str()))
}

fn mime_for(path: &Path) -> &'static str {
    match path
        .extension()
        .map(|value| value.to_string_lossy().to_lowercase())
        .unwrap_or_default()
        .as_str()
    {
        "json" | "sarif" => "application/json",
        "md" => "text/markdown",
        "html" => "text/html",
        _ => "text/plain",
    }
}

/// Collects the artifact files of a bundle: the reports tree, plus the manifest-level
/// files sitting at its root.
///
/// The copied project itself is deliberately not walked. Those are the user's own source
/// files, they are already on the agent's disk, and listing several thousand of them
/// would bury the thirty that are this tool's actual output.
fn collect(staging: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();

    if let Ok(entries) = std::fs::read_dir(staging) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() && is_offered(&path) {
                found.push(path);
            }
        }
    }
    collect_recursively(&staging.join("reports"), &mut found);

    found.sort();
    found.truncate(MAX_RESOURCES);
    found
}

/// The same ceiling `verify` applies, and for the same reason: this walks a bundle,
/// which may have come from anywhere, and it used to recurse one stack frame per level.
/// A crash here takes down the process serving an agent.
const MAX_REPORT_DEPTH: usize = 64;

/// Every offered artifact under `dir`.
///
/// `follow_links(false)` is not a detail: the previous version tested `path.is_dir()`,
/// which **follows** symlinks — so a link pointing at an ancestor was an infinite
/// recursion, and a link pointing outside the bundle was read from wherever it aimed.
/// Invariant I7 says links are never followed while walking, and this is now the walk
/// that obeys it rather than the exception to it.
fn collect_recursively(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in walkdir::WalkDir::new(dir)
        .max_depth(MAX_REPORT_DEPTH)
        .follow_links(false)
        .into_iter()
        .flatten()
    {
        let path = entry.path();
        if entry.file_type().is_file() && is_offered(path) {
            found.push(path.to_path_buf());
        }
    }
}

/// Whether a path names an artifact this module offers: an entry at the bundle's root,
/// or anything under its `reports` tree.
///
/// The copied project is what this excludes. Those are the user's own source files, they
/// are already on the agent's disk, and listing several thousand of them would bury the
/// thirty that are this tool's output.
fn is_bundle_artifact(relative: &str) -> bool {
    let normalised = relative.replace('\\', "/");
    let is_report = normalised.starts_with("reports/");
    let at_root = !normalised.trim_end_matches('/').contains('/');
    (is_report || at_root) && is_offered(Path::new(&normalised))
}

/// Serialises the tests that touch the registry.
///
/// The registry is process-wide by design — it describes the one bundle this *session*
/// produced — and `cargo test` runs a binary's tests on many threads. Any test that
/// registers or reads it must hold this first, or another test replaces the registry
/// underneath it. It lives here rather than inside this file's own test module because
/// `mcp::tests` reaches the registry through the protocol and has to take the same lock;
/// when it did not, it failed roughly one run in ten.
#[cfg(test)]
pub(crate) fn test_guard() -> std::sync::MutexGuard<'static, ()> {
    static SERIALISE: Mutex<()> = Mutex::new(());
    SERIALISE.lock().unwrap_or_else(|error| error.into_inner())
}

/// Replaces the registry with the artifacts of the bundle just produced.
///
/// `staging` is where the run assembled it and `archive` is what it wrote; whichever
/// still exists is what gets registered. The default run deletes the staging folder as
/// soon as the archive is written, so the archive is the usual answer.
///
/// Replaces rather than adds: the resources describe *the* bundle this session last
/// produced, and leaving an earlier export's reports listed beside a newer one's would
/// let an agent read a stale answer while believing it read the current one.
pub(crate) fn register_bundle(staging: &Path, archive: Option<&Path>) {
    let mut entries = BTreeMap::new();

    if staging.is_dir() {
        for file in collect(staging) {
            if let Some(uri) = uri_for(staging, &file) {
                entries.insert(uri, Location::OnDisk(file));
            }
        }
    }

    if entries.is_empty()
        && let Some(archive) = archive
    {
        entries = archive_entries(archive);
    }

    *registry() = entries;
}

/// The artifact members of a produced archive, as a registry.
///
/// A failure to open it registers nothing: an agent is told the bundle has no readable
/// resources, which is true, rather than being handed URIs that cannot be read.
fn archive_entries(archive: &Path) -> BTreeMap<String, Location> {
    let mut entries = BTreeMap::new();
    let Ok(names) = codepack_archive::list_bundle_entries(archive, &CancellationToken::new())
    else {
        return entries;
    };

    for name in names {
        if !is_bundle_artifact(&name) {
            continue;
        }
        entries.insert(
            format!("codepack://bundle/{}", name.replace('\\', "/")),
            Location::InArchive {
                archive: archive.to_path_buf(),
                entry: name,
            },
        );
        if entries.len() >= MAX_RESOURCES {
            break;
        }
    }
    entries
}

/// Everything currently readable, in `resources/list` shape.
pub(crate) fn list() -> Vec<Value> {
    registry()
        .iter()
        .map(|(uri, location)| {
            let name = location.name();
            json!({
                "uri": uri,
                "name": if name.is_empty() { uri.clone() } else { name },
                "mimeType": location.mime(),
            })
        })
        .collect()
}

/// The contents of one registered resource, in `resources/read` shape.
///
/// `Err` for a URI that is not registered — which is the answer for every path on the
/// machine except this session's own output, and is given without reading anything.
pub(crate) fn read(uri: &str) -> std::result::Result<Value, String> {
    let location = registry().get(uri).cloned().ok_or_else(|| {
        format!(
            "{uri} is not one of this session's resources. Only the reports of a bundle \
             produced by codepack_export in this session can be read, and \
             resources/list names them."
        )
    })?;

    let text = location
        .read()
        .map_err(|error| format!("{uri} is registered but could not be read: {error}"))?;
    Ok(json!({
        "contents": [{
            "uri": uri,
            "mimeType": location.mime(),
            "text": text,
        }]
    }))
}

#[cfg(test)]
mod tests;
