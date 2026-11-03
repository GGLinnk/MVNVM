use std::{io, path::PathBuf};

/// A distribution could not be discovered, downloaded, or verified.
#[derive(Debug, thiserror::Error)]
pub enum DistributionError {
    #[error("Maven repository request failed: {0}")]
    Request(#[from] reqwest::Error),

    #[error("Invalid Maven repository metadata: {0}")]
    Metadata(#[from] quick_xml::DeError),

    #[error("Cannot configure TLS: {0}")]
    Tls(#[from] rustls::Error),

    #[error("Could not load system root certificates: {0:?}")]
    CertificateStore(Vec<rustls_native_certs::Error>),

    #[error("No system root certificates available")]
    NoRootCertificates,

    #[error("Distribution file operation failed: {0}")]
    Io(#[from] io::Error),

    #[error("Could not read or write {}: {source}", path.display())]
    File {
        path: PathBuf,
        #[source]
        source: io::Error,
    },

    #[error("Maven repository response exceeds the {limit} byte limit")]
    ResponseTooLarge { limit: u64 },

    #[error("Malformed SHA-512 checksum")]
    InvalidChecksum,

    #[error("SHA-512 verification failed; archive was not installed")]
    ChecksumMismatch,

    #[error("No stable Maven release found")]
    NoStableRelease,
}
