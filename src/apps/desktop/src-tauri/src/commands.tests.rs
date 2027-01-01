// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn the_title_carries_the_count_only_when_an_agent_needs_the_user() {
    let name = wire::APP_IDENTITY.application;

    assert_eq!(window_title(0), name);
    assert_eq!(window_title(3), format!("{name} (3)"));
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

/// The workspace line that pins the dialog plugin.
fn dialog_plugin_dependency() -> &'static str {
    include_str!("../../../../../Cargo.toml")
        .lines()
        .find(|line| line.starts_with("tauri-plugin-dialog "))
        .expect("the dialog plugin in the workspace dependencies")
}

#[test]
fn linux_dialogs_use_the_desktop_portal_and_not_gtk() {
    let dependency = dialog_plugin_dependency();
    assert!(
        dependency.contains("default-features = false"),
        "{dependency}"
    );
    assert!(dependency.contains("\"xdg-portal\""), "{dependency}");
    assert!(!dependency.contains("gtk3"), "{dependency}");
}

fn unreachable_connection() -> Connection {
    Connection::new(crate::connection::DataFolder::at(std::env::temp_dir()))
}

fn exited_with(code: Option<i32>) -> OnceLock<Option<i32>> {
    let exit = OnceLock::new();
    exit.set(code).expect("a new exit is empty");
    exit
}

#[tokio::test]
async fn a_start_keeps_waiting_while_the_server_process_runs() {
    let limit = START_POLL * 3;
    let started_at = Instant::now();

    let settled = wait_while_server_runs(&unreachable_connection(), &OnceLock::new(), limit).await;

    assert!(!settled);
    assert!(started_at.elapsed() >= limit);
}

#[tokio::test]
async fn a_start_keeps_waiting_when_another_server_is_already_running() {
    let limit = START_POLL * 3;
    let started_at = Instant::now();

    let settled = wait_while_server_runs(
        &unreachable_connection(),
        &exited_with(Some(server_process::ALREADY_RUNNING_EXIT_CODE)),
        limit,
    )
    .await;

    assert!(!settled);
    assert!(started_at.elapsed() >= limit);
}

#[tokio::test]
async fn a_start_ends_when_the_server_process_has_failed() {
    for code in [Some(1), None] {
        let started_at = Instant::now();

        let settled = wait_while_server_runs(
            &unreachable_connection(),
            &exited_with(code),
            Duration::from_secs(60),
        )
        .await;

        assert!(!settled);
        assert!(started_at.elapsed() < Duration::from_secs(10));
    }
}

#[test]
fn a_start_that_did_not_upgrade_the_office_says_which_step_failed() {
    let not_copied = unanswered_start(Some(i32::from(OFFICE_NOT_COPIED_EXIT_CODE)));
    let not_upgraded = unanswered_start(Some(i32::from(OFFICE_NOT_UPGRADED_EXIT_CODE)));

    assert!(not_copied.message.contains("could not make a copy"));
    assert!(
        not_upgraded
            .message
            .contains("upgrade of your office failed")
    );
    for failure in [not_copied, not_upgraded] {
        assert_eq!(failure.code, START_FAILED);
        assert!(failure.message.contains("Nothing was changed"));
        assert!(failure.message.contains("used before can still open"));
    }
}

#[test]
fn a_start_that_ended_in_any_other_way_keeps_its_text() {
    for code in [
        None,
        Some(1),
        Some(server_process::ALREADY_RUNNING_EXIT_CODE),
    ] {
        assert_eq!(unanswered_start(code).code, START_TIMEOUT);
    }
}

/// Whether the work ran for a connection in `state` within a few polls.
async fn runs_once_served(state: ConnectionState, server_exit: ServerExit) -> bool {
    let (ran, answer) = tokio::sync::oneshot::channel();
    let waiting = run_once_served(Connection::standing_in(state), server_exit, move || {
        let _ = ran.send(());
    });
    tokio::time::timeout(START_POLL * 4, async {
        waiting.await;
        answer.await.is_ok()
    })
    .await
    .unwrap_or(false)
}

#[tokio::test]
async fn the_login_item_is_refreshed_once_the_server_serves_the_office() {
    assert!(runs_once_served(ConnectionState::Connected, ServerExit::default()).await);
}

#[tokio::test]
async fn the_login_item_stays_while_the_server_is_not_ready_or_has_failed() {
    let failed = Arc::new(exited_with(Some(i32::from(OFFICE_NOT_UPGRADED_EXIT_CODE))));

    assert!(!runs_once_served(ConnectionState::NotReachable, ServerExit::default()).await);
    assert!(!runs_once_served(ConnectionState::NotReachable, failed).await);
}

#[test]
fn the_webview_cannot_send_a_kind_that_carries_the_office_file_text() {
    for kind in [
        "office.export.chunk",
        "office.import.chunk",
        "office.import.preview",
        "office.import.preview_page",
        "office.import.confirm",
        "office.import.result_page",
        "office.import.a_later_kind",
    ] {
        let refused = refuse_core_only_kind(kind).expect_err("refused");
        assert_eq!(refused.code, CORE_ONLY_REQUEST);
    }
}

#[test]
fn the_webview_still_sends_the_office_kinds_that_carry_no_file_text() {
    for kind in [
        "office.export.prepare",
        "office.export.done",
        "office.export.cancel",
        "office.import.cancel",
        "agent.list",
    ] {
        assert!(refuse_core_only_kind(kind).is_ok(), "{kind}");
    }
}
