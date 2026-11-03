use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum PackagingError {
    #[error("Workspace packaging I/O failed: {0}")]
    Io(#[from] std::io::Error),

    #[error("Cargo returned malformed artifact metadata: {0}")]
    CargoMetadata(#[from] serde_json::Error),

    #[error("Could not write the release ZIP: {0}")]
    Zip(#[from] zip::result::ZipError),

    #[error("The xtask manifest has no workspace parent")]
    MissingWorkspace,

    #[error("Cargo failed to build the requested target")]
    BuildFailed,

    #[error("Cargo did not report a Maven Version Manager executable")]
    MissingExecutable,

    #[error("Artifact path has no parent directory")]
    MissingParent,

    #[error("The executable has no filename")]
    MissingFilename,
}
