use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The executable `program` names: itself when it is a path, otherwise the first match on
/// `PATH`. Only absolute `PATH` entries count, so the current directory is never searched.
pub(crate) fn resolve(program: &str) -> Option<PathBuf> {
    if program.contains(['/', '\\']) {
        let path = PathBuf::from(program);
        return is_runnable(&path).then_some(path);
    }
    let search = std::env::var_os("PATH")?;
    for directory in std::env::split_paths(&search) {
        if !directory.is_absolute() {
            continue;
        }
        for candidate in candidates(&directory, program) {
            if is_runnable(&candidate) {
                return Some(candidate);
            }
        }
    }
    None
}

#[cfg(windows)]
fn candidates(directory: &Path, program: &str) -> Vec<PathBuf> {
    let extensions = std::env::var_os("PATHEXT")
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or_else(|| ".COM;.EXE;.BAT;.CMD".to_string());
    let has_extension = Path::new(program).extension().is_some();
    let mut found = Vec::new();
    if has_extension {
        found.push(directory.join(program));
    }
    for extension in extensions.split(';').filter(|e| !e.is_empty()) {
        let mut name = OsString::from(program);
        name.push(extension);
        found.push(directory.join(name));
    }
    found
}

#[cfg(not(windows))]
fn candidates(directory: &Path, program: &str) -> Vec<PathBuf> {
    vec![directory.join(OsString::from(program))]
}

#[cfg(windows)]
fn is_runnable(path: &Path) -> bool {
    path.is_file()
}

#[cfg(not(windows))]
fn is_runnable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata()
        .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_that_exists_nowhere_resolves_to_nothing() {
        assert!(resolve("definitely-not-a-program-7c1e").is_none());
    }

    #[test]
    fn a_path_to_a_missing_file_resolves_to_nothing() {
        let dir = tempfile::tempdir().unwrap();
        assert!(resolve(&dir.path().join("absent").display().to_string()).is_none());
    }
}
