use super::*;
use zip::write::SimpleFileOptions;

const VERSION: &str = "3.9.9";
const PREFIX: &str = "apache-maven-3.9.9";

fn fixture(entries: &[(&str, &[u8])]) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("archive.zip");
    let mut writer = zip::ZipWriter::new(File::create(&path).unwrap());
    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .unix_permissions(0o6777);
    for (name, bytes) in entries {
        writer.start_file(*name, options).unwrap();
        writer.write_all(bytes).unwrap();
    }
    writer.finish().unwrap();
    // Set the on-disk Unix mode directly: writer versions may strip special
    // bits. This exercises the reader against attacker-controlled attributes.
    let mut bytes = fs::read(&path).unwrap();
    for i in 0..bytes.len().saturating_sub(46) {
        if &bytes[i..i + 4] == b"PK\x01\x02" {
            bytes[i + 5] = 3; // Unix host system
            bytes[i + 38..i + 42].copy_from_slice(&(0o106777u32 << 16).to_le_bytes());
        }
    }
    fs::write(&path, bytes).unwrap();
    (dir, path)
}

#[test]
fn valid_archive_is_extracted_with_expected_launchers() {
    let (dir, path) = fixture(&[
        ("apache-maven-3.9.9/bin/mvn", b"#!/bin/sh\nexit 0\n"),
        ("apache-maven-3.9.9/bin/mvn.cmd", b"@echo off\r\n"),
        ("apache-maven-3.9.9/lib/example.jar", b"fixture"),
    ]);
    let output = dir.path().join("out");
    extract(&path, &output, VERSION).unwrap();
    assert_eq!(
        fs::read(output.join(PREFIX).join("lib/example.jar")).unwrap(),
        b"fixture"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for (file, expected) in [
            ("bin/mvn", 0o755),
            ("bin/mvn.cmd", 0o644),
            ("lib/example.jar", 0o644),
        ] {
            let mode = fs::metadata(output.join(PREFIX).join(file))
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(mode & 0o7777, expected, "unexpected permissions for {file}");
        }
    }
}

#[test]
fn forged_decompressed_size_is_rejected_while_streaming() {
    let payload = vec![b'X'; 64 * 1024];
    let (dir, path) = fixture(&[
        ("apache-maven-3.9.9/bin/mvn", &payload),
        ("apache-maven-3.9.9/bin/mvn.cmd", b"@echo off"),
    ]);
    let mut bytes = fs::read(&path).unwrap();
    let central = bytes.windows(4).position(|b| b == b"PK\x01\x02").unwrap();
    // The ZIP reader trusts this size, but the deflate stream and its CRC still
    // describe 64 KiB. Extraction must stop after the declared byte + one.
    bytes[central + 24..central + 28].copy_from_slice(&1u32.to_le_bytes());
    fs::write(&path, bytes).unwrap();
    let output = dir.path().join("out");
    assert!(extract(&path, &output, VERSION).is_err());
    if let Ok(metadata) = fs::metadata(output.join(PREFIX).join("bin/mvn")) {
        assert!(metadata.len() <= 2);
    }
}

#[test]
fn paths_cannot_escape_the_expected_root_or_use_windows_aliases() {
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
        let (dir, archive) = fixture(&[(path, b"unsafe")]);
        let output = dir.path().join("out");
        assert!(
            extract(&archive, &output, VERSION).is_err(),
            "accepted {path}"
        );
        assert!(!output.exists(), "wrote output before rejecting {path}");
        assert!(!dir.path().join("outside").exists());
    }
}

#[test]
fn case_insensitive_duplicate_paths_are_rejected_before_extraction() {
    let (dir, archive) = fixture(&[
        ("apache-maven-3.9.9/bin/mvn", b"first"),
        ("apache-maven-3.9.9/bin/MVN", b"second"),
    ]);
    let output = dir.path().join("out");
    assert!(extract(&archive, &output, VERSION).is_err());
    assert!(!output.exists());
}

#[test]
fn symbolic_links_are_rejected_before_extraction() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("symlink.zip");
    let mut writer = zip::ZipWriter::new(File::create(&path).unwrap());
    writer
        .add_symlink(
            "apache-maven-3.9.9/bin/mvn",
            "../../outside",
            SimpleFileOptions::default(),
        )
        .unwrap();
    writer.finish().unwrap();
    let output = dir.path().join("out");
    assert!(extract(&path, &output, VERSION).is_err());
    assert!(!output.exists());
}

#[test]
fn incomplete_distribution_is_not_accepted() {
    let (dir, archive) = fixture(&[("apache-maven-3.9.9/bin/mvn", b"script")]);
    assert!(extract(&archive, &dir.path().join("out"), VERSION).is_err());
}
