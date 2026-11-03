use anyhow::Result;
use clap::Parser;
use mvnvm_core::{Launcher, Manager, Storage};

use crate::{
    cli::{Cli, Command},
    constants,
};

use super::{
    environment::{current_directory, resolve_home},
    setup, versions,
};

/// Converts parsed input into library operations and user-facing output.
pub(crate) fn run() -> Result<i32> {
    let Cli { home, command } = Cli::parse();
    let storage = Storage::new(resolve_home(home)?)?;
    let manager = Manager::new(storage);

    match command {
        Command::List { remote: true } => versions::list_remote()?,
        Command::List { remote: false } => versions::list_installed(&manager)?,
        Command::Download { version } => versions::download(&manager, &version)?,
        Command::Install { version } => versions::install(&manager, &version)?,
        Command::Use { version } => versions::select(&manager, version)?,
        Command::Pin { version } => versions::pin(&manager, &version, &current_directory()?)?,
        Command::Current => versions::current(&manager, &current_directory()?)?,
        Command::Uninstall { version } => versions::uninstall(&manager, &version)?,
        Command::Init => setup::init(&manager)?,
        Command::Alias => setup::alias(&manager)?,
        Command::Doctor => setup::doctor(&manager, &current_directory()?),
        Command::Exec {
            args,
            debug_launcher,
        } => {
            let launcher = if debug_launcher {
                Launcher::Debug
            } else {
                Launcher::Maven
            };

            return Ok(manager.run(&args, launcher, &current_directory()?)?.value());
        }
    }

    Ok(constants::SUCCESS_EXIT_CODE)
}
