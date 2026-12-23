// SPDX-License-Identifier: AGPL-3.0-or-later

use std::ffi::{OsStr, OsString};
use std::fs;

use serde_json::json;

use super::*;

/// No test runner has a program of this name, so no test starts an editor.
const NO_SUCH_EDITOR: &str = "office-harness-no-such-editor";
const WINDOWS_EXTENSIONS: &[&str] = &["exe", "cmd", "bat"];

fn known(folder: &Path) -> Vec<PathBuf> {
    vec![folder.to_path_buf()]
}

fn path_of(folders: &[&Path]) -> OsString {
    std::env::join_paths(folders).expect("PATH")
}

#[test]
fn the_folder_is_the_only_argument_of_the_program() {
    let folder = tempfile::tempdir().expect("folder");
    let command =
        editor_command(NO_SUCH_EDITOR, folder.path(), &known(folder.path())).expect("command");
    assert_eq!(command.get_program(), OsStr::new(NO_SUCH_EDITOR));
    let arguments: Vec<&OsStr> = command.get_args().collect();
    assert_eq!(arguments, [folder.path().as_os_str()]);
}

#[test]
fn a_program_with_spaces_and_shell_signs_stays_one_program() {
    let folder = tempfile::tempdir().expect("folder");
    let program = "my editor; rm -rf ~";
    let command = editor_command(program, folder.path(), &known(folder.path())).expect("command");
    assert_eq!(command.get_program(), OsStr::new(program));
    assert_eq!(command.get_args().count(), 1);
}

#[test]
fn an_empty_program_is_not_set() {
    let folder = tempfile::tempdir().expect("folder");
    assert!(matches!(
        editor_command("", folder.path(), &known(folder.path())),
        Err(OpenEditorError::NotSet)
    ));
}

#[test]
fn a_relative_or_missing_folder_is_refused() {
    let folder = tempfile::tempdir().expect("folder");
    let missing = folder.path().join("missing");
    for path in [Path::new("relative"), missing.as_path()] {
        assert!(matches!(
            editor_command("code", path, &known(path)),
            Err(OpenEditorError::NotAFolder)
        ));
    }
}

#[test]
fn a_folder_the_office_does_not_know_is_refused() {
    let folder = tempfile::tempdir().expect("folder");
    let other = tempfile::tempdir().expect("other folder");
    assert!(matches!(
        editor_command("code", folder.path(), &known(other.path())),
        Err(OpenEditorError::UnknownFolder)
    ));
}

#[test]
fn a_network_folder_is_refused_even_when_the_office_knows_it() {
    for share in [r"\\host\share\project", "//host/share/project"] {
        let path = Path::new(share);
        assert!(matches!(
            editor_command("code", path, &known(path)),
            Err(OpenEditorError::NetworkFolder)
        ));
    }
}

#[test]
fn the_office_folders_are_the_project_working_worktree_and_running_session_folders() {
    let projects = json!([{ "id": "p1", "folder": "/work/project" }]);
    let agents = json!([
        { "id": "a1", "working_folder": "/work/agent", "worktree": null },
        {
            "id": "a2",
            "working_folder": null,
            "worktree": { "folder": "/work/worktree" },
        },
        { "id": "a3", "working_folder": null, "session_folder": "/work/before" },
        { "id": "a4", "working_folder": null, "session_folder": null },
    ]);
    assert_eq!(
        office_folders(&projects, &agents),
        [
            PathBuf::from("/work/project"),
            PathBuf::from("/work/agent"),
            PathBuf::from("/work/worktree"),
            PathBuf::from("/work/before"),
        ]
    );
    assert_eq!(
        office_folders(&json!(null), &json!({})),
        Vec::<PathBuf>::new()
    );
}

#[test]
fn a_bare_name_finds_the_first_folder_with_an_exe_cmd_or_bat_file() {
    let first = tempfile::tempdir().expect("first");
    let second = tempfile::tempdir().expect("second");
    fs::write(first.path().join("code.cmd"), "").expect("cmd");
    fs::write(second.path().join("code.exe"), "").expect("exe");
    let path = path_of(&[first.path(), second.path()]);
    assert_eq!(
        find_program("code", Some(&path), WINDOWS_EXTENSIONS),
        first.path().join("code.cmd")
    );
}

#[test]
fn an_exe_comes_before_a_cmd_in_the_same_folder() {
    let folder = tempfile::tempdir().expect("folder");
    fs::write(folder.path().join("code.cmd"), "").expect("cmd");
    fs::write(folder.path().join("code.exe"), "").expect("exe");
    let path = path_of(&[folder.path()]);
    assert_eq!(
        find_program("code", Some(&path), WINDOWS_EXTENSIONS),
        folder.path().join("code.exe")
    );
}

#[test]
fn a_name_with_an_extension_a_folder_part_or_no_file_stays_as_it_is() {
    let folder = tempfile::tempdir().expect("folder");
    fs::write(folder.path().join("code.cmd"), "").expect("cmd");
    let path = path_of(&[folder.path()]);
    for program in ["code.exe", "bin/code", NO_SUCH_EDITOR] {
        assert_eq!(
            find_program(program, Some(&path), WINDOWS_EXTENSIONS),
            PathBuf::from(program)
        );
    }
    assert_eq!(
        find_program("code", Some(&path), &[]),
        PathBuf::from("code")
    );
    assert_eq!(
        find_program("code", None, WINDOWS_EXTENSIONS),
        PathBuf::from("code")
    );
}

#[test]
fn a_program_that_does_not_exist_is_not_found() {
    let folder = tempfile::tempdir().expect("folder");
    assert!(matches!(
        open_in_editor(NO_SUCH_EDITOR, folder.path(), &known(folder.path())),
        Err(OpenEditorError::NotFound)
    ));
}
