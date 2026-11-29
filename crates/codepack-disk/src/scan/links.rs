use std::fs::Metadata;
use std::path::Path;

/// Symlinks, and on Windows every name-surrogate reparse point (junctions, volume mount
/// points): the entries that stand for something elsewhere in the filesystem (invariant
/// I7). Other reparse points, such as OneDrive's cloud folders, hold their own content in
/// place and are walked; only metadata is read, so nothing is downloaded.
pub(super) fn is_link(metadata: &Metadata) -> bool {
    metadata.file_type().is_symlink()
}

/// Linux's virtual trees report lengths that occupy no disk — `/proc/kcore` alone claims
/// terabytes — so a scan passing through them is meaningless. Choosing one as the root
/// still scans it.
pub(super) fn is_kernel_filesystem(path: &Path) -> bool {
    cfg!(target_os = "linux") && (path == Path::new("/proc") || path == Path::new("/sys"))
}
