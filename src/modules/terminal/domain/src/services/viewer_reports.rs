// SPDX-License-Identifier: AGPL-3.0-or-later

const ESCAPE: u8 = 0x1b;
const FOCUS_IN: &[u8] = b"\x1b[I";
const FOCUS_OUT: &[u8] = b"\x1b[O";
const SGR_MOUSE_START: &[u8] = b"\x1b[<";
const X10_MOUSE_START: &[u8] = b"\x1b[M";
/// A mouse report of the oldest form: its start, then button, column, row.
const X10_MOUSE_BYTES: usize = X10_MOUSE_START.len() + 3;

/// True when the input holds more than the focus and mouse reports that a
/// terminal sends on its own when it gains or loses focus or the pointer
/// moves: a key, a paste, or anything else the person sent (0050/FR-002).
#[must_use]
pub fn is_typing(input: &[u8]) -> bool {
    let mut rest = input;
    while !rest.is_empty() {
        match viewer_report_length(rest) {
            Some(length) => rest = &rest[length..],
            None => return true,
        }
    }
    false
}

/// The length of the focus or mouse report at the start of `input`, if one
/// starts there.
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
    (input.starts_with(X10_MOUSE_START) && input.len() >= X10_MOUSE_BYTES)
        .then_some(X10_MOUSE_BYTES)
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
