use std::{
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use serde_json::Value;

use crate::cli::TargetTriple;

use super::{
    constants::{CARGO_PROGRAM, PACKAGE_NAME},
    error::PackagingError,
};

pub(super) fn build(workspace: &Path, target: &TargetTriple) -> Result<PathBuf, PackagingError> {
    let output = Command::new(CARGO_PROGRAM)
        .current_dir(workspace)
        .args([
            "build",
            "--package",
            PACKAGE_NAME,
            "--release",
            "--locked",
            "--target",
            target.as_str(),
            "--message-format=json-render-diagnostics",
        ])
        .stderr(Stdio::inherit())
        .output()?;

    if !output.status.success() {
        return Err(PackagingError::BuildFailed);
    }

    for line in output
        .stdout
        .split(|byte| *byte == b'\n')
        .filter(|line| !line.is_empty())
    {
        let message: Value = serde_json::from_slice(line)?;

        if message["reason"] == "compiler-artifact"
            && message["target"]["name"] == PACKAGE_NAME
            && let Some(executable) = message["executable"].as_str()
        {
            return Ok(PathBuf::from(executable));
        }
    }

    Err(PackagingError::MissingExecutable)
}
