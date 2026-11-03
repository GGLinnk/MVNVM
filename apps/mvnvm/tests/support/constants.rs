pub(super) const FIXTURE_VERSION_DIRECTORY: &str = "versions";
pub(super) const UNIX_LAUNCHER: &str = "#!/bin/sh\nprintf '%s\\n' \"$MAVEN_HOME\" \"$@\"\nexit 7\n";
pub(super) const WINDOWS_LAUNCHER: &str = "@echo off\r\necho %MAVEN_HOME%\r\nexit /b 7\r\n";

#[cfg(unix)]
pub(super) const EXECUTABLE_MODE: u32 = 0o755;
