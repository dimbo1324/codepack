//! The parallel walk. Every directory is one rayon task, and a task never recurses into
//! another: it spawns its subdirectories, and whichever task finishes a directory last
//! folds its totals into the parent. Tree depth therefore never becomes stack depth.

mod links;
mod progress;
#[cfg(test)]
mod tests;

use std::ffi::OsStr;
use std::fs::{self, ReadDir};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Duration;

use codepack_core::CancellationToken;

use crate::detect::{self, Category, Markers};
use crate::top::{Ranked, TopN};
use crate::{DiskEntry, DiskError, DiskReport, DiskScanOptions, Reclaimable};
use progress::{PROGRESS_INTERVAL, Progress};

/// Walks `root` and reports what it holds. Read-only; no link is followed.
///
/// `on_progress` receives the number of files seen so far, from worker threads, one call
/// at a time, with non-decreasing values, throttled, and once more with the final count
/// when the walk completes.
///
/// A cancelled scan returns [`DiskError::Cancelled`] and no partial report.
pub fn scan(
    root: &Path,
    options: &DiskScanOptions,
    on_progress: &(dyn Fn(u64) + Sync),
    cancel: &CancellationToken,
) -> Result<DiskReport, DiskError> {
    scan_with_interval(root, options, on_progress, cancel, PROGRESS_INTERVAL)
}

fn scan_with_interval(
    root: &Path,
    options: &DiskScanOptions,
    on_progress: &(dyn Fn(u64) + Sync),
    cancel: &CancellationToken,
    progress_interval: Duration,
) -> Result<DiskReport, DiskError> {
    if cancel.is_cancelled() {
        return Err(DiskError::Cancelled);
    }
    let unreadable_root = |source| DiskError::Root {
        path: root.to_path_buf(),
        source,
    };
    let root_path = std::path::absolute(root).map_err(unreadable_root)?;
    let metadata = fs::symlink_metadata(&root_path).map_err(unreadable_root)?;
    if links::is_link(&metadata) {
        return Err(DiskError::RootIsLink { path: root_path });
    }
    if !metadata.is_dir() {
        return Err(DiskError::NotADirectory { path: root_path });
    }
    let entries = fs::read_dir(&root_path).map_err(unreadable_root)?;

    let walk = Walk::new(
        options,
        Progress::new(on_progress, progress_interval),
        cancel,
    );
    let root_node = Arc::new(Node::new(root_path.clone(), None, true, None));
    rayon::scope(|scope| walk.visit(scope, Arc::clone(&root_node), Some(entries)));

    if cancel.is_cancelled() {
        return Err(DiskError::Cancelled);
    }
    let total_files = root_node.files.load(Ordering::SeqCst);
    on_progress(total_files);

    Ok(DiskReport {
        root: display(&root_path),
        total_bytes: root_node.bytes.load(Ordering::SeqCst),
        total_files,
        children: into_entries(walk.children),
        largest_files: into_entries(walk.largest_files),
        reclaimable: into_reclaimable(walk.reclaimable),
        unreadable: walk.unreadable.into_inner(),
        skipped_links: walk.skipped_links.into_inner(),
    })
}

/// A directory whose totals are still being gathered.
struct Node {
    path: PathBuf,
    parent: Option<Arc<Node>>,
    /// Whether this directory and those below may still be reported as reclaimable.
    detect: bool,
    /// What the parent's files say this directory is.
    assigned: Option<Category>,
    category: OnceLock<Category>,
    bytes: AtomicU64,
    files: AtomicU64,
    /// The directory's own listing plus every subdirectory not yet finished.
    pending: AtomicUsize,
}

impl Node {
    fn new(
        path: PathBuf,
        parent: Option<Arc<Node>>,
        detect: bool,
        assigned: Option<Category>,
    ) -> Self {
        Self {
            path,
            parent,
            detect,
            assigned,
            category: OnceLock::new(),
            bytes: AtomicU64::new(0),
            files: AtomicU64::new(0),
            pending: AtomicUsize::new(1),
        }
    }

    fn add(&self, bytes: u64, files: u64) {
        // Saturating rather than `fetch_add`: sparse files can report lengths large
        // enough for a sum to wrap, and a pinned maximum is the honest failure.
        let saturating = |counter: &AtomicU64, amount: u64| {
            let _ = counter.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |current| {
                Some(current.saturating_add(amount))
            });
        };
        saturating(&self.bytes, bytes);
        saturating(&self.files, files);
    }
}

#[derive(Default)]
struct Listing {
    markers: Markers,
    directories: Vec<PathBuf>,
    bytes: u64,
    files: u64,
}

struct Walk<'a> {
    cancel: &'a CancellationToken,
    progress: Progress<'a>,
    unreadable: AtomicU64,
    skipped_links: AtomicU64,
    top_files: usize,
    children: Mutex<TopN>,
    largest_files: Mutex<TopN>,
    reclaimable: Mutex<TopN>,
}

impl<'a> Walk<'a> {
    fn new(
        options: &DiskScanOptions,
        progress: Progress<'a>,
        cancel: &'a CancellationToken,
    ) -> Self {
        Self {
            cancel,
            progress,
            unreadable: AtomicU64::new(0),
            skipped_links: AtomicU64::new(0),
            top_files: options.top_files,
            children: Mutex::new(TopN::new(options.top_children)),
            largest_files: Mutex::new(TopN::new(options.top_files)),
            reclaimable: Mutex::new(TopN::new(options.top_reclaimable)),
        }
    }

    fn visit<'scope>(
        &'scope self,
        scope: &rayon::Scope<'scope>,
        node: Arc<Node>,
        opened: Option<ReadDir>,
    ) {
        if self.cancel.is_cancelled() {
            return;
        }
        let Ok(entries) = opened.map_or_else(|| fs::read_dir(&node.path), Ok) else {
            self.count_unreadable();
            self.finish(node);
            return;
        };
        let Some(listing) = self.list(&node, entries) else {
            return;
        };
        node.add(listing.bytes, listing.files);

        let is_root = node.parent.is_none();
        let name = node.path.file_name().unwrap_or_else(|| OsStr::new(""));
        let category = if node.detect && !is_root {
            node.assigned.or_else(|| listing.markers.own_category(name))
        } else {
            None
        };
        if let Some(category) = category {
            // Cannot already be set: only this task writes this node's category.
            let _ = node.category.set(category);
        }
        let detect_below = node.detect && category.is_none() && !detect::is_dependency_store(name);

        for path in listing.directories {
            if self.cancel.is_cancelled() {
                return;
            }
            let assigned = path
                .file_name()
                .filter(|_| detect_below)
                .and_then(|child| listing.markers.child_category(child));
            let parent = Some(Arc::clone(&node));
            let child = Arc::new(Node::new(path, parent, detect_below, assigned));
            node.pending.fetch_add(1, Ordering::SeqCst);
            scope.spawn(move |scope| self.visit(scope, child, None));
        }
        self.finish(node);
    }

    /// Reads one directory, counting its files as they stream past. `None` means the
    /// scan was cancelled part-way.
    fn list(&self, node: &Node, entries: ReadDir) -> Option<Listing> {
        let is_root = node.parent.is_none();
        let mut listing = Listing::default();
        let mut largest = TopN::new(self.top_files);

        for entry in entries {
            if self.cancel.is_cancelled() {
                return None;
            }
            let Ok(entry) = entry else {
                // A failing directory stream may fail forever; stop reading it.
                self.count_unreadable();
                break;
            };
            // Does not follow links on any platform.
            let Ok(metadata) = entry.metadata() else {
                self.count_unreadable();
                continue;
            };
            if links::is_link(&metadata) {
                self.skipped_links.fetch_add(1, Ordering::Relaxed);
            } else if metadata.is_dir() {
                let path = entry.path();
                if !links::is_kernel_filesystem(&path) {
                    listing.directories.push(path);
                }
            } else if metadata.is_file() {
                let bytes = metadata.len();
                listing.markers.observe(&entry.file_name());
                listing.bytes = listing.bytes.saturating_add(bytes);
                listing.files += 1;
                let ranked = || Ranked {
                    bytes,
                    path: display(&entry.path()),
                    files: 1,
                    is_dir: false,
                    category: None,
                };
                if largest.accepts(bytes) {
                    largest.push(ranked());
                }
                if is_root {
                    let mut children = lock(&self.children);
                    if children.accepts(bytes) {
                        children.push(ranked());
                    }
                }
                self.progress.file_seen();
            }
        }

        lock(&self.largest_files).merge(largest);
        Some(listing)
    }

    /// Releases one claim on `node`; whoever releases the last one publishes the
    /// directory and carries its totals upwards.
    fn finish(&self, mut node: Arc<Node>) {
        while node.pending.fetch_sub(1, Ordering::SeqCst) == 1 {
            let Some(parent) = node.parent.clone() else {
                return;
            };
            let bytes = node.bytes.load(Ordering::SeqCst);
            let files = node.files.load(Ordering::SeqCst);
            let ranked = |category: Option<Category>| Ranked {
                bytes,
                path: display(&node.path),
                files,
                is_dir: true,
                category,
            };
            if parent.parent.is_none() {
                lock(&self.children).push(ranked(None));
            }
            if let Some(&category) = node.category.get() {
                lock(&self.reclaimable).push(ranked(Some(category)));
            }
            parent.add(bytes, files);
            node = parent;
        }
    }

    fn count_unreadable(&self) {
        self.unreadable.fetch_add(1, Ordering::Relaxed);
    }
}

fn lock(heap: &Mutex<TopN>) -> MutexGuard<'_, TopN> {
    heap.lock().unwrap_or_else(PoisonError::into_inner)
}

fn into_sorted(heap: Mutex<TopN>) -> Vec<Ranked> {
    heap.into_inner()
        .unwrap_or_else(PoisonError::into_inner)
        .into_sorted()
}

fn into_entries(heap: Mutex<TopN>) -> Vec<DiskEntry> {
    into_sorted(heap)
        .into_iter()
        .map(|ranked| DiskEntry {
            path: ranked.path,
            bytes: ranked.bytes,
            files: ranked.files,
            is_dir: ranked.is_dir,
        })
        .collect()
}

fn into_reclaimable(heap: Mutex<TopN>) -> Vec<Reclaimable> {
    into_sorted(heap)
        .into_iter()
        .filter_map(|ranked| {
            ranked.category.map(|category| Reclaimable {
                path: ranked.path,
                bytes: ranked.bytes,
                files: ranked.files,
                category: category.as_str().to_string(),
            })
        })
        .collect()
}

fn display(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}
