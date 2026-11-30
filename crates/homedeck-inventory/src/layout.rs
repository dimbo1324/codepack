use std::path::{Path, PathBuf};

pub(crate) const SECTIONS_DIR: &str = "sections";
pub(crate) const BACKUP_DIR: &str = "backup";
pub(crate) const DIAGNOSTICS_DIR: &str = "diagnostics";
pub(crate) const SECRETS_DIR: &str = "SECRETS";

/// Where everything of one run goes, below one result folder.
#[derive(Debug, Clone)]
pub(crate) struct Layout {
    root: PathBuf,
}

impl Layout {
    pub(crate) fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub(crate) fn root(&self) -> &Path {
        &self.root
    }

    pub(crate) fn sections(&self) -> PathBuf {
        self.root.join(SECTIONS_DIR)
    }

    pub(crate) fn backup(&self, category: &str) -> PathBuf {
        self.root.join(BACKUP_DIR).join(category)
    }

    pub(crate) fn diagnostics(&self) -> PathBuf {
        self.root.join(DIAGNOSTICS_DIR)
    }

    pub(crate) fn secrets(&self) -> PathBuf {
        self.root.join(SECRETS_DIR)
    }

    /// `path` relative to the result folder, with `/` separators on every OS.
    pub(crate) fn relative(&self, path: &Path) -> String {
        path.strip_prefix(&self.root)
            .unwrap_or(path)
            .components()
            .map(|part| part.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("/")
    }

    pub(crate) fn is_inside_secrets(&self, path: &Path) -> bool {
        path.starts_with(self.secrets())
    }
}
