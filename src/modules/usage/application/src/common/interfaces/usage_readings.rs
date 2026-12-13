// SPDX-License-Identifier: AGPL-3.0-or-later

/// One field of the status line data: absent, present, or present in a form
/// the office does not know, so one bad field never hides another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field<T> {
    Absent,
    Value(T),
    UnknownForm,
}

/// The parsed status line data of one session. 0054 reads `context_share`;
/// a later change adds its plan window fields here and to `read_status_line`,
/// and to nothing else.
#[derive(Debug, Clone, PartialEq)]
pub struct StatusLineData {
    /// The CLI's session id, only when it is a lowercase UUID.
    pub cli_session_id: Option<String>,
    /// The share of the context window in use, 0 to 100.
    pub context_share: Field<f64>,
}
