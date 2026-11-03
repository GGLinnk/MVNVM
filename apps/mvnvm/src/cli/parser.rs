use std::path::PathBuf;

use clap::Parser;

use super::Command;

/// Captures command-line input before the application constructs its domain values.
#[derive(Parser)]
#[command(
    version,
    args_override_self = true,
    about = "Maven Version Manager — user-space installs, no administrator required"
)]
pub(crate) struct Cli {
    /// Override ~/.local/maven.
    #[arg(long, global = true, env = "MVNVM_HOME")]
    pub(crate) home: Option<PathBuf>,

    #[command(subcommand)]
    pub(crate) command: Command,
}
