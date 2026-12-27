// SPDX-License-Identifier: AGPL-3.0-or-later

use backup_domain::OfficeDocument;
use kernel::visible_text;

/// Why a file holds no memory entry although the office has some.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryLeftOut {
    /// Over `MAX_MEMORY_BYTES`, or the file with them is over the limit.
    TooLarge,
}

impl MemoryLeftOut {
    /// The word that an answer holds.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TooLarge => "too_large",
        }
    }
}

/// What the person is told of the memory in a file (0100/FR-008).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MemorySummary {
    /// In visible form.
    pub pinned_titles: Vec<String>,
    pub left_out: Option<MemoryLeftOut>,
}

impl MemorySummary {
    #[must_use]
    pub fn of(document: &OfficeDocument) -> Self {
        Self {
            pinned_titles: pinned_titles(document),
            left_out: None,
        }
    }
}

/// The titles of the pinned entries in visible form, in the order of the file.
pub(crate) fn pinned_titles(document: &OfficeDocument) -> Vec<String> {
    document
        .memory_entries
        .iter()
        .filter(|entry| entry.pinned_at.is_some())
        .map(|entry| visible_text(&entry.title))
        .collect()
}
