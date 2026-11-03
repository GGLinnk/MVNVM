use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum ArgumentError {
    #[error("Expected a Rust target triple such as x86_64-unknown-linux-gnu")]
    InvalidTarget,

    #[error("Release tag must match the workspace version: {expected}")]
    VersionMismatch { expected: &'static str },
}
