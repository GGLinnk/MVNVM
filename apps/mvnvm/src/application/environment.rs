use std::{env, path::PathBuf};

use anyhow::{Context, Result};

use crate::constants::DEFAULT_STORAGE_DIRECTORY;

pub(super) fn resolve_home(home: Option<PathBuf>) -> Result<PathBuf> {
    home.or_else(|| dirs::home_dir().map(|directory| directory.join(DEFAULT_STORAGE_DIRECTORY)))
        .context("Cannot find home directory; set MVNVM_HOME or pass --home")
}

pub(super) fn current_directory() -> Result<PathBuf> {
    env::current_dir().context("Cannot determine the current directory")
}

pub(super) fn current_executable() -> Result<PathBuf> {
    env::current_exe().context("Cannot locate the MVNVM executable")
}
