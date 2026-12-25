// SPDX-License-Identifier: AGPL-3.0-or-later

const ESCAPE: u8 = 0x1b;
const FOCUS_IN: &[u8] = b"\x1b[I";
const FOCUS_OUT: &[u8] = b"\x1b[O";
const SGR_MOUSE_START: &[u8] = b"\x1b[<";
const X10_MOUSE_START: &[u8] = b"\x1b[M";
const CSI_START: &[u8] = b"\x1b[";
const OSC_START: &[u8] = b"\x1b]";
const PASTE_START: &[u8] = b"\x1b[200~";
const PASTE_END: &[u8] = b"\x1b[201~";
const BELL: u8 = 0x07;
const STRING_TERMINATOR: &[u8] = b"\x1b\\";
/// What a colour answer holds after its colour number, before the value.
const COLOUR_VALUE_START: &[u8] = b"rgb:";
/// The status string answer of a terminal that knows no such setting.
const STATUS_REFUSAL: &[u8] = b"\x1bP0$r\x1b\\";
const STATUS_ANSWER_START: &[u8] = b"\x1bP1$r";
/// The last bytes of each setting that a status string answer names.
const STATUS_SETTINGS: [&[u8]; 5] = [b"\"q", b"\"p", b" q", b"r", b"m"];
/// A mouse report of the oldest form: its start, then button, column, row.
const X10_MOUSE_BYTES: usize = X10_MOUSE_START.len() + 3;

/// True when the input holds more than the reports that a terminal sends on
/// its own: focus and mouse reports when it gains or loses focus or the
/// pointer moves, and its answers to the CLI's queries for device
/// attributes, a mode, a colour, or a status string. Anything else, a key, a
/// paste, or a report cut short, is typing (0050/FR-002). Cursor position
/// answers count as typing: Ctrl+F3 sends the same bytes.
#[must_use]
pub fn is_typing(input: &[u8]) -> bool {
    !without_reports(input, viewer_report_length).is_empty()
}

/// The input without the reports that `report_length` finds. Nothing is taken
/// out of a paste: a terminal sends a paste as one piece with no report in it,
/// and pasted text may look like one.
#[must_use]
pub fn without_reports(
    input: &[u8],
    mut report_length: impl FnMut(&[u8]) -> Option<usize>,
) -> Vec<u8> {
    let mut typed = Vec::with_capacity(input.len());
    let mut rest = input;
    while let Some(first) = rest.first() {
        if rest.starts_with(PASTE_START) {
            let (paste, after) = rest.split_at(paste_length(rest));
            typed.extend_from_slice(paste);
            rest = after;
        } else if let Some(length) = report_length(rest) {
            rest = &rest[length..];
        } else {
            typed.push(*first);
            rest = &rest[1..];
        }
    }
    typed
}

/// The length of the paste at the start of `input`; the whole input when its
/// end mark is missing.
fn paste_length(input: &[u8]) -> usize {
    input
        .windows(PASTE_END.len())
        .position(|window| window == PASTE_END)
        .map_or(input.len(), |end| end + PASTE_END.len())
}

/// The length of the focus or mouse report or the query answer at the start
/// of `input`, if one starts there.
#[must_use]
pub fn viewer_report_length(input: &[u8]) -> Option<usize> {
    if input.first() != Some(&ESCAPE) {
        return None;
    }
    if input.starts_with(FOCUS_IN) || input.starts_with(FOCUS_OUT) {
        return Some(FOCUS_IN.len());
    }
    if input.starts_with(SGR_MOUSE_START) {
        return sgr_mouse_report_length(input);
    }
    if input.starts_with(X10_MOUSE_START) {
        return (input.len() >= X10_MOUSE_BYTES).then_some(X10_MOUSE_BYTES);
    }
    query_answer_length(input)
}

/// The length of the answer to a query of the CLI at the start of `input`, if
/// one starts there. A focus or mouse report is none: a person causes it.
#[must_use]
pub fn query_answer_length(input: &[u8]) -> Option<usize> {
    if input.starts_with(OSC_START) {
        return colour_answer_length(input);
    }
    if input.starts_with(STATUS_REFUSAL) {
        return Some(STATUS_REFUSAL.len());
    }
    if input.starts_with(STATUS_ANSWER_START) {
        return status_answer_length(input);
    }
    attributes_or_mode_answer_length(input)
}

/// `ESC ]` then a colour number, `;rgb:` and a value of hex digits and `/`,
/// ended by BEL or `ESC \`: the answer to an OSC 4, 10, 11, or 12 colour
/// query. It reads forward only, so many cut answers cost no more than one.
fn colour_answer_length(input: &[u8]) -> Option<usize> {
    let body = &input[OSC_START.len()..];
    let number_length = body
        .iter()
        .position(|byte| !(byte.is_ascii_digit() || *byte == b';'))?;
    let (number, rest) = body.split_at(number_length);
    if number.len() < 2 || !number.ends_with(b";") {
        return None;
    }
    let value = rest.strip_prefix(COLOUR_VALUE_START)?;
    let value_length = value
        .iter()
        .position(|byte| !(byte.is_ascii_hexdigit() || *byte == b'/'))?;
    let end = &value[value_length..];
    let end_mark_length = if end.first() == Some(&BELL) {
        1
    } else if end.starts_with(STRING_TERMINATOR) {
        STRING_TERMINATOR.len()
    } else {
        return None;
    };
    Some(input.len() - end.len() + end_mark_length)
}

/// `ESC P 1 $ r`, numbers, the end of a setting name, and `ESC \`: the answer
/// to a status string query (DECRQSS).
fn status_answer_length(input: &[u8]) -> Option<usize> {
    let answer = &input[STATUS_ANSWER_START.len()..];
    let numbers_length = answer
        .iter()
        .position(|byte| !(byte.is_ascii_digit() || *byte == b';'))?;
    let setting = &answer[numbers_length..];
    let name = STATUS_SETTINGS
        .iter()
        .find(|name| setting.starts_with(name))?;
    let end = &setting[name.len()..];
    end.starts_with(STRING_TERMINATOR)
        .then_some(input.len() - end.len() + STRING_TERMINATOR.len())
}

/// A device attributes answer (`ESC [ ?` or `ESC [ >`, digits and
/// semicolons, `c`) or a mode answer (`ESC [`, an optional `?`, digits and
/// semicolons, `$y`). No key sends either form.
fn attributes_or_mode_answer_length(input: &[u8]) -> Option<usize> {
    let sequence = input.strip_prefix(CSI_START)?;
    let private_marker = matches!(sequence.first(), Some(b'?' | b'>'));
    let parameters_start = usize::from(private_marker);
    let parameters_length = sequence[parameters_start..]
        .iter()
        .position(|byte| !(byte.is_ascii_digit() || *byte == b';'))?;
    let end = &sequence[parameters_start + parameters_length..];
    let final_length = if private_marker && end.first() == Some(&b'c') {
        1
    } else if end.starts_with(b"$y") && sequence.first() != Some(&b'>') {
        2
    } else {
        return None;
    };
    Some(CSI_START.len() + parameters_start + parameters_length + final_length)
}

/// `ESC [ <` then digits and semicolons, ended by `M` (press) or `m`
/// (release).
fn sgr_mouse_report_length(input: &[u8]) -> Option<usize> {
    let parameters = &input[SGR_MOUSE_START.len()..];
    let end = parameters
        .iter()
        .position(|byte| !(byte.is_ascii_digit() || *byte == b';'))?;
    matches!(parameters[end], b'M' | b'm').then_some(SGR_MOUSE_START.len() + end + 1)
}

#[cfg(test)]
#[path = "viewer_reports.tests.rs"]
mod tests;
