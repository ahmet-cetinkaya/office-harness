// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fs;

use tempfile::{TempDir, tempdir};

use super::*;

fn folder_with(files: &[(&str, &str)]) -> (TempDir, DataFolder) {
    let directory = tempdir().expect("temp folder");
    for (name, text) in files {
        let path = directory.path().join(name);
        fs::create_dir_all(path.parent().expect("parent")).expect("folder");
        fs::write(path, text).expect("file");
    }
    let folder = DataFolder::at(directory.path().to_path_buf());
    (directory, folder)
}

#[test]
fn the_token_is_trimmed() {
    let (_directory, folder) = folder_with(&[("token", "abc123\n")]);

    assert_eq!(folder.read_token().expect("token"), "abc123");
}

const SERVER_FILE_OF_LAYOUT: &str = r#"{"port":1,"protocol":1,"version":"0.1.0","layout":"#;

#[test]
fn the_token_is_found_in_the_private_folder() {
    let (_directory, folder) = folder_with(&[
        ("private/token", "new\n"),
        (
            "server.json",
            &format!("{SERVER_FILE_OF_LAYOUT}\"private\"}}"),
        ),
    ]);

    assert_eq!(folder.read_token().expect("token"), "new");
}

#[test]
fn the_token_is_found_beside_the_server_file_while_the_old_layout_is_served() {
    let (_directory, folder) = folder_with(&[
        ("token", "old\n"),
        (
            "server.json",
            &format!("{SERVER_FILE_OF_LAYOUT}\"legacy\"}}"),
        ),
    ]);

    assert_eq!(folder.read_token().expect("token"), "old");
}

#[test]
fn a_server_file_without_a_layout_tries_the_private_folder_then_the_old_place() {
    let (_old, old) = folder_with(&[("token", "old\n")]);
    let (_new, new) = folder_with(&[("private/token", "new\n"), ("token", "stale\n")]);

    assert_eq!(old.read_token().expect("token"), "old");
    assert_eq!(new.read_token().expect("token"), "new");
}

#[test]
fn an_empty_token_file_is_an_error() {
    let (_directory, folder) = folder_with(&[("private/token", " \n")]);

    assert!(matches!(folder.read_token(), Err(ReadError::EmptyToken)));
}

#[test]
fn a_missing_token_file_is_an_error() {
    let (_directory, folder) = folder_with(&[]);

    assert!(matches!(folder.read_token(), Err(ReadError::Io(_))));
}

#[test]
fn reads_the_server_file() {
    let (_directory, folder) = folder_with(&[(
        "server.json",
        r#"{"port":4123,"protocol":1,"version":"0.1.0"}"#,
    )]);

    assert_eq!(folder.read_server_file().expect("file").port, 4123);
}

#[test]
fn a_missing_or_broken_server_file_is_an_error() {
    let (_missing, missing) = folder_with(&[]);
    let (_broken, broken) = folder_with(&[("server.json", "{")]);

    assert!(matches!(missing.read_server_file(), Err(ReadError::Io(_))));
    assert!(matches!(
        broken.read_server_file(),
        Err(ReadError::Invalid(_))
    ));
}

#[test]
fn the_bundle_identifier_is_the_app_identity_of_the_data_folder() {
    let config: serde_json::Value =
        serde_json::from_str(include_str!("../../tauri.conf.json")).expect("tauri.conf.json");
    let identity = [APP_QUALIFIER, APP_ORGANIZATION, APP_APPLICATION].join(".");

    assert_eq!(config["identifier"], identity.as_str());
}
