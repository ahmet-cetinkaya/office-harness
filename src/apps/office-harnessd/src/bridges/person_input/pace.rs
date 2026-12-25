// SPDX-License-Identifier: AGPL-3.0-or-later

//! When each kept input may go to the CLI, so that the CLI reads an Enter as an
//! Enter and not as a part of a paste (0110/FR-003).

use std::thread;
use std::time::{Duration, Instant};

use terminal_domain::services::shows_typed_text;
use terminal_domain::value_objects::ScreenView;

use super::person_bytes;

const ENTER: u8 = b'\r';

/// How long the office waits between two kept inputs, so that the CLI reads
/// them one by one. Short enough to run out while a key repeats and the wheel
/// turns.
const INPUT_PAUSE: Duration = Duration::from_millis(2);
/// The same after an Enter, so that the CLI handles it before the next key.
const AFTER_ENTER_PAUSE: Duration = Duration::from_millis(15);
/// How long an Enter waits after the CLI showed the kept text. Keys that come
/// faster than a person types look like a paste, and `codex` takes an Enter
/// within 120 ms after them for a line break.
const ENTER_WAIT: Duration = Duration::from_millis(150);
/// How long the office waits for the kept text to show. A CLI that starts a
/// turn can take a moment to read its keys.
const SHOW_LIMIT: Duration = Duration::from_secs(1);
/// `codex` takes no fewer keys for a paste, and so few can stand anywhere on
/// the screen.
const SHORTEST_PASTE_CHARS: usize = 3;

/// Kept text that went to the CLI since the last Enter.
struct FastText {
    text: String,
    /// The characters that went out, also those that a later key edited.
    typed_chars: usize,
    before: ScreenView,
    out_at: Instant,
    shown_at: Option<Instant>,
}

pub(super) struct Pace<Screen: Fn() -> ScreenView> {
    screen: Screen,
    follows_enter: bool,
    /// Whether the next input waited behind another one. One that comes later
    /// has the pace of the person.
    is_behind_another: bool,
    fast_text: Option<FastText>,
}

impl<Screen: Fn() -> ScreenView> Pace<Screen> {
    pub(super) fn new(follows_enter: bool, screen: Screen) -> Self {
        Self {
            screen,
            follows_enter,
            is_behind_another: true,
            fast_text: None,
        }
    }

    pub(super) fn is_enter_free(&mut self) -> bool {
        let Some(fast) = &mut self.fast_text else {
            return true;
        };
        let out_for = fast.out_at.elapsed();
        if fast.typed_chars < SHORTEST_PASTE_CHARS || out_for >= SHOW_LIMIT {
            return out_for >= ENTER_WAIT;
        }
        if fast.shown_at.is_none() && shows_typed_text(&fast.before, &(self.screen)(), &fast.text) {
            fast.shown_at = Some(Instant::now());
        }
        fast.shown_at.is_some_and(|at| at.elapsed() >= ENTER_WAIT)
    }

    pub(super) fn wait_for_input(&mut self) {
        self.is_behind_another = false;
        thread::sleep(INPUT_PAUSE);
    }

    pub(super) fn wait_before(&mut self, input: &[u8]) {
        thread::sleep(if self.follows_enter {
            AFTER_ENTER_PAUSE
        } else {
            INPUT_PAUSE
        });
        if input == [ENTER] {
            while !self.is_enter_free() {
                thread::sleep(INPUT_PAUSE);
            }
        } else if self.is_behind_another {
            self.note_fast(&person_bytes(input));
        }
        self.follows_enter = input.contains(&ENTER);
        if self.follows_enter {
            self.fast_text = None;
        }
        self.is_behind_another = true;
    }

    /// Notes keys that go out faster than a person types. Text before a key
    /// that edits the line does not count, because it may not show any more.
    fn note_fast(&mut self, keys: &[u8]) {
        if keys.is_empty() {
            return;
        }
        let mut fast = self.fast_text.take().unwrap_or_else(|| FastText {
            text: String::new(),
            typed_chars: 0,
            before: (self.screen)(),
            out_at: Instant::now(),
            shown_at: None,
        });
        let typed = String::from_utf8_lossy(keys);
        if typed.contains(char::is_control) {
            fast.text.clear();
        } else {
            fast.text.push_str(&typed);
            fast.typed_chars += typed.chars().count();
        }
        fast.out_at = Instant::now();
        fast.shown_at = None;
        self.fast_text = Some(fast);
    }
}
