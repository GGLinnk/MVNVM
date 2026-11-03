use clap::Parser;

use super::Command;

/// Build and package workspace deliverables.
#[derive(Parser)]
#[command(name = "cargo xtask", version)]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub(crate) command: Command,
}
