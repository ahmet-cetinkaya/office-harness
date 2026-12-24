// SPDX-License-Identifier: AGPL-3.0-or-later

//! Holds the app window while the page has text that is not saved (0104/FR-010).
//! The decision is made here and not in the page, so a page that does not
//! respond can never make the window impossible to close.

use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use tauri::{Emitter, Manager, Runtime, State, WebviewWindow, Window, WindowEvent};

use crate::api_error::{ApiError, WINDOW_CLOSE_FAILED};

/// The page listens for this event and then asks the person.
const CLOSE_REQUESTED_EVENT: &str = "office://close-requested";

/// How long the page has to show its question before the next close ends the
/// window.
const CONFIRM_LIMIT: Duration = Duration::from_secs(3);

/// What one close request does to the window.
#[derive(Debug, PartialEq, Eq)]
pub enum CloseAnswer {
    Close,
    Hold,
}

/// What the page told the shell about its unsaved text.
#[derive(Debug, Default)]
pub struct CloseHold {
    has_unsaved_text: bool,
    /// The first close request that the page has not confirmed.
    unconfirmed_since: Option<Instant>,
}

impl CloseHold {
    pub fn set_unsaved_text(&mut self, has_unsaved_text: bool) {
        self.has_unsaved_text = has_unsaved_text;
        if !has_unsaved_text {
            self.unconfirmed_since = None;
        }
    }

    /// The page shows its question. It counts for the requests so far only:
    /// the next one has to be confirmed again.
    pub fn confirm_question(&mut self) {
        self.unconfirmed_since = None;
    }

    pub fn answer_close(&mut self, now: Instant) -> CloseAnswer {
        if !self.has_unsaved_text {
            return CloseAnswer::Close;
        }
        // Further requests do not start the wait again.
        let since = *self.unconfirmed_since.get_or_insert(now);
        if now.duration_since(since) >= CONFIRM_LIMIT {
            CloseAnswer::Close
        } else {
            CloseAnswer::Hold
        }
    }
}

#[derive(Debug, Default)]
pub struct CloseState(Mutex<CloseHold>);

impl CloseState {
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub fn has_unsaved_text(&self) -> bool {
        self.change(|hold| hold.has_unsaved_text)
    }

    fn change<T>(&self, change: impl FnOnce(&mut CloseHold) -> T) -> T {
        // A poisoned lock still holds a usable answer, and the window must
        // stay closable.
        change(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

/// Stops a close that would drop typed text, and tells the page to ask.
pub fn handle_window_event<R: Runtime>(window: &Window<R>, event: &WindowEvent) {
    let WindowEvent::CloseRequested { api, .. } = event else {
        return;
    };
    let state = window.state::<CloseState>();
    if state.change(|hold| hold.answer_close(Instant::now())) == CloseAnswer::Close {
        return;
    }
    api.prevent_close();
    if let Err(error) = window.emit(CLOSE_REQUESTED_EVENT, ()) {
        eprintln!("the page was not told to ask before the close: {error}");
    }
}

/// The page reports each change of the answer, and `false` when it loads.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
pub fn set_unsaved_text(state: State<'_, CloseState>, has_unsaved_text: bool) {
    state.change(|hold| hold.set_unsaved_text(has_unsaved_text));
}

#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
pub fn confirm_close_question(state: State<'_, CloseState>) {
    state.change(CloseHold::confirm_question);
}

/// "Discard" and "Save and close". It ends the window with `destroy`, which
/// sends no new close request.
#[tauri::command]
#[allow(clippy::needless_pass_by_value)]
pub fn close_window<R: Runtime>(window: WebviewWindow<R>) -> Result<(), ApiError> {
    window
        .destroy()
        .map_err(|error| ApiError::new(WINDOW_CLOSE_FAILED, error.to_string()))
}

#[cfg(test)]
#[path = "window_close.tests.rs"]
mod tests;
