use std::ffi::OsString;

use clap::Subcommand;
use mvnvm_core::{MavenVersion, VersionRequest};

#[derive(Subcommand)]
pub(crate) enum Command {
    /// List installed versions, or official releases with --remote.
    List {
        #[arg(long, env = "MVNVM_REMOTE")]
        remote: bool,
    },

    /// Download an official Maven binary ZIP and verify its SHA-512.
    Download {
        #[arg(env = "MVNVM_VERSION")]
        version: VersionRequest,
    },

    /// Download, verify and install Maven; latest selects the newest stable release.
    Install {
        #[arg(env = "MVNVM_VERSION")]
        version: VersionRequest,
    },

    /// Select the default version, or the current project's .maven-version.
    Use {
        #[arg(env = "MVNVM_VERSION")]
        version: Option<MavenVersion>,
    },

    /// Pin an installed version to .maven-version in the current directory.
    Pin {
        #[arg(env = "MVNVM_VERSION")]
        version: MavenVersion,
    },

    /// Show the effective version; a project pin takes priority.
    Current,

    /// Remove an installed version; active and default versions are protected.
    Uninstall {
        #[arg(env = "MVNVM_VERSION")]
        version: MavenVersion,
    },

    /// Execute Maven using the effective version without configuring PATH.
    Exec {
        /// Use the Maven debug launcher.
        #[arg(long, env = "MVNVM_DEBUG_LAUNCHER")]
        debug_launcher: bool,

        // Maven owns these arguments, so MVNVM must not bind an environment value.
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<OsString>,
    },

    /// Create mvn/mvnDebug launchers and print the directory to add to PATH.
    Init,

    /// Install the mm shortcut alongside the Maven launchers.
    Alias,

    /// Print storage and PATH information.
    Doctor,
}
