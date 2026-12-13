// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use backup_domain::{OfficeDocument, read, structural_checks};

use crate::error::BackupError;
use crate::import_result::ImportResult;
use crate::ports::{OfficeRules, OfficeWriter};
use crate::preview::Preview;
use crate::slots::{ImportSlot, ImportSlotContent, SlotClock, SlotHolder};

const IMPORT_ID_PREFIX: &str = "import";

/// A file that passed every check: its records and the preview text to show.
/// Nothing is written until the person confirms.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedImport {
    pub document: OfficeDocument,
    pub preview_text: String,
}

/// Reads and checks an import file, builds its preview (FR-003, FR-004), and
/// writes it into an empty office when the person confirms (FR-006).
pub struct ImportService {
    rules: Arc<dyn OfficeRules>,
    writer: Arc<dyn OfficeWriter>,
    slot: Mutex<ImportSlot>,
}

impl ImportService {
    #[must_use]
    pub fn new(
        rules: Arc<dyn OfficeRules>,
        writer: Arc<dyn OfficeWriter>,
        clock: Arc<dyn SlotClock>,
    ) -> Self {
        Self {
            rules,
            writer,
            slot: Mutex::new(SlotHolder::new(clock, IMPORT_ID_PREFIX)),
        }
    }

    /// Checks that the office is empty, reads the file, checks it
    /// structurally, then against the office's rules, and builds the whole
    /// preview text. It opens no path of the file and writes nothing.
    ///
    /// # Errors
    /// `OfficeNotEmpty` naming each kind that exists (FR-005); `Refused`
    /// naming the record, the field, and the reason of the first thing wrong;
    /// `Storage` when the office cannot be read.
    pub fn preview(&self, bytes: &[u8], now_ms: i64) -> Result<CheckedImport, BackupError> {
        let kinds = self.rules.kinds_present()?;
        if !kinds.is_empty() {
            return Err(BackupError::OfficeNotEmpty(kinds));
        }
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

    /// Keeps a checked file in the import slot in place of any earlier one and
    /// answers its `import_id`.
    pub fn keep(&self, checked: CheckedImport) -> String {
        self.slot()
            .put(ImportSlotContent::Checked(Box::new(checked)))
    }

    /// The preview text of a kept file.
    ///
    /// # Errors
    /// `UnknownImport` when the slot ended, was confirmed, or never held it.
    pub fn preview_text(&self, import_id: &str) -> Result<String, BackupError> {
        match self.slot().get(import_id) {
            Some(ImportSlotContent::Checked(checked)) => Ok(checked.preview_text.clone()),
            _ => Err(BackupError::UnknownImport),
        }
    }

    /// Writes the kept file into the office, from the one read of the
    /// preview and without reading the file again (FR-006), and answers the
    /// result text. The parsed records and the preview text are dropped; only
    /// the result text stays, for a full `SLOT_LIFETIME` from the confirm or
    /// until `cancel`. A second confirm of the same id answers
    /// `UnknownImport` and writes nothing.
    ///
    /// # Errors
    /// `UnknownImport`; what the writer refuses with (`OfficeNotEmpty`,
    /// `Storage`), after which nothing is written and the kept file stays.
    pub fn confirm(&self, import_id: &str, now_ms: i64) -> Result<String, BackupError> {
        let mut slot = self.slot();
        let result = match slot.get(import_id) {
            Some(ImportSlotContent::Checked(checked)) => {
                let outcome = self.writer.write(&checked.document, now_ms)?;
                ImportResult::of(&checked.document, &outcome)
            }
            _ => return Err(BackupError::UnknownImport),
        };
        // The office is imported from here on, so the slot never goes back to
        // a checked file: a second confirm would only be refused as not empty.
        // The write may have outlasted the slot, so the result is stored
        // again with a new start instead of being lost as `UnknownImport`.
        if let Ok(text) = result.and_then(|result| result.to_text()) {
            slot.store_again(import_id, ImportSlotContent::Done(text.clone()));
            return Ok(text);
        }
        slot.remove(import_id);
        Err(BackupError::Storage(
            "the office was imported, but its result could not be built".to_owned(),
        ))
    }

    /// The result text of a confirmed import, for every page until the slot
    /// ends.
    ///
    /// # Errors
    /// `UnknownImport` when the slot ended, or the import was not confirmed.
    pub fn result_text(&self, import_id: &str) -> Result<String, BackupError> {
        match self.slot().get(import_id) {
            Some(ImportSlotContent::Done(text)) => Ok(text.clone()),
            _ => Err(BackupError::UnknownImport),
        }
    }

    /// Ends the slot of `import_id` (a cancel, or the last page served); an
    /// id that is not the slot's changes nothing.
    pub fn cancel(&self, import_id: &str) {
        self.slot().remove(import_id);
    }

    fn slot(&self) -> MutexGuard<'_, ImportSlot> {
        self.slot.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
#[path = "import_service.tests.rs"]
mod tests;
