// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::common::errors::PortError;
use crate::common::models::OfficeActionEntry;

/// Where the use cases write an action record entry that names no agent, such
/// as a change of the office-wide CEO guide. The host app implements it with
/// the audit module.
pub trait OfficeActionRecorder: Send + Sync {
    /// # Errors
    /// `Storage` when the entry cannot be written.
    fn record(&self, entry: &OfficeActionEntry) -> Result<(), PortError>;
}
