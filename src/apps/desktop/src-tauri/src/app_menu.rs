// SPDX-License-Identifier: AGPL-3.0-or-later

//! The macOS app menu. The Quit item of the default menu ends the app without
//! a close of its window, so typed text would be lost without the question of
//! 0104/FR-010. The item here closes the window instead, and the app ends with
//! its last window. Quit in the Dock and a logout never reach this menu.

use tauri::menu::{Menu, MenuEvent, MenuItem, MenuItemKind};
use tauri::{AppHandle, Manager, Runtime, WebviewWindow};

use crate::window_close::CloseState;

const QUIT_ID: &str = "quit-with-question";
/// Tauri names the item so, in every language of the system.
const DEFAULT_QUIT_TEXT: &str = "Quit";
const QUIT_KEYS: &str = "Cmd+Q";

/// The default menu with a Quit item of its own.
///
/// # Errors
/// The menu could not be built.
pub fn build<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Menu<R>> {
    let menu = Menu::default(app)?;
    let items = menu.items()?;
    // On macOS the first submenu is that of the app.
    let Some(app_items) = items.first().and_then(|item| item.as_submenu()) else {
        return Ok(menu);
    };
    let Some(quit) = app_items.items()?.iter().position(is_default_quit) else {
        return Ok(menu);
    };
    app_items.remove_at(quit)?;
    let text = format!("Quit {}", app.package_info().name);
    let item = MenuItem::with_id(app, QUIT_ID, text, true, Some(QUIT_KEYS))?;
    app_items.insert(&item, quit)?;
    Ok(menu)
}

fn is_default_quit<R: Runtime>(item: &MenuItemKind<R>) -> bool {
    item.as_predefined_menuitem()
        .and_then(|item| item.text().ok())
        .is_some_and(|text| text.starts_with(DEFAULT_QUIT_TEXT))
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "the signature of a menu handler"
)]
pub fn handle_event<R: Runtime>(app: &AppHandle<R>, event: MenuEvent) {
    if event.id() != QUIT_ID {
        return;
    }
    let windows = app.webview_windows();
    if windows.is_empty() {
        app.exit(0);
    }
    for window in windows.values() {
        if let Err(error) = close(app, window) {
            eprintln!("the window did not take the quit: {error}");
        }
    }
}

fn close<R: Runtime>(app: &AppHandle<R>, window: &WebviewWindow<R>) -> tauri::Result<()> {
    if app.state::<CloseState>().has_unsaved_text() {
        // The person must see the question, also when the window is in the Dock.
        window.unminimize()?;
        window.set_focus()?;
    }
    window.close()
}
