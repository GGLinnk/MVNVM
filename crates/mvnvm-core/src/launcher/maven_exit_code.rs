use std::process::ExitStatus;

use super::constants::UNKNOWN_EXIT_CODE;

/// Preserves Maven's native exit code, including Windows values above 255.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MavenExitCode(i32);

impl MavenExitCode {
    /// Return the value to pass to the application's exit boundary.
    pub fn value(self) -> i32 {
        self.0
    }
}

impl From<ExitStatus> for MavenExitCode {
    fn from(status: ExitStatus) -> Self {
        #[cfg(unix)]
        {
            use std::os::unix::process::ExitStatusExt;

            use super::constants::SIGNAL_EXIT_OFFSET;

            Self(status.code().unwrap_or_else(|| {
                SIGNAL_EXIT_OFFSET + status.signal().unwrap_or(UNKNOWN_EXIT_CODE)
            }))
        }

        #[cfg(not(unix))]
        {
            Self(status.code().unwrap_or(UNKNOWN_EXIT_CODE))
        }
    }
}
