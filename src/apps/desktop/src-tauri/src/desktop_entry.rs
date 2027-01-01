// SPDX-License-Identifier: AGPL-3.0-or-later

//! The desktop entry of the app on Linux: the file in the application menu
//! that holds its name and its icon. The desktop finds it by one name, from the
//! window and from each notification.

use gtk::glib;
use wire::APP_IDENTITY;

/// The name of the packaged `.desktop` file without its ending. The packages
/// name the file after `productName` in `tauri.conf.json`. A development build
/// has no such file, and its windows do not stand in the group of the
/// installed app.
pub const DESKTOP_ENTRY: &str = APP_IDENTITY.application;

/// Gives the windows the name of the desktop entry, as their application id on
/// Wayland and their class on X11. Call it before GTK starts, which takes the
/// name of the program file otherwise.
pub fn name_windows() {
    glib::set_prgname(Some(DESKTOP_ENTRY));
}

#[cfg(test)]
#[path = "desktop_entry.tests.rs"]
mod tests;
