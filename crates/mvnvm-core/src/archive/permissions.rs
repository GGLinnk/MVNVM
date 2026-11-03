use std::path::Path;

use super::ArchiveError;

#[cfg(unix)]
use super::constants::{EXECUTABLE_LAUNCHERS, EXECUTABLE_MODE, FILE_MODE};

pub(super) fn normalize_file(path: &Path) -> Result<(), ArchiveError> {
    #[cfg(unix)]
    {
        use std::{fs, os::unix::fs::PermissionsExt};

        fs::set_permissions(path, fs::Permissions::from_mode(FILE_MODE))?;
    }

    #[cfg(not(unix))]
    let _ = path;

    Ok(())
}

pub(super) fn mark_launchers_executable(bin_directory: &Path) -> Result<(), ArchiveError> {
    #[cfg(unix)]
    {
        use std::{fs, os::unix::fs::PermissionsExt};

        for launcher in EXECUTABLE_LAUNCHERS {
            let path = bin_directory.join(launcher);

            if path.is_file() {
                fs::set_permissions(path, fs::Permissions::from_mode(EXECUTABLE_MODE))?;
            }
        }
    }

    #[cfg(not(unix))]
    let _ = bin_directory;

    Ok(())
}
