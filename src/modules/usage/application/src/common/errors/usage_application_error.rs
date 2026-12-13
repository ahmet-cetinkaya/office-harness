// SPDX-License-Identifier: AGPL-3.0-or-later

use thiserror::Error;

/// What a usage store call can fail with.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum UsageApplicationError {
    #[error("usage storage failed: {message}")]
    Storage {
        message: String,
        /// The disk is full, read-only, or gone, so retrying does not help.
        is_disk_failure: bool,
    },
    /// The period or the time zone puts a boundary outside the supported dates.
    #[error("the time is out of range")]
    TimeOutOfRange,
}
