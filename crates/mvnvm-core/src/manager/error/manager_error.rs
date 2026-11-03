use std::path::PathBuf;

use thiserror::Error;

use crate::{ArchiveError, DistributionError, LauncherError, MavenVersion, StorageError};

#[derive(Debug, Error)]
pub enum ManagerError {
    #[error(transparent)]
    Storage(#[from] StorageError),

    #[error(transparent)]
    Distribution(#[from] DistributionError),

    #[error(transparent)]
    Archive(#[from] ArchiveError),

    #[error(transparent)]
    Launcher(#[from] LauncherError),

    #[error("Installation filesystem operation failed: {0}")]
    Io(#[from] std::io::Error),

    #[error("Maven {0} is not installed; run `mvnvm install {0}`")]
    NotInstalled(MavenVersion),

    #[error("No version selected. Run `mvnvm use <version>`")]
    NoSelection,

    #[error("Incomplete installation at {}; remove it before retrying", .0.display())]
    IncompleteInstall(PathBuf),

    #[error("Maven {0} is the default; select another version first")]
    SelectedDefault(MavenVersion),
}
