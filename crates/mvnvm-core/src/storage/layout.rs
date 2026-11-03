use std::{
    fs::{self, File, OpenOptions, TryLockError},
    io::Write,
    path::{Path, PathBuf},
};

use crate::{Launcher, MavenVersion, constants::BIN_DIRECTORY};

use super::constants::{
    DEFAULT_FILE, DOWNLOADS_DIRECTORY, LOCKS_DIRECTORY, MUTATION_LOCK_FILE, PIN_FILE,
    VERSIONS_DIRECTORY,
};
use super::version_file::read_version_file;
use super::{LockMode, StorageError};

/// Owns the root of one user-level Maven installation store.
pub struct Storage {
    root: PathBuf,
}

impl Storage {
    pub fn new(root: PathBuf) -> Result<Self, StorageError> {
        if !root.is_absolute() {
            return Err(StorageError::RelativeRoot(root));
        }

        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn bin_dir(&self) -> PathBuf {
        self.root.join(BIN_DIRECTORY)
    }

    pub(crate) fn downloads_dir(&self) -> PathBuf {
        self.root.join(DOWNLOADS_DIRECTORY)
    }

    pub(crate) fn versions_dir(&self) -> PathBuf {
        self.root.join(VERSIONS_DIRECTORY)
    }

    pub(crate) fn install_path(&self, version: &MavenVersion) -> PathBuf {
        self.versions_dir().join(version.as_str())
    }

    pub(crate) fn installed(&self, version: &MavenVersion) -> Result<bool, StorageError> {
        let launcher = self
            .install_path(version)
            .join(BIN_DIRECTORY)
            .join(Launcher::Maven.file_name());

        match fs::metadata(launcher) {
            Ok(metadata) => Ok(metadata.is_file()),
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                ) =>
            {
                Ok(false)
            }
            Err(error) => Err(error.into()),
        }
    }

    pub(crate) fn default_version(&self) -> Result<Option<MavenVersion>, StorageError> {
        read_version_file(&self.root.join(DEFAULT_FILE))
    }

    pub(crate) fn project_version(
        &self,
        directory: &Path,
    ) -> Result<Option<MavenVersion>, StorageError> {
        for ancestor in directory.ancestors() {
            if let Some(version) = read_version_file(&ancestor.join(PIN_FILE))? {
                return Ok(Some(version));
            }
        }

        Ok(None)
    }

    pub(crate) fn select(&self, version: &MavenVersion) -> Result<(), StorageError> {
        self.write_version(&self.root.join(DEFAULT_FILE), version)
    }

    pub(crate) fn pin(&self, directory: &Path, version: &MavenVersion) -> Result<(), StorageError> {
        self.write_version(&directory.join(PIN_FILE), version)
    }

    pub(crate) fn mutation_lease(&self, mode: LockMode) -> Result<File, StorageError> {
        fs::create_dir_all(&self.root)?;
        let file = open_lock_file(&self.root.join(MUTATION_LOCK_FILE))?;

        match lock(&file, mode) {
            Ok(()) => Ok(file),
            Err(TryLockError::WouldBlock) => Err(StorageError::MutationLocked),
            Err(TryLockError::Error(error)) => Err(error.into()),
        }
    }

    pub(crate) fn version_lease(
        &self,
        version: &MavenVersion,
        mode: LockMode,
    ) -> Result<File, StorageError> {
        let directory = self.root.join(LOCKS_DIRECTORY);
        fs::create_dir_all(&directory)?;
        let file = open_lock_file(&directory.join(format!("{version}.lock")))?;

        match lock(&file, mode) {
            Ok(()) => Ok(file),
            Err(TryLockError::WouldBlock) => Err(StorageError::VersionLocked),
            Err(TryLockError::Error(error)) => Err(error.into()),
        }
    }

    pub(crate) fn save(&self, path: &Path, content: &[u8]) -> Result<(), StorageError> {
        let parent = path
            .parent()
            .ok_or_else(|| StorageError::MissingParent(path.to_owned()))?;
        let mut temporary = tempfile::NamedTempFile::new_in(parent)?;

        temporary.write_all(content)?;
        temporary.as_file().sync_all()?;
        temporary.persist(path).map_err(|error| error.error)?;

        Ok(())
    }

    fn write_version(&self, path: &Path, version: &MavenVersion) -> Result<(), StorageError> {
        self.save(path, format!("{version}\n").as_bytes())
    }
}

fn open_lock_file(path: &Path) -> Result<File, StorageError> {
    Ok(OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(path)?)
}

fn lock(file: &File, mode: LockMode) -> Result<(), TryLockError> {
    match mode {
        LockMode::Shared => file.try_lock_shared(),
        LockMode::Exclusive => file.try_lock(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lock_blocks_parallel_mutations_and_releases_on_drop() -> Result<(), StorageError> {
        let directory = tempfile::tempdir()?;
        let storage = Storage::new(directory.path().to_owned())?;
        let first = storage.mutation_lease(LockMode::Exclusive)?;

        assert!(matches!(
            storage.mutation_lease(LockMode::Exclusive),
            Err(StorageError::MutationLocked)
        ));
        assert!(matches!(
            storage.mutation_lease(LockMode::Shared),
            Err(StorageError::MutationLocked)
        ));

        drop(first);

        let _shared = storage.mutation_lease(LockMode::Shared)?;
        let _concurrent_reader = storage.mutation_lease(LockMode::Shared)?;

        assert!(matches!(
            storage.mutation_lease(LockMode::Exclusive),
            Err(StorageError::MutationLocked)
        ));

        Ok(())
    }
}
