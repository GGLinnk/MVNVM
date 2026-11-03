pub(super) const UNKNOWN_EXIT_CODE: i32 = 1;
pub(super) const DEBUG_COMMAND_OPTION: &str = "--debug-launcher ";
#[cfg(unix)]
pub(super) const MAVEN_LAUNCHER: &str = "mvn";
#[cfg(windows)]
pub(super) const MAVEN_LAUNCHER: &str = "mvn.cmd";
#[cfg(unix)]
pub(super) const DEBUG_LAUNCHER: &str = "mvnDebug";
#[cfg(windows)]
pub(super) const DEBUG_LAUNCHER: &str = "mvnDebug.cmd";
#[cfg(unix)]
pub(super) const ALIAS_LAUNCHER: &str = "mm";
#[cfg(windows)]
pub(super) const ALIAS_LAUNCHER: &str = "mm.cmd";
pub(super) const MAVEN_HOME_ENV: &str = "MAVEN_HOME";
pub(super) const LEGACY_MAVEN_HOME_ENV: &str = "M2_HOME";
#[cfg(unix)]
pub(super) const EXECUTABLE_PERMISSIONS: u32 = 0o755;
#[cfg(unix)]
pub(super) const SIGNAL_EXIT_OFFSET: i32 = 128;
