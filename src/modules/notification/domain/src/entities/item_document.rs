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

/// Each ending that a document may have, with its format.
const ENDINGS: [(&str, DocumentFormat); 2] = [
    (".md", DocumentFormat::Markdown),
    (".html", DocumentFormat::Html),
];

impl DocumentFormat {
    /// The format of a file by the end of its name, in any case of letters;
    /// `None` for a file that is no document (0107/FR-001).
    #[must_use]
    pub fn of_file_name(name: &str) -> Option<Self> {
        let name = name.to_ascii_lowercase();
        ENDINGS
            .into_iter()
            .find(|(ending, _)| name.ends_with(ending))
            .map(|(_, format)| format)
    }
}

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

#[cfg(test)]
#[path = "item_document.tests.rs"]
mod tests;
