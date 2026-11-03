use std::path::PathBuf;

use thiserror::Error;

use crate::VersionError;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("Storage root must be an absolute path: {0}")]
    RelativeRoot(PathBuf),

    #[error("Filesystem operation failed: {0}")]
    Io(#[from] std::io::Error),

    #[error("Version file must be a regular file: {0}")]
    NotRegular(PathBuf),

    #[error("Version file exceeds {limit} bytes: {path}")]
    VersionFileTooLarge { path: PathBuf, limit: u64 },

    #[error("Invalid pin or default in {path}: {source}")]
    InvalidVersion { path: PathBuf, source: VersionError },

    #[error("Another MVNVM operation is running")]
    MutationLocked,

    #[error("This Maven version is currently in use")]
    VersionLocked,

    #[error("Cannot write a path without a parent directory: {0}")]
    MissingParent(PathBuf),
}
