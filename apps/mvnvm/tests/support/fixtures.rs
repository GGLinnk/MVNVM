use std::{fs, path::Path};

use assert_cmd::Command;

use super::constants;

pub(crate) type TestResult = Result<(), Box<dyn std::error::Error>>;

pub(crate) fn cli(home: &Path, directory: &Path) -> Command {
    let mut command = Command::new(assert_cmd::cargo::cargo_bin!("mvnvm"));

    command
        .arg("--home")
        .arg(home)
        .current_dir(directory)
        .env_remove("MVNVM_HOME")
        .env_remove("MVNVM_VERSION")
        .env_remove("MVNVM_REMOTE")
        .env_remove("MVNVM_DEBUG_LAUNCHER");

    command
}

pub(crate) fn fixture(home: &Path, version: &str) -> std::io::Result<()> {
    let bin = home
        .join(constants::FIXTURE_VERSION_DIRECTORY)
        .join(version)
        .join("bin");

    fs::create_dir_all(&bin)?;
    fs::write(bin.join("mvn"), constants::UNIX_LAUNCHER)?;
    fs::write(bin.join("mvn.cmd"), constants::WINDOWS_LAUNCHER)?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        let permissions = fs::Permissions::from_mode(constants::EXECUTABLE_MODE);

        fs::set_permissions(bin.join("mvn"), permissions)?;
    }

    Ok(())
}
