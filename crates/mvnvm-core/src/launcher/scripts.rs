use std::fs;
use std::path::Path;

use crate::Storage;

use super::constants::ALIAS_LAUNCHER;
use super::{Launcher, LauncherError};

pub(crate) fn install_launchers(storage: &Storage, executable: &Path) -> Result<(), LauncherError> {
    fs::create_dir_all(storage.bin_dir())?;

    for launcher in [Launcher::Maven, Launcher::Debug] {
        let path = storage.bin_dir().join(launcher.file_name());
        let script = maven_script(executable, storage.root(), launcher)?;

        storage.save(&path, script.as_bytes())?;
        make_executable(&path)?;
    }

    Ok(())
}

pub(crate) fn install_alias(storage: &Storage, executable: &Path) -> Result<(), LauncherError> {
    fs::create_dir_all(storage.bin_dir())?;

    let path = storage.bin_dir().join(ALIAS_LAUNCHER);
    let script = alias_script(executable, storage.root())?;

    storage.save(&path, script.as_bytes())?;
    make_executable(&path)?;

    Ok(())
}

#[cfg(unix)]
pub(crate) fn alias_install_command(root: &Path) -> Result<String, LauncherError> {
    Ok(format!("mvnvm --home {} alias", shell_quote(root)?))
}

#[cfg(windows)]
pub(crate) fn alias_install_command(root: &Path) -> Result<String, LauncherError> {
    let quoted = batch_path(root)?.replace('\'', "''");

    Ok(format!("mvnvm --home '{quoted}' alias"))
}

#[cfg(unix)]
fn maven_script(
    executable: &Path,
    root: &Path,
    launcher: Launcher,
) -> Result<String, LauncherError> {
    let executable = shell_quote(executable)?;
    let root = shell_quote(root)?;
    let option = launcher.command_option();

    Ok(format!(
        "#!/bin/sh\nexec {executable} --home {root} exec {option}-- \"$@\"\n"
    ))
}

#[cfg(windows)]
fn maven_script(
    executable: &Path,
    root: &Path,
    launcher: Launcher,
) -> Result<String, LauncherError> {
    let executable = batch_path(executable)?;
    let root = batch_path(root)?;
    let option = launcher.command_option();

    Ok(format!(
        "@echo off\r\n\"{executable}\" --home \"{root}\" exec {option}-- %*\r\n"
    ))
}

#[cfg(unix)]
fn alias_script(executable: &Path, root: &Path) -> Result<String, LauncherError> {
    let executable = shell_quote(executable)?;
    let root = shell_quote(root)?;

    Ok(format!(
        "#!/bin/sh\nexec {executable} --home {root} \"$@\"\n"
    ))
}

#[cfg(windows)]
fn alias_script(executable: &Path, root: &Path) -> Result<String, LauncherError> {
    let executable = batch_path(executable)?;
    let root = batch_path(root)?;

    Ok(format!(
        "@echo off\r\n\"{executable}\" --home \"{root}\" %*\r\n"
    ))
}

#[cfg(unix)]
fn shell_quote(path: &Path) -> Result<String, LauncherError> {
    let value = path.to_str().ok_or(LauncherError::NonUtf8Path)?;

    Ok(format!("'{}'", value.replace('\'', "'\\''")))
}

#[cfg(windows)]
fn batch_path(path: &Path) -> Result<&str, LauncherError> {
    let value = path.to_str().ok_or(LauncherError::NonUtf8Path)?;

    if value.contains(['%', '!', '\r', '\n', '"']) {
        return Err(LauncherError::UnsupportedBatchPath);
    }

    Ok(value)
}

#[cfg(unix)]
fn make_executable(path: &Path) -> Result<(), LauncherError> {
    use std::os::unix::fs::PermissionsExt;

    fs::set_permissions(
        path,
        fs::Permissions::from_mode(super::constants::EXECUTABLE_PERMISSIONS),
    )?;

    Ok(())
}

#[cfg(windows)]
fn make_executable(_path: &Path) -> Result<(), LauncherError> {
    Ok(())
}
