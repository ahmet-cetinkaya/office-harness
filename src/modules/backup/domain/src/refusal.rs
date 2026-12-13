// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt;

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
            record: record.into(),
            field: field.into(),
            reason: reason.into(),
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
