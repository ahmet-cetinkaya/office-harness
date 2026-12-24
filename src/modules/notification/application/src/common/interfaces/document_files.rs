// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashSet;

use crate::common::errors::NotificationApplicationError;

/// Where the bytes of the kept documents live: one file for each document id,
/// readable by the owner only (0107/FR-003).
pub trait DocumentFiles: Send + Sync {
    /// Writes the file whole, in place of an earlier one of the same id. A
    /// failed write leaves no part of the new content.
    ///
    /// # Errors
    /// `Storage`.
    fn write(&self, document_id: &str, content: &[u8]) -> Result<(), NotificationApplicationError>;

    /// The whole file, or `None` when there is none. Another entry in its
    /// place, such as a folder or a link, is no file.
    ///
    /// # Errors
    /// `Storage`.
    fn read(&self, document_id: &str) -> Result<Option<Vec<u8>>, NotificationApplicationError>;

    /// Removes the file. A missing one is no error.
    ///
    /// # Errors
    /// `Storage`.
    fn remove(&self, document_id: &str) -> Result<(), NotificationApplicationError>;

    /// Removes every document file whose id is not in `kept`. How many went.
    ///
    /// # Errors
    /// `Storage`.
    fn sweep(&self, kept: &HashSet<String>) -> Result<usize, NotificationApplicationError>;
}
