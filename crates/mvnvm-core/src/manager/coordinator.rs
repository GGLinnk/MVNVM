use std::{
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
};

use crate::constants::DISTRIBUTION_PREFIX;
use crate::storage::LockMode;
use crate::{DistributionClient, Launcher, MavenExitCode, MavenVersion, Storage};

use super::{InstallStatus, ManagerError};

/// Coordinates installation and selection while protecting running versions.
pub struct Manager {
    storage: Storage,
}

impl Manager {
    pub fn new(storage: Storage) -> Self {
        Self { storage }
    }

    pub fn storage(&self) -> &Storage {
        &self.storage
    }

    pub fn installed_versions(&self) -> Result<Vec<MavenVersion>, ManagerError> {
        let entries = match fs::read_dir(self.storage.versions_dir()) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error.into()),
        };

        let mut versions = Vec::new();

        for entry in entries {
            let name = entry?.file_name();
            let Some(name) = name.to_str() else { continue };
            let Ok(version) = name.parse() else { continue };

            if self.storage.installed(&version)? {
                versions.push(version);
            }
        }

        versions.sort();

        Ok(versions)
    }

    pub fn default_version(&self) -> Result<Option<MavenVersion>, ManagerError> {
        Ok(self.storage.default_version()?)
    }

    pub fn effective_version(&self, directory: &Path) -> Result<MavenVersion, ManagerError> {
        let version = match self.storage.project_version(directory)? {
            Some(version) => version,
            None => self.default_version()?.ok_or(ManagerError::NoSelection)?,
        };

        self.require_installed(&version)?;

        Ok(version)
    }

    pub fn download(
        &self,
        client: &DistributionClient,
        version: &MavenVersion,
    ) -> Result<PathBuf, ManagerError> {
        let _mutation = self.storage.mutation_lease(LockMode::Exclusive)?;

        Ok(client.download(version, &self.storage.downloads_dir())?)
    }

    pub fn install(
        &self,
        client: &DistributionClient,
        version: &MavenVersion,
    ) -> Result<InstallStatus, ManagerError> {
        let _mutation = self.storage.mutation_lease(LockMode::Exclusive)?;

        if self.storage.installed(version)? {
            return Ok(InstallStatus::AlreadyInstalled);
        }

        let target = self.storage.install_path(version);

        if target.exists() {
            return Err(ManagerError::IncompleteInstall(target));
        }

        let archive = client.download(version, &self.storage.downloads_dir())?;
        let versions = self.storage.versions_dir();
        fs::create_dir_all(&versions)?;

        let staging = tempfile::tempdir_in(&versions)?;
        crate::archive::extract(&archive, staging.path(), version)?;
        fs::rename(
            staging
                .path()
                .join(format!("{DISTRIBUTION_PREFIX}{version}")),
            target,
        )?;

        Ok(InstallStatus::Installed)
    }

    pub fn select(&self, version: &MavenVersion) -> Result<(), ManagerError> {
        let _mutation = self.storage.mutation_lease(LockMode::Exclusive)?;
        self.require_installed(version)?;
        self.storage.select(version)?;

        Ok(())
    }

    pub fn pin(&self, version: &MavenVersion, directory: &Path) -> Result<(), ManagerError> {
        let _mutation = self.storage.mutation_lease(LockMode::Exclusive)?;
        self.require_installed(version)?;
        self.storage.pin(directory, version)?;

        Ok(())
    }

    pub fn uninstall(&self, version: &MavenVersion) -> Result<(), ManagerError> {
        let _mutation = self.storage.mutation_lease(LockMode::Exclusive)?;
        self.require_installed(version)?;
        self.protect_default(version)?;

        let _runtime = self.storage.version_lease(version, LockMode::Exclusive)?;
        fs::remove_dir_all(self.storage.install_path(version))?;

        Ok(())
    }

    pub fn init(&self, executable: &Path) -> Result<(), ManagerError> {
        let _mutation = self.storage.mutation_lease(LockMode::Exclusive)?;
        crate::launcher::install_launchers(&self.storage, executable)?;

        Ok(())
    }

    pub fn install_alias(&self, executable: &Path) -> Result<(), ManagerError> {
        let _mutation = self.storage.mutation_lease(LockMode::Exclusive)?;
        crate::launcher::install_alias(&self.storage, executable)?;

        Ok(())
    }

    pub fn alias_install_command(&self) -> Result<String, ManagerError> {
        Ok(crate::launcher::alias_install_command(self.storage.root())?)
    }

    pub fn run(
        &self,
        arguments: &[OsString],
        launcher: Launcher,
        directory: &Path,
    ) -> Result<MavenExitCode, ManagerError> {
        let selection = self.storage.mutation_lease(LockMode::Shared)?;
        let version = self.effective_version(directory)?;
        let _runtime = self.storage.version_lease(&version, LockMode::Shared)?;
        drop(selection);

        Ok(crate::launcher::run(
            &self.storage.install_path(&version),
            directory,
            launcher,
            arguments,
        )?)
    }

    fn require_installed(&self, version: &MavenVersion) -> Result<(), ManagerError> {
        if !self.storage.installed(version)? {
            return Err(ManagerError::NotInstalled(version.clone()));
        }

        Ok(())
    }

    fn protect_default(&self, version: &MavenVersion) -> Result<(), ManagerError> {
        let Some(default) = self.default_version()? else {
            return Ok(());
        };
        if default.as_str().eq_ignore_ascii_case(version.as_str()) {
            return Err(ManagerError::SelectedDefault(version.clone()));
        }

        if !self.storage.installed(&default)? {
            return Ok(());
        }

        if fs::canonicalize(self.storage.install_path(&default))?
            == fs::canonicalize(self.storage.install_path(version))?
        {
            return Err(ManagerError::SelectedDefault(version.clone()));
        }

        Ok(())
    }
}
