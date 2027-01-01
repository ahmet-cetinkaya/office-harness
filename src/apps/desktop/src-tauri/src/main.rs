// SPDX-License-Identifier: AGPL-3.0-or-later

// Hides the console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api_error;
mod app_icon;
#[cfg_attr(
    not(target_os = "macos"),
    allow(dead_code, reason = "only macOS has an app menu")
)]
mod app_menu;
mod attachment_copies;
mod body_links;
mod channels;
#[cfg(target_os = "linux")]
mod click_notifications;
mod code_editor;
mod commands;
mod connection;
#[cfg(target_os = "linux")]
mod desktop_entry;
mod drawing_notes;
#[cfg(target_os = "linux")]
mod file_dialogs;
#[cfg(target_os = "linux")]
mod file_drops;
mod memory_export;
mod navigation_guard;
mod office_files;
mod office_transfer;
mod repository_links;
mod server_process;
#[cfg(target_os = "linux")]
mod session_bus;
mod system_info;
mod system_programs;
mod template_files;
mod window_close;

use connection::{Connection, DataFolder};
use tauri::Manager;
use wire::APP_IDENTITY;

fn main() {
    #[cfg(target_os = "linux")]
    {
        desktop_entry::name_windows();
        file_dialogs::use_portal_when_it_answers();
    }
    let builder = tauri::Builder::default();
    #[cfg(target_os = "linux")]
    let builder = builder
        .manage(click_notifications::ClickNotifications::default())
        .manage(file_drops::FileDrops::default());
    #[cfg(target_os = "macos")]
    let builder = builder
        .menu(app_menu::build)
        .on_menu_event(app_menu::handle_event);
    let result = builder
        // No page outside the app loads in the window (0090/FR-005).
        .plugin(navigation_guard::plugin())
        // OS notifications for the agent events (0003, D7).
        .plugin(tauri_plugin_notification::init())
        // The save and open dialogs for the template files (0009, D6). Only
        // the two file commands use them; the webview gets no dialog permission.
        .plugin(tauri_plugin_dialog::init())
        // The terminal copy and paste (0038/FR-006). The webview may only read
        // and write text; a webview paste would ask the person first.
        .plugin(tauri_plugin_clipboard_manager::init())
        // Unsaved text of the card page holds the window (0104/FR-010).
        .manage(window_close::CloseState::default())
        .on_window_event(window_close::handle_window_event)
        .setup(|app| {
            remove_attachment_copies();
            #[cfg(target_os = "linux")]
            file_drops::watch(app)?;
            let connection = Connection::new(DataFolder::locate()?);
            app.manage(connection.clone());
            tauri::async_runtime::spawn(connection.run());
            // Registers on the first start and after an upgrade, unless the
            // user turned login start off (plan D13); the UI does not wait.
            tauri::async_runtime::spawn_blocking(server_process::refresh_login_start_quietly);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::watch_connection,
            commands::watch_events,
            commands::watch_terminal_frames,
            commands::send_request,
            commands::retry_connection,
            commands::start_server,
            commands::register_login_start,
            commands::login_start_status,
            commands::set_window_title,
            commands::machine_name,
            commands::system_info,
            commands::export_templates_file,
            commands::import_templates_file,
            commands::open_repository_link,
            commands::open_body_link,
            commands::open_attachment_copy,
            commands::save_attachment_copy,
            commands::open_in_editor,
            commands::pick_folder,
            commands::set_app_icon,
            commands::export_office_file,
            commands::export_memory_folder,
            commands::import_office_file,
            commands::preview_office_import,
            commands::confirm_office_import,
            window_close::set_unsaved_text,
            window_close::confirm_close_question,
            window_close::close_window,
            drawing_notes::set_drawing_note,
            drawing_notes::has_drawing_note,
            #[cfg(target_os = "linux")]
            click_notifications::show_click_notification,
            #[cfg(target_os = "linux")]
            click_notifications::watch_notification_clicks,
            #[cfg(target_os = "linux")]
            file_drops::dropped_files,
            #[cfg(target_os = "linux")]
            file_drops::read_dropped_file,
        ])
        .build(context());
    match result {
        Ok(app) => app.run(|_, event| {
            if matches!(event, tauri::RunEvent::Exit) {
                remove_attachment_copies();
            }
        }),
        Err(error) => {
            eprintln!("office-harness failed to start: {error}");
            std::process::exit(1);
        }
    }
}

/// The context of `tauri.conf.json` with the names of this build. The
/// identifier decides the folder of the webview.
fn context() -> tauri::Context {
    let mut context = tauri::generate_context!();
    let config = context.config_mut();
    APP_IDENTITY
        .bundle_identifier
        .clone_into(&mut config.identifier);
    config.product_name = Some(APP_IDENTITY.application.to_owned());
    for window in &mut config.app.windows {
        APP_IDENTITY.application.clone_into(&mut window.title);
    }
    context
}

/// Removes every copy of an attachment that an earlier run or this one left in
/// the private temporary folder, at the start and at the exit (0090/D14).
fn remove_attachment_copies() {
    if let Err(error) = attachment_copies::CopyFolder::in_temp_dir().remove_all() {
        eprintln!("the copies of attachments were not all removed: {error}");
    }
}
