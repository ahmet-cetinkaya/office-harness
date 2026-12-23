// SPDX-License-Identifier: AGPL-3.0-or-later

const ESCAPE: u8 = 0x1b;
const FOCUS_IN: &[u8] = b"\x1b[I";
const FOCUS_OUT: &[u8] = b"\x1b[O";
const SGR_MOUSE_START: &[u8] = b"\x1b[<";
const X10_MOUSE_START: &[u8] = b"\x1b[M";
const CSI_START: &[u8] = b"\x1b[";
const OSC_START: &[u8] = b"\x1b]";
const BELL: u8 = 0x07;
const STRING_TERMINATOR: &[u8] = b"\x1b\\";
/// What a colour answer holds after its colour number: `rgb:` and the value.
const COLOUR_VALUE_START: &[u8] = b";rgb:";
/// A mouse report of the oldest form: its start, then button, column, row.
const X10_MOUSE_BYTES: usize = X10_MOUSE_START.len() + 3;

/// True when the input holds more than the reports that a terminal sends on
/// its own: focus and mouse reports when it gains or loses focus or the
/// pointer moves, and its answers to the CLI's queries for device
/// attributes, a mode, or a colour. Anything else, a key, a paste, or a
/// report cut short, is typing (0050/FR-002). Cursor position answers count
/// as typing: Ctrl+F3 sends the same bytes.
#[must_use]
pub fn is_typing(input: &[u8]) -> bool {
    !without_viewer_reports(input).is_empty()
}

/// The input without the reports that `is_typing` names: the bytes that are
/// typing.
#[must_use]
pub fn without_viewer_reports(input: &[u8]) -> Vec<u8> {
    let mut typed = Vec::with_capacity(input.len());
    let mut rest = input;
    while let Some(first) = rest.first() {
        if let Some(length) = viewer_report_length(rest) {
            rest = &rest[length..];
        } else {
            typed.push(*first);
            rest = &rest[1..];
        }
    }
    typed
}

/// The length of the focus or mouse report or the query answer at the start
/// of `input`, if one starts there.
fn viewer_report_length(input: &[u8]) -> Option<usize> {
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
    if input.starts_with(OSC_START) {
        return colour_answer_length(input);
    }
    query_answer_length(input)
}

/// `ESC ]` then a colour number, `;rgb:` and the value, ended by BEL or
/// `ESC \`: the answer to an OSC 4, 10, 11, or 12 colour query.
fn colour_answer_length(input: &[u8]) -> Option<usize> {
    let body = &input[OSC_START.len()..];
    let (body_length, terminator_length) = string_end(body)?;
    let body = &body[..body_length];
    let value_start = body
        .windows(COLOUR_VALUE_START.len())
        .position(|window| window == COLOUR_VALUE_START)?;
    let colour_number = &body[..value_start];
    let is_colour_number = !colour_number.is_empty()
        && colour_number
            .iter()
            .all(|byte| byte.is_ascii_digit() || *byte == b';');
    is_colour_number.then_some(OSC_START.len() + body_length + terminator_length)
}

/// Where a string sequence ends: the length of its body and of its end mark.
fn string_end(body: &[u8]) -> Option<(usize, usize)> {
    body.iter()
        .enumerate()
        .find_map(|(index, byte)| match *byte {
            BELL => Some((index, 1)),
            ESCAPE => body[index..]
                .starts_with(STRING_TERMINATOR)
                .then_some((index, STRING_TERMINATOR.len())),
            _ => None,
        })
}

/// A device attributes answer (`ESC [ ?` or `ESC [ >`, digits and
/// semicolons, `c`) or a mode answer (`ESC [`, an optional `?`, digits and
/// semicolons, `$y`). No key sends either form.
fn query_answer_length(input: &[u8]) -> Option<usize> {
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
