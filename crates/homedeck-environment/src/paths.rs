use std::collections::HashSet;
use std::path::Path;

use homedeck_core::CancellationToken;

use crate::host::{Host, is_local_absolute};
use crate::masking;
use crate::report::PathEntry;

/// The entries of `PATH` in order. `exists` is true only for a directory at a local
/// absolute location; relative and network entries are never looked up.
pub(crate) fn entries(host: &Host, cancel: &CancellationToken) -> Vec<PathEntry> {
    let mut seen = HashSet::new();
    let mut entries = Vec::new();
    for entry in host.path_entries() {
        if cancel.is_cancelled() {
            break;
        }
        entries.push(PathEntry {
            exists: is_local_absolute(&entry) && entry.is_dir(),
            duplicate: !seen.insert(comparison_key(&entry)),
            path: masking::path(&entry),
        });
    }
    entries
}

/// Two spellings of one directory compare equal: a trailing separator never matters,
/// and on Windows neither does case or the direction of a slash.
fn comparison_key(path: &Path) -> String {
    let text = path.to_string_lossy();
    if cfg!(windows) {
        text.replace('/', "\\")
            .trim_end_matches('\\')
            .to_lowercase()
    } else {
        text.trim_end_matches('/').to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(path: &str) -> String {
        comparison_key(Path::new(path))
    }

    #[test]
    fn a_trailing_separator_does_not_make_a_new_directory() {
        assert_eq!(key("/opt/tools/"), key("/opt/tools"));
    }

    #[test]
    fn case_matters_only_where_the_file_system_says_so() {
        assert_eq!(key("/opt/Tools") == key("/opt/tools"), cfg!(windows));
        assert_eq!(key("C:/tools") == key(r"c:\TOOLS\"), cfg!(windows));
    }
}
