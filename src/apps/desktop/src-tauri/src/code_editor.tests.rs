// SPDX-License-Identifier: AGPL-3.0-or-later

use std::ffi::OsStr;

use super::*;

#[test]
fn the_folder_is_the_only_argument_of_the_program() {
    let folder = tempfile::tempdir().expect("folder");
    let command = editor_command("code", folder.path()).expect("command");
    assert_eq!(command.get_program(), OsStr::new("code"));
    let arguments: Vec<&OsStr> = command.get_args().collect();
    assert_eq!(arguments, [folder.path().as_os_str()]);
}

#[test]
fn a_program_with_spaces_and_shell_signs_stays_one_program() {
    let folder = tempfile::tempdir().expect("folder");
    let program = "my editor; rm -rf ~";
    let command = editor_command(program, folder.path()).expect("command");
    assert_eq!(command.get_program(), OsStr::new(program));
    assert_eq!(command.get_args().count(), 1);
}

#[test]
fn an_empty_program_is_not_set() {
    let folder = tempfile::tempdir().expect("folder");
    assert!(matches!(
        editor_command("", folder.path()),
        Err(OpenEditorError::NotSet)
    ));
}

#[test]
fn a_relative_or_missing_folder_is_refused() {
    let folder = tempfile::tempdir().expect("folder");
    let missing = folder.path().join("missing");
    for path in [Path::new("relative"), missing.as_path()] {
        assert!(matches!(
            editor_command("code", path),
            Err(OpenEditorError::NotAFolder)
        ));
    }
}

#[test]
fn a_program_that_does_not_exist_is_not_found() {
    let folder = tempfile::tempdir().expect("folder");
    assert!(matches!(
        open_in_editor("office-harness-no-such-editor", folder.path()),
        Err(OpenEditorError::NotFound)
    ));
}
