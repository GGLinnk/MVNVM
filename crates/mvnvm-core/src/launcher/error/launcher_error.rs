use thiserror::Error;

use crate::StorageError;

#[derive(Debug, Error)]
pub enum LauncherError {
    #[error(transparent)]
    Storage(#[from] StorageError),

    #[error("Launcher filesystem operation failed: {0}")]
    Io(#[from] std::io::Error),

    #[error("Launcher paths must be UTF-8")]
    NonUtf8Path,

    #[error("Batch shim paths cannot contain %, !, quotes or line breaks")]
    UnsupportedBatchPath,

    #[error("Cannot launch Maven; check that a compatible JDK is installed: {0}")]
    Spawn(#[source] std::io::Error),
}
