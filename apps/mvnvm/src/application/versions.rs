use std::path::Path;

use anyhow::Result;
use mvnvm_core::{DistributionClient, InstallStatus, Manager, MavenVersion, VersionRequest};

use super::environment::current_directory;

pub(super) fn list_remote() -> Result<()> {
    let client = DistributionClient::new()?;

    for version in client.releases()? {
        println!("{version}");
    }

    Ok(())
}

pub(super) fn list_installed(manager: &Manager) -> Result<()> {
    let versions = manager.installed_versions()?;

    if versions.is_empty() {
        println!("No Maven versions installed");

        return Ok(());
    }

    let default = manager.default_version()?;

    for version in versions {
        let marker = if default.as_ref() == Some(&version) {
            " (default)"
        } else {
            ""
        };

        println!("{version}{marker}");
    }

    Ok(())
}

pub(super) fn download(manager: &Manager, request: &VersionRequest) -> Result<()> {
    let client = DistributionClient::new()?;
    let version = client.resolve(request)?;
    let archive = manager.download(&client, &version)?;

    println!("{}", archive.display());

    Ok(())
}

pub(super) fn install(manager: &Manager, request: &VersionRequest) -> Result<()> {
    let client = DistributionClient::new()?;
    let version = client.resolve(request)?;

    match manager.install(&client, &version)? {
        InstallStatus::Installed => {
            println!("Installed Maven {version}. Select it with `mvnvm use {version}`");
        }
        InstallStatus::AlreadyInstalled => {
            println!("Maven {version} is already installed");
        }
    }

    Ok(())
}

pub(super) fn select(manager: &Manager, version: Option<MavenVersion>) -> Result<()> {
    let version = match version {
        Some(version) => version,
        None => manager.effective_version(&current_directory()?)?,
    };

    manager.select(&version)?;
    println!("Default Maven: {version}");

    Ok(())
}

pub(super) fn pin(manager: &Manager, version: &MavenVersion, directory: &Path) -> Result<()> {
    manager.pin(version, directory)?;
    println!("Pinned Maven {version}");

    Ok(())
}

pub(super) fn current(manager: &Manager, directory: &Path) -> Result<()> {
    let version = manager.effective_version(directory)?;

    println!("{version}");

    Ok(())
}

pub(super) fn uninstall(manager: &Manager, version: &MavenVersion) -> Result<()> {
    manager.uninstall(version)?;
    println!("Uninstalled Maven {version}; cached download retained");

    Ok(())
}
