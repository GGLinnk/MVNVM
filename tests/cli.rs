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

#[test]
fn oversized_pin_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join(".maven-version"), "3.9.9".repeat(1000)).unwrap();
    cli(&dir.path().join("home"), dir.path())
        .arg("current")
        .timeout(std::time::Duration::from_secs(3))
        .assert()
        .failure()
        .stderr(predicate::str::contains("exceeds 128 bytes"));
}

#[cfg(unix)]
#[test]
fn special_file_pins_are_rejected_without_blocking() {
    let dir = tempfile::tempdir().unwrap();
    let pin = dir.path().join(".maven-version");
    std::os::unix::fs::symlink("/dev/zero", &pin).unwrap();
    cli(&dir.path().join("home"), dir.path())
        .arg("current")
        .timeout(std::time::Duration::from_secs(3))
        .assert()
        .failure()
        .stderr(predicate::str::contains("regular file"));
    fs::remove_file(&pin).unwrap();
    assert!(
        std::process::Command::new("mkfifo")
            .arg(&pin)
            .status()
            .unwrap()
            .success()
    );
    cli(&dir.path().join("home"), dir.path())
        .arg("current")
        .timeout(std::time::Duration::from_secs(3))
        .assert()
        .failure()
        .stderr(predicate::str::contains("regular file"));
}

#[test]
fn shim_passes_options_to_maven() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home with spaces");
    fixture(&home, "3.9.9");
    #[cfg(windows)]
    fs::write(
        home.join("versions/3.9.9/bin/mvn.cmd"),
        "@echo off\r\necho %*\r\nexit /b 7\r\n",
    )
    .unwrap();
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
}

#[test]
fn active_version_allows_switching_but_cannot_be_removed() {
    use fs2::FileExt;
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    fixture(&home, "3.9.9");
    fixture(&home, "3.9.8");
    cli(&home, dir.path())
        .args(["use", "3.9.9"])
        .assert()
        .success();
    fs::create_dir_all(home.join("locks")).unwrap();
    let lease = fs::File::create(home.join("locks/3.9.9.lock")).unwrap();
    FileExt::lock_shared(&lease).unwrap();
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
}

#[test]
fn default_alias_cannot_be_removed() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    fixture(&home, "4.0.0-rc-4");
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
}

#[cfg(windows)]
#[test]
fn preserves_windows_exit_codes() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    fixture(&home, "3.9.9");
    fs::write(
        home.join("versions/3.9.9/bin/mvn.cmd"),
        "@exit /b 12345\r\n",
    )
    .unwrap();
    cli(&home, dir.path())
        .args(["use", "3.9.9"])
        .assert()
        .success();
    cli(&home, dir.path())
        .args(["exec", "--", "-v"])
        .assert()
        .code(12345);
}

#[test]
fn init_suggests_alias_and_mm_forwards_arguments() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home with spaces");
    cli(&home, dir.path())
        .arg("init")
        .assert()
        .success()
        .stdout(
            predicate::str::contains("Install the mm shortcut")
                .and(predicate::str::contains("alias")),
        );
    let mm = home
        .join("bin")
        .join(if cfg!(windows) { "mm.cmd" } else { "mm" });
    assert!(!mm.exists(), "init should suggest the optional command");
    cli(&home, dir.path()).arg("alias").assert().success();
    Command::new(&mm)
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::starts_with("mvnvm "));
    fixture(&home, "3.9.9");
    Command::new(&mm)
        .arg("--home")
        .arg(&home)
        .args(["use", "3.9.9"])
        .current_dir(dir.path())
        .assert()
        .success();
    Command::new(&mm)
        .arg("current")
        .current_dir(dir.path())
        .assert()
        .success()
        .stdout("3.9.9\n");
}

#[test]
fn explicit_home_overrides_the_mm_default() {
    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("first");
    let second = dir.path().join("second");
    fixture(&first, "3.9.9");
    fixture(&second, "3.9.8");
    cli(&first, dir.path())
        .args(["use", "3.9.9"])
        .assert()
        .success();
    cli(&second, dir.path())
        .args(["use", "3.9.8"])
        .assert()
        .success();
    cli(&first, dir.path()).arg("alias").assert().success();
    let mm = first
        .join("bin")
        .join(if cfg!(windows) { "mm.cmd" } else { "mm" });
    Command::new(mm)
        .arg("--home")
        .arg(&second)
        .arg("current")
        .current_dir(dir.path())
        .assert()
        .success()
        .stdout("3.9.8\n");
}
