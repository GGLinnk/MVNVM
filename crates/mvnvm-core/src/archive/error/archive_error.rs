use std::io;

use thiserror::Error;

/// A Maven archive could not be safely validated or extracted.
#[derive(Debug, Error)]
pub enum ArchiveError {
    #[error("Archive I/O failure: {0}")]
    Io(#[from] io::Error),

    #[error("Invalid ZIP archive: {0}")]
    Zip(#[from] zip::result::ZipError),

    #[error("Archive contains too many entries")]
    TooManyEntries,

    #[error("Unsafe or nonportable ZIP path: {0:?}")]
    UnsafePath(String),

    #[error("Unexpected archive root")]
    UnexpectedRoot,

    #[error("ZIP symlinks are not supported")]
    SymbolicLink,

    #[error("Duplicate ZIP path: {0:?}")]
    DuplicatePath(String),

    #[error("Extracted archive exceeds size limit")]
    SizeLimit,

    #[error("ZIP entry exceeds declared size or extraction limit")]
    SizeMismatch,

    #[error("Archive is missing Maven launchers")]
    MissingLaunchers,
}
