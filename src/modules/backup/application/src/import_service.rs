// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use backup_domain::{OfficeDocument, read, structural_checks};

use crate::error::BackupError;
use crate::ports::OfficeRules;
use crate::preview::Preview;

/// A file that passed every check: its records and the preview text to show.
/// Nothing is written until the person confirms.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedImport {
    pub document: OfficeDocument,
    pub preview_text: String,
}

/// Reads and checks an import file and builds its preview (FR-003, FR-004).
pub struct ImportService {
    rules: Arc<dyn OfficeRules>,
}

impl ImportService {
    #[must_use]
    pub fn new(rules: Arc<dyn OfficeRules>) -> Self {
        Self { rules }
    }

    /// Reads the file, checks it structurally, then against the office's
    /// rules, and builds the whole preview text. It opens no path of the
    /// file and writes nothing.
    ///
    /// # Errors
    /// `Refused` naming the record, the field, and the reason of the first
    /// thing wrong; `Storage` when the office's settings cannot be read.
    pub fn preview(&self, bytes: &[u8], now_ms: i64) -> Result<CheckedImport, BackupError> {
        let document = read(bytes).map_err(BackupError::Refused)?;
        structural_checks::check(&document, now_ms).map_err(BackupError::Refused)?;
        self.rules
            .check(&document, now_ms)
            .map_err(BackupError::Refused)?;
        let current_settings = self.rules.current_settings()?;
        let preview_text = Preview::of(&document, &current_settings).to_text()?;
        Ok(CheckedImport {
            document,
            preview_text,
        })
    }
}

#[cfg(test)]
#[path = "import_service.tests.rs"]
mod tests;
