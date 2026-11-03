use crate::constants::DISTRIBUTION_PREFIX;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

use reqwest::blocking::{Client, Response};

use crate::{MavenVersion, VersionRequest};

use super::{
    DistributionError,
    checksum::Checksum,
    constants::{
        CONNECT_TIMEOUT, MAX_ARCHIVE_BYTES, MAX_CHECKSUM_BYTES, MAX_METADATA_BYTES, REPOSITORY,
        REQUEST_TIMEOUT, USER_AGENT,
    },
    metadata::RepositoryMetadata,
    response::read_text,
    tls,
};

/// Discover and download official Maven distributions.
pub struct DistributionClient {
    client: Client,
}

impl DistributionClient {
    /// Create an HTTPS-only client with bounded request timeouts.
    pub fn new() -> Result<Self, DistributionError> {
        let client = Client::builder()
            .https_only(true)
            .connect_timeout(CONNECT_TIMEOUT)
            .timeout(REQUEST_TIMEOUT)
            .user_agent(USER_AGENT)
            .use_preconfigured_tls(tls::configuration()?)
            .build()?;

        Ok(Self { client })
    }

    /// List supported official release identifiers in version order.
    pub fn releases(&self) -> Result<Vec<MavenVersion>, DistributionError> {
        let url = format!("{REPOSITORY}/maven-metadata.xml");
        let xml = read_text(self.get(&url)?, MAX_METADATA_BYTES)?;
        let metadata: RepositoryMetadata = quick_xml::de::from_str(&xml)?;
        let mut versions = metadata.into_versions();

        versions.sort();

        Ok(versions)
    }

    /// Resolve `latest` once, leaving exact version requests unchanged.
    pub fn resolve(&self, request: &VersionRequest) -> Result<MavenVersion, DistributionError> {
        match request {
            // The returned version must outlive the borrowed request.
            VersionRequest::Exact(version) => Ok(version.clone()),
            VersionRequest::Latest => self
                .releases()?
                .into_iter()
                .rev()
                .find(MavenVersion::is_stable)
                .ok_or(DistributionError::NoStableRelease),
        }
    }

    /// Download and verify an archive, reusing an independently rechecked cache entry.
    pub fn download(
        &self,
        version: &MavenVersion,
        downloads: &Path,
    ) -> Result<PathBuf, DistributionError> {
        fs::create_dir_all(downloads)?;

        let filename = format!("{DISTRIBUTION_PREFIX}{version}-bin.zip");
        let url = format!("{REPOSITORY}/{version}/{filename}");
        let checksum = self.fetch_checksum(&url)?;
        let cached = downloads.join(filename);

        if cached.is_file() && checksum.matches(&cached)? {
            return Ok(cached);
        }

        self.fetch_archive(&url, &cached, downloads, &checksum)?;

        Ok(cached)
    }

    fn get(&self, url: &str) -> Result<Response, DistributionError> {
        Ok(self.client.get(url).send()?.error_for_status()?)
    }

    fn fetch_checksum(&self, archive_url: &str) -> Result<Checksum, DistributionError> {
        let url = format!("{archive_url}.sha512");
        let text = read_text(self.get(&url)?, MAX_CHECKSUM_BYTES)?;

        text.parse()
    }

    fn fetch_archive(
        &self,
        url: &str,
        destination: &Path,
        downloads: &Path,
        checksum: &Checksum,
    ) -> Result<(), DistributionError> {
        use std::io::Read;

        let response = self.get(url)?;

        if response
            .content_length()
            .is_some_and(|size| size > MAX_ARCHIVE_BYTES)
        {
            return Err(DistributionError::ResponseTooLarge {
                limit: MAX_ARCHIVE_BYTES,
            });
        }

        let mut pending = tempfile::NamedTempFile::new_in(downloads)?;
        let bytes_written = std::io::copy(&mut response.take(MAX_ARCHIVE_BYTES + 1), &mut pending)?;

        if bytes_written > MAX_ARCHIVE_BYTES {
            return Err(DistributionError::ResponseTooLarge {
                limit: MAX_ARCHIVE_BYTES,
            });
        }

        pending.flush()?;

        if !checksum.matches(pending.path())? {
            return Err(DistributionError::ChecksumMismatch);
        }

        pending
            .persist(destination)
            .map_err(|error| DistributionError::File {
                path: destination.to_owned(),
                source: error.error,
            })?;

        Ok(())
    }
}
