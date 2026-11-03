use super::constants::{DEBUG_COMMAND_OPTION, DEBUG_LAUNCHER, MAVEN_LAUNCHER};

/// Selects the Maven launcher to execute.
#[derive(Clone, Copy, Debug)]
pub enum Launcher {
    Maven,
    Debug,
}

impl Launcher {
    pub(crate) fn file_name(self) -> &'static str {
        match self {
            Self::Maven => MAVEN_LAUNCHER,
            Self::Debug => DEBUG_LAUNCHER,
        }
    }

    pub(super) fn command_option(self) -> &'static str {
        match self {
            Self::Maven => "",
            Self::Debug => DEBUG_COMMAND_OPTION,
        }
    }
}

pub(crate) fn maven_executable() -> &'static str {
    Launcher::Maven.file_name()
}
