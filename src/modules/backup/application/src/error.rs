// SPDX-License-Identifier: AGPL-3.0-or-later

use backup_domain::Refusal;
use thiserror::Error;

/// What a backup request can answer instead of its result.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum BackupError {
    /// Two records of one kind would share a name once the secret
    /// placeholders are nameless (SC-017); both are named.
    #[error(
        "two {kind} would have the name \"{first}\" ignoring case: \"{first}\" and \"{second}\""
    )]
    NameCollision {
        kind: &'static str,
        first: String,
        second: String,
    },
    #[error("the file would have {size_bytes} bytes; the limit is {limit_bytes} bytes")]
    TooLarge {
        limit_bytes: usize,
        size_bytes: usize,
    },
    #[error("the office could not be read or recorded: {0}")]
    Storage(String),
    /// A file that an import refuses whole (FR-004); the refusal never holds
    /// a value of the file.
    #[error("{0}")]
    Refused(Refusal),
    /// The office already holds records, so an import writes nothing (FR-005);
    /// each kind that exists is named.
    #[error("the office is not empty; it already holds: {}", .0.join(", "))]
    OfficeNotEmpty(Vec<&'static str>),
    #[error("no import with this id; it ended, was confirmed, or was never made")]
    UnknownImport,
    #[error("no export with this id; it ended or was never made")]
    UnknownExport,
    #[error("the export has no chunk with this index")]
    ChunkOutOfRange,
}

impl From<Refusal> for BackupError {
    fn from(refusal: Refusal) -> Self {
        Self::Storage(refusal.to_string())
    }
}
