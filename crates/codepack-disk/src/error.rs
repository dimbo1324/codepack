use std::path::PathBuf;

/// Why a scan produced no report. Entries below the root that cannot be read are not
/// errors; they are counted in [`crate::DiskReport::unreadable`].
#[derive(Debug, thiserror::Error)]
pub enum DiskError {
    #[error("the disk scan was cancelled")]
    Cancelled,
    #[error("could not read {}: {source}", path.display())]
    Root {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("{} is not a directory", path.display())]
    NotADirectory { path: PathBuf },
    #[error("{} is a link; scan the folder it points to instead", path.display())]
    RootIsLink { path: PathBuf },
}
