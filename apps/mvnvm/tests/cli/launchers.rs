#[cfg(windows)]
use std::fs;

use predicates::prelude::*;

use crate::support::{TestResult, cli, fixture};
use assert_cmd::Command;

#[test]
fn forwards_maven_exit_code() -> TestResult {
    let dir = tempfile::tempdir()?;
    let home = dir.path().join("home with spaces");
    fixture(&home, "3.9.9")?;

    cli(&home, dir.path())
        .args(["use", "3.9.9"])
        .assert()
        .success();

    cli(&home, dir.path())
        .args(["exec", "--", "-Dmessage=hello world", "verify"])
        .assert()
        .code(7)
        .stdout(predicate::str::contains("3.9.9"));

    Ok(())
}

#[cfg(unix)]
#[test]
fn generated_shim_works_with_spaces_and_quotes() -> TestResult {
    let dir = tempfile::tempdir()?;
    let home = dir.path().join("home's space");
    fixture(&home, "3.9.9")?;

    cli(&home, dir.path())
        .args(["use", "3.9.9"])
        .assert()
        .success();

    cli(&home, dir.path()).arg("init").assert().success();

    Command::new(home.join("bin/mvn"))
        .current_dir(dir.path())
        .args(["-Dmessage=hello world", "verify"])
        .assert()
        .code(7)
        .stdout(predicate::str::contains("-Dmessage=hello world\nverify\n"));

    Ok(())
}

#[test]
fn shim_passes_options_to_maven() -> TestResult {
    let dir = tempfile::tempdir()?;
    let home = dir.path().join("home with spaces");
    fixture(&home, "3.9.9")?;
    #[cfg(windows)]
    fs::write(
        home.join("versions/3.9.9/bin/mvn.cmd"),
        "@echo off\r\necho %*\r\nexit /b 7\r\n",
    )?;

    cli(&home, dir.path())
        .args(["use", "3.9.9"])
        .assert()
        .success();

    cli(&home, dir.path()).arg("init").assert().success();
    let shim = home
        .join("bin")
        .join(if cfg!(windows) { "mvn.cmd" } else { "mvn" });

    Command::new(shim)
        .current_dir(dir.path())
        .args([
            "--help",
            "--home",
            "elsewhere",
            "--mvnvm-debug",
            "-Dvalue=a&b",
        ])
        .assert()
        .code(7)
        .stdout(
            predicate::str::contains("--help")
                .and(predicate::str::contains("--home"))
                .and(predicate::str::contains("--mvnvm-debug"))
                .and(predicate::str::contains("a&b")),
        );

    Ok(())
}

#[cfg(windows)]
#[test]
fn preserves_windows_exit_codes() -> TestResult {
    let dir = tempfile::tempdir()?;
    let home = dir.path().join("home");
    fixture(&home, "3.9.9")?;

    fs::write(
        home.join("versions/3.9.9/bin/mvn.cmd"),
        "@exit /b 12345\r\n",
    )?;

    cli(&home, dir.path())
        .args(["use", "3.9.9"])
        .assert()
        .success();

    cli(&home, dir.path())
        .args(["exec", "--", "-v"])
        .assert()
        .code(12345);

    Ok(())
}
