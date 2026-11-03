#![forbid(unsafe_code)]

mod cli;
mod packaging;

use anyhow::Result;
use clap::Parser;

use cli::{Cli, Command};

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Package { target, tag } => {
            let archive = packaging::package(&target, &tag)?;

            println!("Created {}", archive.display());
        }
    }

    Ok(())
}
