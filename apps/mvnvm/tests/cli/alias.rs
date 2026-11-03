use predicates::prelude::*;

use crate::support::{TestResult, cli, fixture};
use assert_cmd::Command;

#[test]
fn init_suggests_alias_and_mm_forwards_arguments() -> TestResult {
    let dir = tempfile::tempdir()?;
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
    fixture(&home, "3.9.9")?;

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

    Ok(())
}

#[test]
fn explicit_home_overrides_the_mm_default() -> TestResult {
    let dir = tempfile::tempdir()?;
    let first = dir.path().join("first");
    let second = dir.path().join("second");
    fixture(&first, "3.9.9")?;
    fixture(&second, "3.9.8")?;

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

    Ok(())
}
