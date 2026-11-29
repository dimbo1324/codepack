use std::fs::Metadata;
use std::path::Path;

/// Every reparse point counts, not only the ones the standard library calls symlinks:
/// junctions, volume mount points, app execution aliases and cloud placeholders all
/// resolve to something other than what sits in the tree (invariant I7).
#[cfg(windows)]
pub(super) fn is_link(metadata: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;

    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    metadata.file_type().is_symlink()
        || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

#[cfg(not(windows))]
pub(super) fn is_link(metadata: &Metadata) -> bool {
    metadata.file_type().is_symlink()
}

/// Linux's virtual trees report lengths that occupy no disk — `/proc/kcore` alone claims
/// terabytes — so a scan passing through them is meaningless. Choosing one as the root
/// still scans it.
pub(super) fn is_kernel_filesystem(path: &Path) -> bool {
    cfg!(target_os = "linux") && (path == Path::new("/proc") || path == Path::new("/sys"))
}
