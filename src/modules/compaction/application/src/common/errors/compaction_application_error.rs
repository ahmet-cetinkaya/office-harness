// SPDX-License-Identifier: AGPL-3.0-or-later

use thiserror::Error;

/// What a compaction use case can fail with.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum CompactionApplicationError {
    #[error("storage failure: {message}")]
    Storage {
        message: String,
        /// True when the disk, not the request, is at fault.
        is_disk_failure: bool,
    },
}

impl CompactionApplicationError {
    #[must_use]
    pub const fn is_disk_failure(&self) -> bool {
        matches!(
            self,
            Self::Storage {
                is_disk_failure: true,
                ..
            }
        )
    }
}
