// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]

use std::path::Path;

use super::*;

const FOLDER: &str = "/tmp/.mount_office";

fn shell(script: &str) -> Command {
    let mut command = Command::new("sh");
    command.args(["-c", script]);
    command
}

/// A launcher that writes its environment to a file, as it would get it from
/// an app inside the `AppImage`.
fn launcher_in_the_app_image(seen: &Path) -> Command {
    let mut launcher = shell(&format!(
        "echo \"lib=[$LD_LIBRARY_PATH] theme=[$GTK_THEME] own=[$OWN_VALUE] folder=[$PWD]\" > '{}'",
        seen.display()
    ));
    launcher.envs(environment_in_the_app_image());
    launcher
}

fn environment_in_the_app_image() -> Vec<(OsString, OsString)> {
    [
        ("LD_LIBRARY_PATH", format!("{FOLDER}/usr/lib/:/opt/ana/lib")),
        ("GTK_THEME", "Adwaita:light".to_owned()),
        ("OWN_VALUE", "of the person".to_owned()),
    ]
    .map(|(name, value)| (name.into(), value.into()))
    .to_vec()
}

fn changes() -> Vec<(OsString, Option<OsString>)> {
    AppImage::at(FOLDER)
        .expect("an absolute folder")
        .changes_for_outside(environment_in_the_app_image())
}

#[test]
fn a_launcher_gets_the_environment_of_the_person() {
    let folder = tempfile::tempdir().expect("folder");
    let seen = folder.path().join("seen");

    open_from_app_image(vec![launcher_in_the_app_image(&seen)], &changes()).expect("opened");

    // The shell names its folder by the real path.
    let home = std::env::home_dir().expect("home folder");
    let home = home.canonicalize().expect("real home folder");
    assert_eq!(
        std::fs::read_to_string(seen).expect("the launcher ran"),
        format!(
            "lib=[/opt/ana/lib] theme=[] own=[of the person] folder=[{}]\n",
            home.display()
        )
    );
}

#[test]
fn the_next_launcher_opens_what_the_first_one_could_not() {
    let folder = tempfile::tempdir().expect("folder");
    let seen = folder.path().join("seen");
    let launchers = vec![
        Command::new("office-harness-no-such-launcher"),
        shell("exit 3"),
        launcher_in_the_app_image(&seen),
    ];

    open_from_app_image(launchers, &changes()).expect("opened");

    assert!(seen.exists());
}

#[test]
fn a_launcher_that_ends_with_an_error_soon_is_a_failure() {
    let late_failure = shell("sleep 0.6; exit 127");
    let missing = Command::new("office-harness-no-such-launcher");

    let error = open_from_app_image(vec![late_failure, missing], &[]).expect_err("nothing opened");

    assert!(error.to_string().contains("sh failed with"), "{error}");
}

#[test]
fn a_launcher_that_keeps_running_has_opened() {
    open_from_app_image(vec![shell("sleep 3; exit 1")], &[]).expect("handed over");
}

#[test]
fn a_system_without_a_launcher_says_so() {
    let missing = Command::new("office-harness-no-such-launcher");
    let error = open_from_app_image(vec![missing], &[]).expect_err("nothing opened");
    assert!(error.to_string().contains("no program"), "{error}");
}
