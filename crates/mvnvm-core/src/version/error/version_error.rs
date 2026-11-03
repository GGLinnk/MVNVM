use thiserror::Error;

/// A version cannot be represented as a safe Maven distribution identifier.
#[derive(Debug, Error)]
pub enum VersionError {
    #[error("Invalid Maven version length")]
    InvalidLength,

    #[error("Expected a Maven version such as 3.9.9")]
    InvalidCore,

    #[error("Invalid Maven version characters")]
    InvalidCharacters,

    #[error("Invalid Maven version qualifier")]
    InvalidQualifier,
}
