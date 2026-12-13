// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::events::ProgramState;

const ESCAPE: u8 = 0x1b;
const BELL: u8 = 0x07;
const CANCEL: u8 = 0x18;
const SUBSTITUTE: u8 = 0x1a;
const OSC_INTRODUCER: u8 = b']';
const STRING_TERMINATOR: u8 = b'\\';
/// What follows `ESC ]` in a status report.
const PREFIX: &[u8] = b"7501;";
/// The longest body (from after `7501;` to the end) that the scanner reads.
const MAX_BODY_BYTES: usize = 64 * 1024;
const PAIR_SEPARATOR: char = ':';
const VALUE_SEPARATOR: char = '=';
const QUERY_MARK: char = '?';
const STATE_KEY: &str = "state";

#[derive(Default)]
enum ScanState {
    #[default]
    Ground,
    Escape,
    /// Inside `ESC ]`, with this many bytes of `PREFIX` matched.
    Prefix(usize),
    Body(Vec<u8>),
    /// An `ESC` inside the body: `\` ends the report, anything else cuts it.
    BodyEscape(Vec<u8>),
    /// The body is too long: reads past it to its end.
    Dropping,
}

/// Names the state and leaves out the bytes of a report body, so that a log
/// of a scanner never holds report text.
impl std::fmt::Debug for ScanState {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Ground => formatter.write_str("Ground"),
            Self::Escape => formatter.write_str("Escape"),
            Self::Prefix(matched) => formatter.debug_tuple("Prefix").field(matched).finish(),
            Self::Body(_) => formatter.write_str("Body(..)"),
            Self::BodyEscape(_) => formatter.write_str("BodyEscape(..)"),
            Self::Dropping => formatter.write_str("Dropping"),
        }
    }
}

/// Finds program status reports (`ESC ] 7501 ; state=... <end>`) in output. It
/// keeps its state between chunks, so a report split across reads is found
/// once, in the chunk that ends it. It has no field for the message, kind, or
/// app of a report: the body is held only until the report ends, to read the
/// `state` pair, and then it is dropped.
#[derive(Debug, Default)]
pub struct ProgramStatusScanner {
    state: ScanState,
}

impl ProgramStatusScanner {
    /// The states of the reports that end in `bytes`, in order.
    pub fn scan(&mut self, bytes: &[u8]) -> Vec<ProgramState> {
        bytes
            .iter()
            .filter_map(|&byte| self.advance(byte))
            .collect()
    }

    fn advance(&mut self, byte: u8) -> Option<ProgramState> {
        match std::mem::take(&mut self.state) {
            ScanState::Ground => self.in_ground(byte),
            ScanState::Prefix(matched) => self.in_prefix(matched, byte),
            ScanState::Body(body) => self.in_body(body, byte),
            ScanState::BodyEscape(body) if byte == STRING_TERMINATOR => state_of(&body),
            ScanState::Escape | ScanState::BodyEscape(_) => self.in_escape(byte),
            ScanState::Dropping => self.in_dropping(byte),
        }
    }

    fn in_ground(&mut self, byte: u8) -> Option<ProgramState> {
        if byte == ESCAPE {
            self.state = ScanState::Escape;
        }
        None
    }

    fn in_escape(&mut self, byte: u8) -> Option<ProgramState> {
        match byte {
            OSC_INTRODUCER => self.state = ScanState::Prefix(0),
            ESCAPE => self.state = ScanState::Escape,
            _ => {}
        }
        None
    }

    fn in_prefix(&mut self, matched: usize, byte: u8) -> Option<ProgramState> {
        if byte != PREFIX[matched] {
            return self.in_ground(byte);
        }
        self.state = if matched + 1 == PREFIX.len() {
            ScanState::Body(Vec::new())
        } else {
            ScanState::Prefix(matched + 1)
        };
        None
    }

    fn in_body(&mut self, mut body: Vec<u8>, byte: u8) -> Option<ProgramState> {
        match byte {
            BELL => return state_of(&body),
            ESCAPE => self.state = ScanState::BodyEscape(body),
            CANCEL | SUBSTITUTE => {}
            _ if body.len() == MAX_BODY_BYTES => self.state = ScanState::Dropping,
            _ => {
                body.push(byte);
                self.state = ScanState::Body(body);
            }
        }
        None
    }

    fn in_dropping(&mut self, byte: u8) -> Option<ProgramState> {
        match byte {
            BELL | CANCEL | SUBSTITUTE => {}
            ESCAPE => self.state = ScanState::Escape,
            _ => self.state = ScanState::Dropping,
        }
        None
    }
}

/// The state of a finished report body, or none when the body is not a valid
/// report or its state is not one the office acts on.
fn state_of(body: &[u8]) -> Option<ProgramState> {
    let text = std::str::from_utf8(body).ok()?;
    if text.starts_with(QUERY_MARK) {
        return None;
    }
    let mut state = None;
    for pair in text.split(PAIR_SEPARATOR) {
        let (key, value) = pair.split_once(VALUE_SEPARATOR)?;
        if key == STATE_KEY && state.is_none() {
            state = Some(value);
        }
    }
    match state? {
        "working" => Some(ProgramState::Working),
        "done" => Some(ProgramState::Done),
        "idle" => Some(ProgramState::Idle),
        "error" => Some(ProgramState::Error),
        "blocked" => Some(ProgramState::Blocked),
        _ => None,
    }
}

#[cfg(test)]
#[path = "program_status_scanner.tests.rs"]
mod tests;
