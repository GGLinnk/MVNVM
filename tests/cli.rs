use assert_cmd::Command;
use predicates::prelude::*;
use std::{fs, path::Path};

fn cli(home: &Path, cwd: &Path) -> Command {
    let mut c = Command::new(assert_cmd::cargo::cargo_bin!("mvnvm"));
    c.arg("--home").arg(home).current_dir(cwd);
    c
}
fn fixture(home: &Path, version: &str) {
    let bin = home.join("versions").join(version).join("bin");
    fs::create_dir_all(&bin).unwrap();
    fs::write(
        bin.join("mvn"),
        "#!/bin/sh\nprintf '%s\\n' \"$MAVEN_HOME\" \"$@\"\nexit 7\n",
    )
    .unwrap();
    fs::write(
        bin.join("mvn.cmd"),
        "@echo off\r\necho %MAVEN_HOME%\r\nexit /b 7\r\n",
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(bin.join("mvn"), fs::Permissions::from_mode(0o755)).unwrap();
    }
}
#[test]
fn select_pin_and_uninstall() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let project = dir.path().join("project");
    fs::create_dir_all(project.join("nested")).unwrap();
    fixture(&home, "3.9.9");
    fixture(&home, "3.9.8");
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
}
#[test]
fn malformed_pin_does_not_fall_back() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    fixture(&home, "3.9.9");
    cli(&home, dir.path())
        .args(["use", "3.9.9"])
        .assert()
        .success();
    fs::write(dir.path().join(".maven-version"), "../../escape").unwrap();
    cli(&home, dir.path())
        .arg("current")
        .assert()
        .failure()
        .stderr(predicate::str::contains("Invalid pin"));
}
#[test]
fn forwards_maven_exit_code() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home with spaces");
    fixture(&home, "3.9.9");
    cli(&home, dir.path())
        .args(["use", "3.9.9"])
        .assert()
        .success();
    cli(&home, dir.path())
        .args(["exec", "--", "-Dmessage=hello world", "verify"])
        .assert()
        .code(7)
        .stdout(predicate::str::contains("3.9.9"));
}
#[test]
fn invalid_version_cannot_mutate_storage() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    for action in ["download", "install", "use", "pin", "uninstall"] {
        cli(&home, dir.path())
            .args([action, "../escape"])
            .assert()
            .failure();
    }
    assert!(!home.exists());
}
#[cfg(unix)]
#[test]
fn generated_shim_works_with_spaces_and_quotes() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home's space");
    fixture(&home, "3.9.9");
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
}
