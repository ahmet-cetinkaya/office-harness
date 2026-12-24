// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};

use super::*;

fn config_in(folder: &tempfile::TempDir) -> Config {
    Config::at(folder.path().join("office"))
}

fn mode_of(path: &Path) -> u32 {
    fs::metadata(path).map_or(0, |metadata| metadata.permissions().mode() & 0o777)
}

#[test]
fn an_empty_folder_gets_the_private_folder_and_those_of_the_sessions() {
    let folder = tempfile::tempdir().expect("folder");
    let config = config_in(&folder);

    prepare_folders(&config).expect("prepared");

    for path in [
        config.private_folder_path(),
        config.hooks_folder_path(),
        config.instructions_folder_path(),
        config.bin_folder_path(),
    ] {
        assert_eq!(mode_of(&path), 0o700, "{}", path.display());
    }
}

#[test]
fn a_second_start_keeps_what_the_private_folder_holds() {
    let folder = tempfile::tempdir().expect("folder");
    let config = config_in(&folder);
    prepare_folders(&config).expect("prepared");
    fs::write(config.token_path(), b"kept").expect("token");

    prepare_folders(&config).expect("prepared again");

    assert_eq!(fs::read(config.token_path()).expect("token"), b"kept");
}

#[test]
fn a_private_folder_that_is_a_link_is_refused() {
    let folder = tempfile::tempdir().expect("folder");
    let config = config_in(&folder);
    fs::create_dir_all(&config.data_folder).expect("data folder");
    let elsewhere = folder.path().join("elsewhere");
    fs::create_dir(&elsewhere).expect("target");
    fs::set_permissions(&elsewhere, fs::Permissions::from_mode(0o700)).expect("mode");
    symlink(&elsewhere, config.private_folder_path()).expect("link");

    let refusal = prepare_folders(&config).expect_err("refused");

    assert!(
        refusal.to_string().contains("not a plain folder"),
        "{refusal}"
    );
}

#[test]
fn a_private_folder_with_a_loose_mode_is_refused_and_left_as_it_is() {
    let folder = tempfile::tempdir().expect("folder");
    let config = config_in(&folder);
    fs::create_dir_all(config.private_folder_path()).expect("private");
    fs::set_permissions(
        config.private_folder_path(),
        fs::Permissions::from_mode(0o755),
    )
    .expect("mode");

    let refusal = prepare_folders(&config).expect_err("refused");

    assert!(
        refusal.to_string().contains("mode is not 0700"),
        "{refusal}"
    );
    assert_eq!(mode_of(&config.private_folder_path()), 0o755);
}

#[test]
fn the_old_layout_makes_no_private_folder() {
    let folder = tempfile::tempdir().expect("folder");
    let config = Config {
        layout: Layout::Legacy,
        ..config_in(&folder)
    };

    prepare_folders(&config).expect("prepared");

    assert!(!config.private_folder_path().exists());
    assert!(config.hooks_folder_path().is_dir());
}
