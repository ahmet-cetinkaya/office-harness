// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt;

/// The longest name taken from the file that a refusal shows.
const MAX_SHOWN_NAME_CHARS: usize = 64;
/// The longest record, field, or reason that a refusal keeps, so a refusal
/// stays small in an answer and in the action record.
const MAX_PART_CHARS: usize = 512;

/// Why a file is refused: the record, the field, and the reason. It never
/// holds a value from the file, so showing it cannot leak one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    record: String,
    field: String,
    reason: String,
}

impl Refusal {
    #[must_use]
    pub fn new(
        record: impl Into<String>,
        field: impl Into<String>,
        reason: impl Into<String>,
    ) -> Self {
        Self {
            record: capped(record.into()),
            field: capped(field.into()),
            reason: capped(reason.into()),
        }
    }

    #[must_use]
    pub fn record(&self) -> &str {
        &self.record
    }

    #[must_use]
    pub fn field(&self) -> &str {
        &self.field
    }

    #[must_use]
    pub fn reason(&self) -> &str {
        &self.reason
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}, field {}: {}",
            self.record, self.field, self.reason
        )
    }
}

impl std::error::Error for Refusal {}

/// A name taken from the file (an unknown field, a key of a template body):
/// shortened, and with control and bidirectional characters escaped, so a
/// refusal can show it.
#[must_use]
pub fn shown_name(name: &str) -> String {
    name.chars()
        .take(MAX_SHOWN_NAME_CHARS)
        .flat_map(char::escape_debug)
        .collect()
}

fn capped(part: String) -> String {
    match part.char_indices().nth(MAX_PART_CHARS) {
        Some((end, _)) => part[..end].to_owned(),
        None => part,
    }
}
