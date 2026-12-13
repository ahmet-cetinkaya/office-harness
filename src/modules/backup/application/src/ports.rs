// SPDX-License-Identifier: AGPL-3.0-or-later

use backup_domain::{Counts, OfficeDocument, Refusal, Settings};

use crate::error::BackupError;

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

/// Writes the records of a checked file into an empty office in one
/// transaction. Import (T9) extends it.
pub trait OfficeWriter: Send + Sync {
    /// # Errors
    /// `Storage` when the write fails; nothing is then written.
    fn write(&self, document: &OfficeDocument) -> Result<Counts, BackupError>;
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

/// The action record of the backup requests: counts only, never a value.
pub trait BackupRecorder: Send + Sync {
    /// # Errors
    /// `Storage` when the entry cannot be written.
    fn record_export(&self, counts: &Counts) -> Result<(), BackupError>;
}
