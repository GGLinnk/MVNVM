mod constants;
mod error;
mod kind;
mod maven_exit_code;
mod process;
mod scripts;

pub use error::LauncherError;
pub use kind::Launcher;
pub use maven_exit_code::MavenExitCode;
pub(crate) use process::run;
pub(crate) use scripts::{alias_install_command, install_alias, install_launchers};
