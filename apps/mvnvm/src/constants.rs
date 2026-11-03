pub(crate) const DEFAULT_STORAGE_DIRECTORY: &str = ".local/maven";
pub(crate) const SUCCESS_EXIT_CODE: i32 = 0;
pub(crate) const FAILURE_EXIT_CODE: i32 = 1;

#[cfg(unix)]
pub(crate) const ALIAS_INSTALL_LABEL: &str = "Install the mm shortcut";
#[cfg(windows)]
pub(crate) const ALIAS_INSTALL_LABEL: &str = "Install the mm shortcut (PowerShell)";
