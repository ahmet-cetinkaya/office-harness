// SPDX-License-Identifier: AGPL-3.0-or-later

//! Lets the file dialogs of the web view on Linux come from the desktop portal
//! (0111/FR-002). GTK reads one variable for that. With the variable and no
//! portal GTK opens no dialog and says nothing, so the app sets it only when
//! a portal answers.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use gtk::glib;

pub const PORTAL_VARIABLE: &str = "GTK_USE_PORTAL";
const ANSWER_LIMIT: Duration = Duration::from_secs(2);

static IS_SET_BY_APP: AtomicBool = AtomicBool::new(false);

/// Sets the variable, unless the person set it. Call it before GTK starts,
/// which reads it only once.
pub fn use_portal_when_it_answers() {
    if std::env::var_os(PORTAL_VARIABLE).is_some() || !answers_within(ANSWER_LIMIT, has_portal) {
        return;
    }
    if glib::setenv(PORTAL_VARIABLE, "1", false).is_ok() {
        IS_SET_BY_APP.store(true, Ordering::Relaxed);
    }
}

/// Whether the variable is a choice of the app, which the programs that it
/// starts must not get.
pub fn is_set_by_app() -> bool {
    IS_SET_BY_APP.load(Ordering::Relaxed)
}

fn answers_within(limit: Duration, ask: impl FnOnce() -> bool + Send + 'static) -> bool {
    let (sender, answer) = mpsc::channel();
    thread::spawn(move || {
        let _ = sender.send(ask());
    });
    answer.recv_timeout(limit).unwrap_or(false)
}

/// A portal without a file dialog has no version for it.
fn has_portal() -> bool {
    zbus::blocking::Connection::session().is_ok_and(|bus| {
        bus.call_method(
            Some("org.freedesktop.portal.Desktop"),
            "/org/freedesktop/portal/desktop",
            Some("org.freedesktop.DBus.Properties"),
            "Get",
            &("org.freedesktop.portal.FileChooser", "version"),
        )
        .is_ok()
    })
}

#[cfg(test)]
#[path = "file_dialogs.tests.rs"]
mod tests;
