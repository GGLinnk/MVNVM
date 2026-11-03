use std::fs;

use predicates::prelude::*;

use crate::support::{TestResult, cli};

#[test]
fn oversized_pin_is_rejected() -> TestResult {
    let dir = tempfile::tempdir()?;

    fs::write(dir.path().join(".maven-version"), "3.9.9".repeat(1000))?;

    cli(&dir.path().join("home"), dir.path())
        .arg("current")
        .timeout(std::time::Duration::from_secs(3))
        .assert()
        .failure()
        .stderr(predicate::str::contains("exceeds 128 bytes"));

    Ok(())
}

#[cfg(unix)]
#[test]
fn special_file_pins_are_rejected_without_blocking() -> TestResult {
    let dir = tempfile::tempdir()?;
    let pin = dir.path().join(".maven-version");
    std::os::unix::fs::symlink("/dev/zero", &pin)?;

    cli(&dir.path().join("home"), dir.path())
        .arg("current")
        .timeout(std::time::Duration::from_secs(3))
        .assert()
        .failure()
        .stderr(predicate::str::contains("regular file"));

    fs::remove_file(&pin)?;

    assert!(
        std::process::Command::new("mkfifo")
            .arg(&pin)
            .status()?
            .success()
    );

    cli(&dir.path().join("home"), dir.path())
        .arg("current")
        .timeout(std::time::Duration::from_secs(3))
        .assert()
        .failure()
        .stderr(predicate::str::contains("regular file"));

    Ok(())
}

#[test]
fn clap_applies_environment_values_and_explicit_overrides() -> TestResult {
    use assert_cmd::Command;

    let directory = tempfile::tempdir()?;
    let environment_home = directory.path().join("environment");
    let explicit_home = directory.path().join("explicit");

    crate::support::fixture(&environment_home, "3.9.9")?;
    crate::support::fixture(&explicit_home, "3.9.8")?;

    Command::new(assert_cmd::cargo::cargo_bin!("mvnvm"))
        .current_dir(directory.path())
        .env("MVNVM_HOME", &environment_home)
        .env("MVNVM_VERSION", "3.9.9")
        .arg("use")
        .assert()
        .success();

    cli(&environment_home, directory.path())
        .arg("current")
        .assert()
        .success()
        .stdout("3.9.9\n");

    Command::new(assert_cmd::cargo::cargo_bin!("mvnvm"))
        .current_dir(directory.path())
        .env("MVNVM_HOME", &environment_home)
        .env("MVNVM_VERSION", "3.9.9")
        .arg("--home")
        .arg(&explicit_home)
        .args(["use", "3.9.8"])
        .assert()
        .success();

    cli(&explicit_home, directory.path())
        .arg("current")
        .assert()
        .success()
        .stdout("3.9.8\n");

    Ok(())
}
