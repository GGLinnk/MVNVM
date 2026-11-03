use std::fs::{self, File};
use std::io::Read;
use std::path::Path;

use crate::MavenVersion;

use super::StorageError;
use super::constants::VERSION_FILE_LIMIT;

pub(super) fn read_version_file(path: &Path) -> Result<Option<MavenVersion>, StorageError> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };

    if !metadata.file_type().is_file() {
        return Err(StorageError::NotRegular(path.to_owned()));
    }

    let file = open_regular_file(path)?;

    if !file.metadata()?.is_file() {
        return Err(StorageError::NotRegular(path.to_owned()));
    }

    let mut contents = String::new();
    file.take(VERSION_FILE_LIMIT + 1)
        .read_to_string(&mut contents)?;

    if contents.len() as u64 > VERSION_FILE_LIMIT {
        return Err(StorageError::VersionFileTooLarge {
            path: path.to_owned(),
            limit: VERSION_FILE_LIMIT,
        });
    }

    let version = contents
        .trim()
        .parse()
        .map_err(|source| StorageError::InvalidVersion {
            path: path.to_owned(),
            source,
        })?;

    Ok(Some(version))
}

#[cfg(unix)]
fn open_regular_file(path: &Path) -> Result<File, StorageError> {
    use rustix::fs::{Mode, OFlags, open};

    let descriptor = open(
        path,
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK,
        Mode::empty(),
    )
    .map_err(std::io::Error::from)?;

    Ok(File::from(descriptor))
}

#[cfg(not(unix))]
fn open_regular_file(path: &Path) -> Result<File, StorageError> {
    Ok(File::open(path)?)
}
