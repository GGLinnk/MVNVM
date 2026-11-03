use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::cli::{ReleaseTag, TargetTriple};

use super::{
    archive::write_archive,
    build::build,
    checksum::write_checksum,
    constants::{OUTPUT_DIRECTORY, PACKAGE_NAME},
    error::PackagingError,
};

/// Build the requested target and write its release bundle and checksum.
pub(crate) fn package(target: &TargetTriple, tag: &ReleaseTag) -> Result<PathBuf, PackagingError> {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or(PackagingError::MissingWorkspace)?;
    let executable = build(workspace, target)?;
    let output = workspace.join(OUTPUT_DIRECTORY);
    let archive = output.join(format!("{PACKAGE_NAME}-{tag}-{target}.zip"));

    fs::create_dir_all(&output)?;
    write_archive(workspace, &executable, &archive)?;
    write_checksum(&archive)?;

    Ok(archive)
}
