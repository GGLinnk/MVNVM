use std::{env, path::Path};

use anyhow::{Context, Result};
use mvnvm_core::Manager;

pub(super) fn init(manager: &Manager) -> Result<()> {
    let executable = env::current_exe().context("Cannot locate the MVNVM executable")?;

    manager.init(&executable)?;

    println!(
        "Add this directory to your user PATH:\n{}",
        manager.storage().bin_dir().display()
    );
    println!(
        "Keep the mvnvm executable at {} (rerun init and alias if moved).",
        executable.display()
    );
    #[cfg(unix)]
    println!(
        "Install the mm shortcut: {}",
        manager.alias_install_command()?
    );

    #[cfg(windows)]
    println!(
        "Install the mm shortcut (PowerShell): {}",
        manager.alias_install_command()?
    );

    Ok(())
}

pub(super) fn alias(manager: &Manager) -> Result<()> {
    let executable = env::current_exe().context("Cannot locate the MVNVM executable")?;

    manager.install_alias(&executable)?;

    println!(
        "Installed mm in {}. Add this directory to your user PATH.",
        manager.storage().bin_dir().display()
    );

    Ok(())
}

pub(super) fn doctor(manager: &Manager, directory: &Path) {
    println!("Storage: {}", manager.storage().root().display());
    println!("Shims: {}", manager.storage().bin_dir().display());

    match manager.effective_version(directory) {
        Ok(version) => println!("Effective Maven: {version}"),
        Err(error) => println!("Selection: {error}"),
    }

    let shim_directory = manager.storage().bin_dir();
    let found = env::var_os("PATH")
        .is_some_and(|paths| env::split_paths(&paths).any(|path| path == shim_directory));

    println!("Shims on PATH: {found}");
    println!("Java: install a JDK compatible with the selected Maven version");
}
