use std::fs;

use predicates::prelude::*;

use crate::support::{TestResult, cli, fixture};

#[test]
fn stale_default_does_not_block_removing_another_version() -> TestResult {
    let directory = tempfile::tempdir()?;
    let home = directory.path().join("home");
    fixture(&home, "3.9.9")?;
    fs::write(home.join("default"), "3.9.8\n")?;

    cli(&home, directory.path())
        .args(["uninstall", "3.9.9"])
        .assert()
        .success();

    assert!(!home.join("versions/3.9.9").exists());
    assert_eq!(fs::read_to_string(home.join("default"))?, "3.9.8\n");

    Ok(())
}

#[test]
fn select_pin_and_uninstall() -> TestResult {
    let dir = tempfile::tempdir()?;
    let home = dir.path().join("home");
    let project = dir.path().join("project");

    fs::create_dir_all(project.join("nested"))?;
    fixture(&home, "3.9.9")?;
    fixture(&home, "3.9.8")?;

    cli(&home, dir.path())
        .args(["use", "3.9.9"])
        .assert()
        .success();

    cli(&home, dir.path())
        .arg("current")
        .assert()
        .success()
        .stdout("3.9.9\n");

    cli(&home, &project)
        .args(["pin", "3.9.8"])
        .assert()
        .success();

    cli(&home, &project.join("nested"))
        .arg("current")
        .assert()
        .success()
        .stdout("3.9.8\n");

    cli(&home, dir.path())
        .args(["uninstall", "3.9.9"])
        .assert()
        .failure();

    cli(&home, dir.path())
        .args(["uninstall", "3.9.8"])
        .assert()
        .success();

    cli(&home, &project)
        .arg("current")
        .assert()
        .failure()
        .stderr(predicate::str::contains("not installed"));

    Ok(())
}

#[test]
fn malformed_pin_does_not_fall_back() -> TestResult {
    let dir = tempfile::tempdir()?;
    let home = dir.path().join("home");
    fixture(&home, "3.9.9")?;

    cli(&home, dir.path())
        .args(["use", "3.9.9"])
        .assert()
        .success();

    fs::write(dir.path().join(".maven-version"), "../../escape")?;

    cli(&home, dir.path())
        .arg("current")
        .assert()
        .failure()
        .stderr(predicate::str::contains("Invalid pin"));

    Ok(())
}

#[test]
fn invalid_version_cannot_mutate_storage() -> TestResult {
    let dir = tempfile::tempdir()?;
    let home = dir.path().join("home");

    for action in ["download", "install", "use", "pin", "uninstall"] {
        cli(&home, dir.path())
            .args([action, "../escape"])
            .assert()
            .failure();
    }

    assert!(!home.exists());

    Ok(())
}

#[test]
fn active_version_allows_switching_but_cannot_be_removed() -> TestResult {
    let dir = tempfile::tempdir()?;
    let home = dir.path().join("home");
    fixture(&home, "3.9.9")?;
    fixture(&home, "3.9.8")?;

    cli(&home, dir.path())
        .args(["use", "3.9.9"])
        .assert()
        .success();

    fs::create_dir_all(home.join("locks"))?;

    let lease = fs::File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(home.join("locks/3.9.9.lock"))?;

    lease.lock_shared()?;

    cli(&home, dir.path())
        .args(["use", "3.9.8"])
        .assert()
        .success();

    cli(&home, dir.path())
        .args(["uninstall", "3.9.9"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("currently in use"));

    drop(lease);

    cli(&home, dir.path())
        .args(["uninstall", "3.9.9"])
        .assert()
        .success();

    Ok(())
}

#[test]
fn default_alias_cannot_be_removed() -> TestResult {
    let dir = tempfile::tempdir()?;
    let home = dir.path().join("home");
    fixture(&home, "4.0.0-rc-4")?;

    cli(&home, dir.path())
        .args(["use", "4.0.0-rc-4"])
        .assert()
        .success();

    for alias in ["4.0.0-RC-4", "4.0.0-rc-4."] {
        cli(&home, dir.path())
            .args(["uninstall", alias])
            .assert()
            .failure();
    }

    assert!(home.join("versions/4.0.0-rc-4/bin/mvn").exists());

    Ok(())
}
