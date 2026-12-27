// SPDX-License-Identifier: AGPL-3.0-or-later

use tauri_build::{AppManifest, Attributes};

// The commands the webview may call. Each gets an `allow-<name>` permission
// that `capabilities/default.json` grants.
const WEBVIEW_COMMANDS: &[&str] = &[
    "watch_connection",
    "watch_events",
    "watch_terminal_frames",
    "send_request",
    "retry_connection",
    "start_server",
    "register_login_start",
    "login_start_status",
    "set_window_title",
    "machine_name",
    "system_info",
    "export_templates_file",
    "import_templates_file",
    "open_repository_link",
    "open_body_link",
    "open_attachment_copy",
    "save_attachment_copy",
    "open_in_editor",
    "pick_folder",
    "set_app_icon",
    "export_office_file",
    "export_memory_folder",
    "import_office_file",
    "preview_office_import",
    "confirm_office_import",
    "set_unsaved_text",
    "confirm_close_question",
    "close_window",
    "set_drawing_note",
    "has_drawing_note",
    "show_click_notification",
    "watch_notification_clicks",
    "dropped_files",
    "read_dropped_file",
];

fn main() {
    let manifest = AppManifest::new().commands(WEBVIEW_COMMANDS);
    if let Err(error) = tauri_build::try_build(Attributes::new().app_manifest(manifest)) {
        panic!("tauri build failed: {error:#}");
    }
}
