use std::time::Duration;

pub(super) const REPOSITORY: &str =
    "https://repo.maven.apache.org/maven2/org/apache/maven/apache-maven";
pub(super) const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
pub(super) const REQUEST_TIMEOUT: Duration = Duration::from_secs(300);
pub(super) const MAX_ARCHIVE_BYTES: u64 = 128 * 1024 * 1024;
pub(super) const MAX_METADATA_BYTES: u64 = 2 * 1024 * 1024;
pub(super) const MAX_CHECKSUM_BYTES: u64 = 4096;
pub(super) const HASH_BUFFER_BYTES: usize = 65_536;
pub(super) const SHA512_HEX_DIGITS: usize = 128;
pub(super) const USER_AGENT: &str = concat!("mvnvm/", env!("CARGO_PKG_VERSION"));
