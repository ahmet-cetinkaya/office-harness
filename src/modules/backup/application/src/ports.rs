// SPDX-License-Identifier: AGPL-3.0-or-later

use backup_domain::{Counts, OfficeDocument, Refusal, Settings};

use crate::error::BackupError;
use crate::memory_summary::MemorySummary;

/// The office as it was at one moment, already built as records.
pub struct OfficeRead {
    pub document: OfficeDocument,
    /// How many environment values the read left empty (SC-002).
    pub environment_values_emptied: usize,
}

/// Reads the whole office under one hold of the connection lock (D4).
pub trait OfficeSnapshot: Send + Sync {
    /// # Errors
    /// `Storage` when a store cannot be read.
    fn read(&self) -> Result<OfficeRead, BackupError>;
}

/// What a completed write tells the result: the records it made and why each
/// imported schedule is off.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteOutcome {
    pub counts: Counts,
    /// The off reason of each schedule, in the order of the file's schedules.
    pub schedule_off_reasons: Vec<String>,
    /// The titles of the pinned memory entries as the import wrote them: one
    /// that was equal to another has a number (0100/D10).
    pub pinned_titles: Vec<String>,
    /// False when the holds could not be read again after the commit: the
    /// import stands, and the holds apply from the next start of the server.
    pub holds_in_force: bool,
}

/// Writes the records of a checked file into an empty office in one
/// transaction, with the office's own action record entries (FR-006,
/// FR-008).
pub trait OfficeWriter: Send + Sync {
    /// `now_ms` is the import time in Unix milliseconds.
    ///
    /// # Errors
    /// `OfficeNotEmpty` when the office holds a record by now, `Storage` when
    /// the write fails. Nothing is written then.
    fn write(&self, document: &OfficeDocument, now_ms: i64) -> Result<WriteOutcome, BackupError>;
}

/// The office's own rules that a file is checked against.
pub trait OfficeRules: Send + Sync {
    /// The kinds of record that the office already holds; empty for an empty
    /// office.
    ///
    /// # Errors
    /// `Storage` when a store cannot be read.
    fn kinds_present(&self) -> Result<Vec<&'static str>, BackupError>;

    /// Checks every record of a structurally checked file against the
    /// constructors and validators of the office, without touching a path
    /// (FR-004). `now_ms` is the check time in Unix milliseconds.
    ///
    /// # Errors
    /// The `Refusal` of the first record that the office would refuse.
    fn check(&self, document: &OfficeDocument, now_ms: i64) -> Result<(), Refusal>;

    /// The office's current stored text of every carried setting, for the
    /// preview to show only the settings that a file changes.
    ///
    /// # Errors
    /// `Storage` when the settings cannot be read.
    fn current_settings(&self) -> Result<Settings, BackupError>;
}

/// The action record of the backup requests: counts and the titles of the
/// pinned memory entries, never another value.
pub trait BackupRecorder: Send + Sync {
    /// # Errors
    /// `Storage` when the entry cannot be written.
    fn record_export(&self, counts: &Counts, memory: &MemorySummary) -> Result<(), BackupError>;

    /// One `import` entry with the result `refused` and the reason's name,
    /// for a file that the preview refused (FR-008). The reason never holds a
    /// value of the file.
    ///
    /// # Errors
    /// `Storage` when the entry cannot be written.
    fn record_import_refused(&self, reason: &str) -> Result<(), BackupError>;
}
