// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn arguments(values: &[&str]) -> Vec<OsString> {
    values.iter().map(OsString::from).collect()
}

#[test]
fn the_flag_chooses_the_data_folder() {
    let data_folder = std::env::temp_dir().join("office");

    let config =
        Config::load([OsString::from("--data-folder"), data_folder.clone().into()]).expect("valid");

    assert_eq!(config.data_folder, data_folder);
    assert_eq!(config.layout, Layout::Private);
    assert_eq!(
        config.database_path(),
        data_folder.join("private").join("office.db")
    );
    assert_eq!(config.lock_path(), data_folder.join("server.lock"));
    assert_eq!(
        config.log_path(),
        data_folder.join("private").join("server.log")
    );
    assert_eq!(
        config.token_path(),
        data_folder.join("private").join("token")
    );
    assert_eq!(config.server_file_path(), data_folder.join("server.json"));
}

#[test]
fn the_old_layout_keeps_the_private_files_beside_the_server_file() {
    let data_folder = std::env::temp_dir().join("office");
    let config = Config {
        data_folder: data_folder.clone(),
        layout: Layout::Legacy,
    };

    assert_eq!(config.database_path(), data_folder.join("office.db"));
    assert_eq!(config.token_path(), data_folder.join("token"));
    assert_eq!(config.secret_key_path(), data_folder.join("secrets.key"));
    assert_eq!(config.output_folder_path(), data_folder.join("output"));
    assert_eq!(
        config.documents_folder_path(),
        data_folder.join("documents")
    );
    assert_eq!(config.lock_path(), data_folder.join("server.lock"));
}

#[test]
fn the_files_that_a_session_reads_stay_outside_the_private_folder() {
    let data_folder = std::env::temp_dir().join("office");
    let config = Config::at(data_folder.clone());

    assert_eq!(config.hooks_folder_path(), data_folder.join("hooks"));
    assert_eq!(config.bin_folder_path(), data_folder.join("bin"));
    assert_eq!(config.call_folder_path(), data_folder.join("call"));
    assert_eq!(
        config.worktrees_folder_path(),
        data_folder.join("worktrees")
    );
}

#[test]
fn an_office_with_files_in_the_old_place_and_no_private_folder_is_served_as_it_is() {
    let folder = tempfile::tempdir().expect("folder");
    std::fs::write(folder.path().join("office.db"), b"x").expect("database");

    let config =
        Config::load([OsString::from("--data-folder"), folder.path().into()]).expect("valid");

    assert_eq!(config.layout, Layout::Legacy);
}

#[test]
fn a_new_folder_and_a_folder_with_a_private_folder_are_private() {
    let new = tempfile::tempdir().expect("folder");
    let moved = tempfile::tempdir().expect("folder");
    std::fs::create_dir(moved.path().join("private")).expect("private");
    std::fs::write(moved.path().join("token"), b"x").expect("left over");

    for folder in [new.path(), moved.path()] {
        let config = Config::load([OsString::from("--data-folder"), folder.into()]).expect("valid");
        assert_eq!(config.layout, Layout::Private);
    }
}

#[test]
fn rejects_an_unknown_argument() {
    assert_eq!(
        Config::load(arguments(&["--verbose"])),
        Err(ConfigError::UnknownArgument("--verbose".to_owned()))
    );
}

#[test]
fn rejects_a_flag_without_a_value() {
    assert_eq!(
        Config::load(arguments(&["--data-folder"])),
        Err(ConfigError::MissingValue("--data-folder"))
    );
}

#[test]
fn the_log_goes_where_the_files_are_until_the_move_has_run() {
    let folder = tempfile::tempdir().expect("folder");
    let config = Config::at(folder.path().to_path_buf());
    std::fs::create_dir(config.private_folder_path()).expect("private folder");
    assert_eq!(config.with_layout_of_unmoved_files(), config);

    std::fs::write(folder.path().join("token"), "t").expect("token");

    let before_the_move = config.with_layout_of_unmoved_files();
    assert_eq!(before_the_move.layout, Layout::Legacy);
    assert_eq!(before_the_move.log_path(), folder.path().join("server.log"));
}
