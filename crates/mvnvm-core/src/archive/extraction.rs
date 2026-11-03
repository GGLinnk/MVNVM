use std::{
    collections::HashSet,
    fs::{self, File, OpenOptions},
    io::{self, Read},
    path::Path,
};

use zip::ZipArchive;

use crate::MavenVersion;
use crate::constants::{BIN_DIRECTORY, DISTRIBUTION_PREFIX};

use super::{
    ArchiveError,
    constants::{MAX_ENTRY_COUNT, MAX_EXTRACTED_BYTES, REQUIRED_LAUNCHERS},
    path_validation::{validate_name, validate_root},
    permissions::{mark_launchers_executable, normalize_file},
};

/// Validate a Maven ZIP and extract it into an isolated staging directory.
///
/// The caller owns the staging directory and removes it if extraction fails.
///
/// # Errors
/// Returns an error for unsafe paths, invalid metadata, oversized contents, or I/O failures.
pub fn extract(
    archive: &Path,
    destination: &Path,
    version: &MavenVersion,
) -> Result<(), ArchiveError> {
    let mut archive = ZipArchive::new(File::open(archive)?)?;
    let prefix = format!("{DISTRIBUTION_PREFIX}{version}");

    validate_entries(&mut archive, &prefix)?;
    extract_entries(&mut archive, destination)?;
    prepare_launchers(&destination.join(prefix))
}

fn validate_entries(archive: &mut ZipArchive<File>, prefix: &str) -> Result<(), ArchiveError> {
    if archive.len() > MAX_ENTRY_COUNT {
        return Err(ArchiveError::TooManyEntries);
    }

    let mut declared_bytes = 0_u64;
    let mut names = HashSet::new();

    for index in 0..archive.len() {
        let entry = archive.by_index(index)?;
        let name = entry.name()?;

        validate_name(&name)?;

        let path = entry
            .enclosed_name()
            .ok_or_else(|| ArchiveError::UnsafePath(name.to_string()))?;

        validate_root(&path, prefix)?;

        if entry.is_symlink() {
            return Err(ArchiveError::SymbolicLink);
        }

        if !names.insert(name.trim_end_matches('/').to_ascii_lowercase()) {
            return Err(ArchiveError::DuplicatePath(name.into_owned()));
        }

        declared_bytes = declared_bytes
            .checked_add(entry.size())
            .filter(|size| *size <= MAX_EXTRACTED_BYTES)
            .ok_or(ArchiveError::SizeLimit)?;
    }

    Ok(())
}

fn extract_entries(archive: &mut ZipArchive<File>, destination: &Path) -> Result<(), ArchiveError> {
    let mut extracted_bytes = 0_u64;

    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        let relative_path = entry
            .enclosed_name()
            .ok_or_else(|| ArchiveError::UnsafePath(String::from("Entry has no enclosed path")))?;
        let path = destination.join(relative_path);

        if entry.is_dir() {
            fs::create_dir_all(path)?;
            continue;
        }

        let expected_bytes = entry.size();
        let remaining_bytes = MAX_EXTRACTED_BYTES
            .checked_sub(extracted_bytes)
            .ok_or(ArchiveError::SizeLimit)?;

        extracted_bytes += extract_file(&mut entry, &path, expected_bytes, remaining_bytes)?;
    }

    Ok(())
}

fn extract_file(
    reader: &mut impl Read,
    destination: &Path,
    expected_bytes: u64,
    remaining_bytes: u64,
) -> Result<u64, ArchiveError> {
    let parent = destination
        .parent()
        .ok_or_else(|| ArchiveError::UnsafePath(destination.display().to_string()))?;

    fs::create_dir_all(parent)?;

    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination)?;

    // One extra byte reveals a forged size without decompressing an entire bomb.
    let read_limit = remaining_bytes.min(expected_bytes) + 1;
    let copied_bytes = io::copy(&mut reader.take(read_limit), &mut output)?;

    if copied_bytes > remaining_bytes || copied_bytes != expected_bytes {
        return Err(ArchiveError::SizeMismatch);
    }

    normalize_file(destination)?;

    Ok(copied_bytes)
}

fn prepare_launchers(distribution: &Path) -> Result<(), ArchiveError> {
    let bin_directory = distribution.join(BIN_DIRECTORY);

    if !REQUIRED_LAUNCHERS
        .iter()
        .all(|launcher| bin_directory.join(launcher).is_file())
    {
        return Err(ArchiveError::MissingLaunchers);
    }

    mark_launchers_executable(&bin_directory)
}

#[cfg(test)]
mod tests {
    use std::{error::Error, io::Write, path::PathBuf};

    use zip::write::SimpleFileOptions;

    use super::*;
    use crate::archive::constants::{
        TEST_PREFIX, TEST_UNSAFE_FILE_MODE, TEST_VERSION, ZIP_CENTRAL_HEADER_LENGTH,
        ZIP_CENTRAL_SIGNATURE, ZIP_EXTERNAL_ATTRIBUTES_OFFSET, ZIP_HOST_SYSTEM_OFFSET,
        ZIP_INTEGER_WIDTH, ZIP_UNCOMPRESSED_SIZE_OFFSET, ZIP_UNIX_HOST_SYSTEM, ZIP_UNIX_MODE_SHIFT,
    };

    type TestResult<T = ()> = Result<T, Box<dyn Error>>;

    fn fixture(entries: &[(&str, &[u8])]) -> TestResult<(tempfile::TempDir, PathBuf)> {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("archive.zip");
        let mut writer = zip::ZipWriter::new(File::create(&path)?);
        let options =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

        for (name, bytes) in entries {
            writer.start_file(*name, options)?;
            writer.write_all(bytes)?;
        }

        writer.finish()?;

        let mut bytes = fs::read(&path)?;

        // Set untrusted Unix attributes directly because writers may strip them.
        for index in 0..bytes.len().saturating_sub(ZIP_CENTRAL_HEADER_LENGTH) {
            if &bytes[index..index + ZIP_CENTRAL_SIGNATURE.len()] == ZIP_CENTRAL_SIGNATURE {
                bytes[index + ZIP_HOST_SYSTEM_OFFSET] = ZIP_UNIX_HOST_SYSTEM;

                let offset = index + ZIP_EXTERNAL_ATTRIBUTES_OFFSET;
                let attributes = TEST_UNSAFE_FILE_MODE << ZIP_UNIX_MODE_SHIFT;

                bytes[offset..offset + ZIP_INTEGER_WIDTH]
                    .copy_from_slice(&attributes.to_le_bytes());
            }
        }

        fs::write(&path, bytes)?;

        Ok((directory, path))
    }

    #[test]
    fn valid_archive_has_expected_launchers_and_safe_permissions() -> TestResult {
        let (directory, archive) = fixture(&[
            ("apache-maven-3.9.9/bin/mvn", b"#!/bin/sh\nexit 0\n"),
            ("apache-maven-3.9.9/bin/mvn.cmd", b"@echo off\r\n"),
            ("apache-maven-3.9.9/lib/example.jar", b"fixture"),
        ])?;
        let output = directory.path().join("out");

        extract(&archive, &output, &TEST_VERSION.parse()?)?;

        assert_eq!(
            fs::read(output.join(TEST_PREFIX).join("lib/example.jar"))?,
            b"fixture"
        );

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;

            use crate::archive::constants::{EXECUTABLE_MODE, FILE_MODE};

            for (file, expected) in [
                ("bin/mvn", EXECUTABLE_MODE),
                ("bin/mvn.cmd", FILE_MODE),
                ("lib/example.jar", FILE_MODE),
            ] {
                let permissions = fs::metadata(output.join(TEST_PREFIX).join(file))?.permissions();

                assert_eq!(permissions.mode() & 0o7777, expected);
            }
        }

        Ok(())
    }

    #[test]
    fn forged_decompressed_size_is_rejected_while_streaming() -> TestResult {
        let payload = vec![b'X'; 64 * 1024];
        let (directory, archive) = fixture(&[
            ("apache-maven-3.9.9/bin/mvn", &payload),
            ("apache-maven-3.9.9/bin/mvn.cmd", b"@echo off"),
        ])?;
        let mut bytes = fs::read(&archive)?;
        let central = bytes
            .windows(ZIP_CENTRAL_SIGNATURE.len())
            .position(|window| window == ZIP_CENTRAL_SIGNATURE)
            .ok_or("ZIP fixture has no central directory")?;
        let offset = central + ZIP_UNCOMPRESSED_SIZE_OFFSET;

        // Claim one byte while the deflate stream and CRC still describe 64 KiB.
        bytes[offset..offset + ZIP_INTEGER_WIDTH].copy_from_slice(&1_u32.to_le_bytes());
        fs::write(&archive, bytes)?;

        let output = directory.path().join("out");

        assert!(extract(&archive, &output, &TEST_VERSION.parse()?).is_err());

        if let Ok(metadata) = fs::metadata(output.join(TEST_PREFIX).join("bin/mvn")) {
            assert!(metadata.len() <= 2);
        }

        Ok(())
    }

    #[test]
    fn unsafe_paths_are_rejected_before_output_is_written() -> TestResult {
        for path in [
            "../outside",
            "/absolute",
            "apache-maven-3.9.9/../outside",
            "apache-maven-3.9.9/bin/../../outside",
            "apache-maven-3.9.9/./bin/mvn",
            "apache-maven-3.9.9//bin/mvn",
            "apache-maven-3.9.9/bin\\mvn",
            "apache-maven-3.9.9/bin/mvn:stream",
            "apache-maven-3.9.9/bin/NUL",
            "apache-maven-3.9.9/bin/COM1.txt",
            "apache-maven-3.9.9/bin/LPT9",
            "apache-maven-3.9.9/bin/CON.txt",
            "apache-maven-3.9.9/bin/mvn.",
            "apache-maven-3.9.9/bin/mvn ",
        ] {
            let (directory, archive) = fixture(&[(path, b"unsafe")])?;
            let output = directory.path().join("out");

            assert!(
                extract(&archive, &output, &TEST_VERSION.parse()?).is_err(),
                "accepted {path}"
            );
            assert!(!output.exists(), "wrote output before rejecting {path}");
            assert!(!directory.path().join("outside").exists());
        }

        Ok(())
    }

    #[test]
    fn case_collisions_are_rejected_before_extraction() -> TestResult {
        let (directory, archive) = fixture(&[
            ("apache-maven-3.9.9/bin/mvn", b"first"),
            ("apache-maven-3.9.9/bin/MVN", b"second"),
        ])?;
        let output = directory.path().join("out");

        assert!(extract(&archive, &output, &TEST_VERSION.parse()?).is_err());
        assert!(!output.exists());

        Ok(())
    }

    #[test]
    fn symbolic_links_are_rejected_before_extraction() -> TestResult {
        let directory = tempfile::tempdir()?;
        let archive = directory.path().join("symlink.zip");
        let mut writer = zip::ZipWriter::new(File::create(&archive)?);

        writer.add_symlink(
            "apache-maven-3.9.9/bin/mvn",
            "../../outside",
            SimpleFileOptions::default(),
        )?;
        writer.finish()?;

        let output = directory.path().join("out");

        assert!(extract(&archive, &output, &TEST_VERSION.parse()?).is_err());
        assert!(!output.exists());

        Ok(())
    }

    #[test]
    fn incomplete_distribution_is_rejected() -> TestResult {
        let (directory, archive) = fixture(&[("apache-maven-3.9.9/bin/mvn", b"script")])?;

        assert!(matches!(
            extract(
                &archive,
                &directory.path().join("out"),
                &TEST_VERSION.parse()?
            ),
            Err(ArchiveError::MissingLaunchers)
        ));

        Ok(())
    }
}
