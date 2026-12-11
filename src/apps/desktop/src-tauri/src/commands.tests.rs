// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn the_title_carries_the_count_only_when_an_agent_needs_the_user() {
    assert_eq!(window_title(0), "office-harness");
    assert_eq!(window_title(3), "office-harness (3)");
}

/// The `allow-*` permission that `build.rs` makes for a command name.
fn permission_for(command: &str) -> String {
    format!("allow-{}", command.replace('_', "-"))
}

/// The names in the `WEBVIEW_COMMANDS` list of `build.rs`.
fn webview_commands() -> Vec<String> {
    let source = include_str!("../build.rs");
    let list = source
        .split("WEBVIEW_COMMANDS: &[&str] = &[")
        .nth(1)
        .and_then(|rest| rest.split("];").next())
        .expect("the command list in build.rs");
    list.split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

#[test]
fn the_webview_capability_grants_exactly_the_listed_commands_and_plugin_permissions() {
    let capability: Value =
        serde_json::from_str(include_str!("../capabilities/default.json")).expect("valid json");
    let mut granted: Vec<String> = capability["permissions"]
        .as_array()
        .expect("a permission list")
        .iter()
        .map(|permission| permission.as_str().expect("a text").to_owned())
        .collect();
    let mut expected: Vec<String> = webview_commands()
        .iter()
        .map(|command| permission_for(command))
        // The webview reads the window theme and listens to its event
        // (`tauri://theme-changed`). Tauri 2 has no per-event scope for listen,
        // so both listen permissions are granted whole. The About view reads
        // the app version (0042/FR-002).
        .chain(
            [
                "core:event:allow-listen",
                "core:event:allow-unlisten",
                "core:window:allow-theme",
                "core:app:allow-version",
                "notification:default",
                // The terminal copy and paste (0038/FR-006): text only, no
                // image, HTML, or clear.
                "clipboard-manager:allow-read-text",
                "clipboard-manager:allow-write-text",
            ]
            .map(str::to_owned),
        )
        .collect();
    granted.sort();
    expected.sort();
    assert_eq!(granted, expected);
    assert!(
        granted
            .iter()
            .all(|permission| !permission.starts_with("dialog:") && !permission.starts_with("fs:"))
    );
}

#[test]
fn a_picked_folder_is_answered_as_its_exact_text() {
    let folder = PathBuf::from("/home/person/my projects/çalışma");
    assert_eq!(
        folder_text(folder).expect("valid text"),
        "/home/person/my projects/çalışma"
    );
}

#[cfg(unix)]
#[test]
fn a_folder_name_that_is_not_valid_text_is_a_failure_and_not_a_lossy_path() {
    use std::os::unix::ffi::OsStringExt;

    let folder = PathBuf::from(std::ffi::OsString::from_vec(vec![b'/', 0xff]));
    let failure = folder_text(folder).expect_err("not valid text");
    assert_eq!(failure.code, FOLDER_PICK_FAILED);
}

#[test]
fn only_one_folder_dialog_opens_at_a_time() {
    let first = FolderDialogTurn::take().expect("no dialog is open");
    assert!(FolderDialogTurn::take().is_none());
    drop(first);
    assert!(FolderDialogTurn::take().is_some());
}
