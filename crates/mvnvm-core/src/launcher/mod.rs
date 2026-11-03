mod constants;
mod error;
mod kind;
mod process;
mod scripts;

pub use error::LauncherError;
pub use kind::Launcher;
pub(crate) use kind::maven_executable;
pub(crate) use process::run;
pub(crate) use scripts::{alias_install_command, install_alias, install_launchers};

mod maven_exit_code;
pub use maven_exit_code::MavenExitCode;
