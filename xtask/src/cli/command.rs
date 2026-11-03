use clap::Subcommand;

use super::constants::DEFAULT_TAG;
use super::{ReleaseTag, TargetTriple};

#[derive(Subcommand)]
pub(crate) enum Command {
    /// Build a target and package its binary, documentation, and checksum.
    Package {
        #[arg(long, env = "MVNVM_PACKAGE_TARGET")]
        target: TargetTriple,

        #[arg(long, env = "MVNVM_PACKAGE_TAG", default_value = DEFAULT_TAG)]
        tag: ReleaseTag,
    },
}
