use std::ffi::OsString;
use std::path::Path;
use std::process::Command;

use crate::constants::BIN_DIRECTORY;

use super::constants::{LEGACY_MAVEN_HOME_ENV, MAVEN_HOME_ENV};
use super::{Launcher, LauncherError, MavenExitCode};

pub(crate) fn run(
    home: &Path,
    directory: &Path,
    launcher: Launcher,
    arguments: &[OsString],
) -> Result<MavenExitCode, LauncherError> {
    let status = Command::new(home.join(BIN_DIRECTORY).join(launcher.file_name()))
        .args(arguments)
        .current_dir(directory)
        .env(MAVEN_HOME_ENV, home)
        .env(LEGACY_MAVEN_HOME_ENV, home)
        .status()
        .map_err(LauncherError::Spawn)?;

    Ok(status.into())
}
