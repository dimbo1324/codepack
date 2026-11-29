//! Git reports paths from the repository's root. A selection made for a project that is
//! a folder *inside* a repository therefore names nothing the project's own file list
//! contains until it is re-rooted here.

use std::path::Path;

use git2::Repository;

use super::{DiffFile, DiffSelection};
use crate::normalize::to_backslash_path;

/// Re-roots a Git selection at `directory`, dropping what lies outside it. A selection
/// without a path filter, a directory that is the repository root, or one Git cannot
/// place is returned unchanged.
///
/// Not applied by [`super::resolve_diff_selection`], whose output is a ported contract;
/// a caller that matches paths against a project's files opts in.
pub fn scope_to_directory(mut selection: DiffSelection, directory: &Path) -> DiffSelection {
    let Some(prefix) = repository_prefix(directory) else {
        return selection;
    };
    let rebase = |path: &str| path.strip_prefix(&prefix).map(str::to_string);
    selection.paths = selection
        .paths
        .map(|paths| paths.iter().filter_map(|path| rebase(path)).collect());
    selection.files = selection
        .files
        .into_iter()
        .filter_map(|file| {
            Some(DiffFile {
                relative_path: rebase(&file.relative_path)?,
                old_path: file.old_path.as_deref().and_then(rebase),
                first_changed_line: file.first_changed_line,
                status: file.status,
            })
        })
        .collect();
    selection
}

/// `directory` relative to its repository's working tree, ending in a separator; `None`
/// when it is the working tree itself or no repository holds it.
fn repository_prefix(directory: &Path) -> Option<String> {
    let repository = Repository::discover(directory).ok()?;
    let workdir = repository.workdir()?.canonicalize().ok()?;
    let directory = directory.canonicalize().ok()?;
    let relative = directory.strip_prefix(&workdir).ok()?;
    if relative.as_os_str().is_empty() {
        return None;
    }
    Some(format!("{}\\", to_backslash_path(relative)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::selection::uncommitted_selection;
    use std::fs;

    #[test]
    fn a_project_inside_a_repository_gets_its_own_relative_paths() {
        let dir = tempfile::tempdir().unwrap();
        Repository::init(dir.path()).unwrap();
        let project = dir.path().join("apps").join("web");
        fs::create_dir_all(project.join("src")).unwrap();
        fs::write(project.join("src/main.ts"), "x").unwrap();
        fs::write(dir.path().join("root.txt"), "x").unwrap();

        let selection = scope_to_directory(uncommitted_selection(&project), &project);

        assert_eq!(
            selection.paths,
            Some(["src\\main.ts".to_string()].into_iter().collect())
        );
        assert_eq!(selection.files.len(), 1);
        assert_eq!(selection.files[0].relative_path, "src\\main.ts");
    }

    #[test]
    fn the_repository_root_and_a_plain_folder_are_left_as_they_were() {
        let repository = tempfile::tempdir().unwrap();
        Repository::init(repository.path()).unwrap();
        fs::write(repository.path().join("a.txt"), "x").unwrap();
        let plain = tempfile::tempdir().unwrap();

        for root in [repository.path(), plain.path()] {
            let original = uncommitted_selection(root);
            assert_eq!(scope_to_directory(original.clone(), root), original);
        }
    }
}
