// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::Timestamp;
use uuid::Uuid;

use super::wire_words::wire_words;

/// How a document is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentFormat {
    Markdown,
    Html,
}

wire_words!(DocumentFormat, "document format", {
    Markdown => "markdown",
    Html => "html",
});

/// The kept copy of the file that explains an item (0107).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemDocument {
    /// UUID v4; the name of its file in the office.
    pub id: String,
    /// The file name in visible form, with secret values replaced.
    pub name: String,
    pub format: DocumentFormat,
    /// The bytes of the kept copy.
    pub size: u64,
    pub copied_at: Timestamp,
    /// SHA-256 of the kept copy in hex, for the action record. No window
    /// gets it with the item.
    pub fingerprint: String,
}

impl ItemDocument {
    /// The document of a new copy, with an id of its own.
    #[must_use]
    pub fn new(
        name: String,
        format: DocumentFormat,
        size: u64,
        fingerprint: String,
        copied_at: Timestamp,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            format,
            size,
            copied_at,
            fingerprint,
        }
    }
}
