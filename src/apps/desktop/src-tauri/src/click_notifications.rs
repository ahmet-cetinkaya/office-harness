// SPDX-License-Identifier: AGPL-3.0-or-later

//! System notifications on Linux whose click brings the window to the front
//! (0111/FR-001). The desktop permits that with a token, which it sends right
//! before the click and, on GNOME, only to the program that sent the
//! notification. The notification plugin drops the token.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use gtk::prelude::{DisplayExtManual, GtkWindowExt, WidgetExt};
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, State, WebviewWindow};
use zbus::blocking::{Connection, MessageIterator};
use zbus::message::{Message, Type};
use zbus::zvariant::Value;

use crate::desktop_entry::DESKTOP_ENTRY;
use crate::session_bus;

const SERVICE: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";
/// The packages name the icon after the program file.
const APP_ICON: &str = "office-harness-desktop";
const WINDOW_LABEL: &str = "main";
/// The action of a click on the notification itself, and its unused label.
const CLICK_ACTION: [&str; 2] = ["default", ""];
/// The service decides how long the notification shows.
const DEFAULT_TIME: i32 = -1;
/// A service that does not answer in this time counts as one that shows nothing.
const ANSWER_LIMIT: Duration = Duration::from_secs(5);

/// One notification: the service that shows it, by its own name on the bus,
/// and its number there. A service that starts again counts from the start.
type NotificationKey = (String, u32);

#[derive(Debug, Default)]
struct Shown {
    agent_id: Option<String>,
    token: Option<String>,
}

/// What a click asks for.
#[derive(Debug, PartialEq, Eq)]
struct Click {
    agent_id: String,
    token: Option<String>,
}

#[derive(Default)]
struct Board {
    shown: Mutex<HashMap<NotificationKey, Shown>>,
}

impl Board {
    fn locked(&self) -> MutexGuard<'_, HashMap<NotificationKey, Shown>> {
        self.shown.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Reads one signal of the service, and gives the click that it reports.
    fn read(&self, signal: &Message) -> Option<Click> {
        let header = signal.header();
        let service = header.sender()?.to_string();
        let body = signal.body();
        match header.member()?.as_str() {
            "ActivationToken" => {
                let (id, token): (u32, String) = body.deserialize().ok()?;
                self.locked().get_mut(&(service, id))?.token = Some(token);
                None
            }
            "ActionInvoked" => {
                let (id, action): (u32, String) = body.deserialize().ok()?;
                if action != CLICK_ACTION[0] {
                    return None;
                }
                let mut shown = self.locked();
                let notification = shown.get_mut(&(service, id))?;
                Some(Click {
                    agent_id: notification.agent_id.clone()?,
                    token: notification.token.take(),
                })
            }
            "NotificationClosed" => {
                let (id, _reason): (u32, u32) = body.deserialize().ok()?;
                self.locked().remove(&(service, id));
                None
            }
            _ => None,
        }
    }
}

/// The notifications of this app, over one connection to the session bus.
#[derive(Clone, Default)]
pub struct ClickNotifications {
    bus: Arc<Mutex<Option<Connection>>>,
    board: Arc<Board>,
    listener: Arc<Mutex<Option<Channel<String>>>>,
}

impl ClickNotifications {
    fn show(
        &self,
        app: &AppHandle,
        agent_id: Option<String>,
        title: &str,
        body: &str,
    ) -> zbus::Result<()> {
        let bus = self.connected(app)?;
        // Held until the number is known, so that a quick click waits for it.
        let mut shown = self.board.locked();
        let answer = bus.call_method(
            Some(SERVICE),
            PATH,
            Some(SERVICE),
            "Notify",
            &(
                DESKTOP_ENTRY,
                0_u32,
                APP_ICON,
                title,
                body,
                CLICK_ACTION.as_slice(),
                HashMap::from([("desktop-entry", Value::from(DESKTOP_ENTRY))]),
                DEFAULT_TIME,
            ),
        )?;
        let id: u32 = answer.body().deserialize()?;
        if let Some(service) = answer.header().sender() {
            let token = None;
            shown.insert((service.to_string(), id), Shown { agent_id, token });
        }
        Ok(())
    }

    /// The connection, made at the first use. A failure is tried again at the
    /// next notification.
    fn connected(&self, app: &AppHandle) -> zbus::Result<Connection> {
        let mut bus = self.bus.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(bus) = &*bus {
            return Ok(bus.clone());
        }
        let new = self.connect(app.clone())?;
        *bus = Some(new.clone());
        Ok(new)
    }

    /// Listens before the first notification goes out, so no signal is missed.
    fn connect(&self, app: AppHandle) -> zbus::Result<Connection> {
        let bus = session_bus::connect(ANSWER_LIMIT)?;
        let rule = zbus::MatchRule::builder()
            .msg_type(Type::Signal)
            .path(PATH)?
            .interface(SERVICE)?
            .build();
        let signals = MessageIterator::for_match_rule(rule, &bus, None)?;
        let notifications = self.clone();
        thread::spawn(move || {
            for signal in signals.flatten() {
                if let Some(click) = notifications.board.read(&signal) {
                    notifications.clicked(&app, click);
                }
            }
        });
        Ok(bus)
    }

    fn clicked(&self, app: &AppHandle, click: Click) {
        let listener = self
            .listener
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        if let Some(listener) = listener {
            let _ = listener.send(click.agent_id);
        }
        let Some(window) = app.get_webview_window(WINDOW_LABEL) else {
            return;
        };
        let _ = app.run_on_main_thread(move || {
            if let Err(error) = raise(&window, click.token.as_deref()) {
                eprintln!("the window did not come to the front: {error}");
            }
        });
    }
}

fn raise(window: &WebviewWindow, token: Option<&str>) -> tauri::Result<()> {
    window.unminimize()?;
    let Some(token) = token.filter(|token| !token.is_empty()) else {
        // The desktop then marks the window as one that wants attention.
        return window.set_focus();
    };
    let gtk_window = window.gtk_window()?;
    gtk_window.set_startup_id(token);
    if gtk_window.display().backend().is_wayland() {
        // The token already raised it. A second request would have none.
        return Ok(());
    }
    window.set_focus()
}

/// Shows one notification, with the agent that a click opens, if any.
#[tauri::command]
pub async fn show_click_notification(
    app: AppHandle,
    notifications: State<'_, ClickNotifications>,
    agent_id: Option<String>,
    title: String,
    body: String,
) -> Result<(), String> {
    let notifications = notifications.inner().clone();
    tauri::async_runtime::spawn_blocking(move || notifications.show(&app, agent_id, &title, &body))
        .await
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())
}

/// Sends the id of the agent of each clicked notification.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "a command gets its state by value"
)]
pub fn watch_notification_clicks(
    notifications: State<'_, ClickNotifications>,
    on_click: Channel<String>,
) {
    *notifications
        .listener
        .lock()
        .unwrap_or_else(PoisonError::into_inner) = Some(on_click);
}

#[cfg(test)]
#[path = "click_notifications.tests.rs"]
mod tests;
