use std::{fs::File, io::Read, path::Path, str::FromStr};

use sha2::{Digest, Sha512};

use super::{
    DistributionError,
    constants::{HASH_BUFFER_BYTES, MAX_ARCHIVE_BYTES, SHA512_HEX_DIGITS},
};

/// A validated SHA-512 checksum from Maven Central.
pub(super) struct Checksum(String);

impl Checksum {
    pub(super) fn matches(&self, path: &Path) -> Result<bool, DistributionError> {
        let file = File::open(path).map_err(|source| DistributionError::File {
            path: path.to_owned(),
            source,
        })?;

        if file.metadata()?.len() > MAX_ARCHIVE_BYTES {
            return Ok(false);
        }

        let mut file = file.take(MAX_ARCHIVE_BYTES + 1);
        let mut digest = Sha512::new();
        let mut buffer = [0; HASH_BUFFER_BYTES];

        loop {
            let bytes_read = file.read(&mut buffer)?;

            if bytes_read == 0 {
                break;
            }

            digest.update(&buffer[..bytes_read]);
        }

        // Bound verification even if a cached file grows after the metadata check.
        if file.limit() == 0 {
            return Ok(false);
        }

        let actual = base16ct::lower::encode_string(&digest.finalize());

        Ok(actual.eq_ignore_ascii_case(&self.0))
    }
}

impl FromStr for Checksum {
    type Err = DistributionError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let digest = value
            .split_whitespace()
            .next()
            .ok_or(DistributionError::InvalidChecksum)?;

        if digest.len() != SHA512_HEX_DIGITS || !digest.bytes().all(|byte| byte.is_ascii_hexdigit())
        {
            return Err(DistributionError::InvalidChecksum);
        }

        Ok(Self(digest.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use std::{io::Write, str::FromStr};

    use sha2::{Digest, Sha512};

    use super::{Checksum, DistributionError, MAX_ARCHIVE_BYTES};

    #[test]
    fn checksum_verifies_content_and_rejects_corruption() -> Result<(), DistributionError> {
        let mut archive = tempfile::NamedTempFile::new()?;
        archive.write_all(b"hello")?;

        let digest = base16ct::lower::encode_string(&Sha512::digest(b"hello"));
        let checksum = Checksum::from_str(&digest)?;

        assert!(checksum.matches(archive.path())?);

        archive.write_all(b" corrupted")?;

        assert!(!checksum.matches(archive.path())?);

        Ok(())
    }

    #[test]
    fn malformed_checksums_are_rejected() {
        for value in ["", "garbage", "0123456789", "sha512:abc"] {
            assert!(Checksum::from_str(value).is_err(), "accepted {value}");
        }
    }

    #[test]
    fn oversized_cached_archives_are_rejected() -> Result<(), DistributionError> {
        let archive = tempfile::NamedTempFile::new()?;
        archive.as_file().set_len(MAX_ARCHIVE_BYTES + 1)?;

        let digest = base16ct::lower::encode_string(&Sha512::digest(b""));
        let checksum = Checksum::from_str(&digest)?;

        assert!(!checksum.matches(archive.path())?);

        Ok(())
    }
}
