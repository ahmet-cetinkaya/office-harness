// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use backup_domain::{CHUNK_BYTES, Counts, MAX_FILE_BYTES, check_size, make_nameless, write};

use crate::error::BackupError;
use crate::name_collision;
use crate::notice::ExportNotice;
use crate::ports::{BackupRecorder, OfficeSnapshot};
use crate::slots::{SlotClock, SlotHolder};

const EXPORT_ID_PREFIX: &str = "export";

/// What `prepare` answers: the slot's id, the size, what the person is told
/// before the file is written, and the counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportPrepared {
    pub export_id: String,
    pub size_bytes: usize,
    pub notice: ExportNotice,
    pub counts: Counts,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportChunk {
    pub data: Vec<u8>,
    pub last: bool,
}

struct PreparedExport {
    text: String,
    counts: Counts,
}

/// Builds the export text once, keeps it in one slot, and serves it in
/// chunks (FR-001, FR-002). It writes no file: the desktop core does.
pub struct ExportService {
    snapshot: Arc<dyn OfficeSnapshot>,
    recorder: Arc<dyn BackupRecorder>,
    slot: Mutex<SlotHolder<PreparedExport>>,
}

impl ExportService {
    #[must_use]
    pub fn new(
        snapshot: Arc<dyn OfficeSnapshot>,
        recorder: Arc<dyn BackupRecorder>,
        clock: Arc<dyn SlotClock>,
    ) -> Self {
        Self {
            snapshot,
            recorder,
            slot: Mutex::new(SlotHolder::new(clock, EXPORT_ID_PREFIX)),
        }
    }

    /// Reads the office, makes the placeholders nameless, checks the names
    /// and the size, and keeps the text in the slot in place of any earlier
    /// export. A refusal leaves no slot.
    ///
    /// # Errors
    /// `NameCollision`, `TooLarge`, or `Storage`.
    pub fn prepare(&self) -> Result<ExportPrepared, BackupError> {
        self.slot().clear();
        let mut read = self.snapshot.read()?;
        let placeholders_made_nameless = make_nameless(&mut read.document)?;
        name_collision::find(&read.document)?;
        read.document.refresh_counts();
        let text = write(&read.document)?;
        check_size(text.len()).map_err(|_| BackupError::TooLarge {
            limit_bytes: MAX_FILE_BYTES,
            size_bytes: text.len(),
        })?;
        let size_bytes = text.len();
        let counts = read.document.counts;
        let export_id = self.slot().put(PreparedExport {
            text,
            counts: counts.clone(),
        });
        Ok(ExportPrepared {
            export_id,
            size_bytes,
            notice: ExportNotice::new(read.environment_values_emptied, placeholders_made_nameless),
            counts,
        })
    }

    /// The chunk `index` of the text (`CHUNK_BYTES` each, the last one
    /// shorter) and whether it is the last.
    ///
    /// # Errors
    /// `UnknownExport` or `ChunkOutOfRange`.
    pub fn chunk(&self, export_id: &str, index: usize) -> Result<ExportChunk, BackupError> {
        let mut slot = self.slot();
        let export = slot.get(export_id).ok_or(BackupError::UnknownExport)?;
        let bytes = export.text.as_bytes();
        let start = index
            .checked_mul(CHUNK_BYTES)
            .filter(|start| *start < bytes.len())
            .ok_or(BackupError::ChunkOutOfRange)?;
        let end = bytes.len().min(start + CHUNK_BYTES);
        let data = bytes[start..end].to_vec();
        let last = end == bytes.len();
        if last {
            // The file is written after the last chunk; `done` then has a
            // full lifetime for it.
            slot.restart(export_id);
        }
        Ok(ExportChunk { data, last })
    }

    /// Records the export once, with counts only, and ends the slot. The
    /// core calls it after the file is in place (OD-8).
    ///
    /// # Errors
    /// `UnknownExport`, or `Storage` when the entry cannot be written (the
    /// slot then stays, so `done` can be sent again).
    pub fn done(&self, export_id: &str) -> Result<Counts, BackupError> {
        let mut slot = self.slot();
        let counts = slot
            .get(export_id)
            .ok_or(BackupError::UnknownExport)?
            .counts
            .clone();
        self.recorder.record_export(&counts)?;
        slot.remove(export_id);
        Ok(counts)
    }

    /// Ends the slot of `export_id`; an id that is not the slot's changes
    /// nothing.
    pub fn cancel(&self, export_id: &str) {
        self.slot().remove(export_id);
    }

    fn slot(&self) -> MutexGuard<'_, SlotHolder<PreparedExport>> {
        self.slot.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
#[path = "export_service.tests.rs"]
mod tests;
