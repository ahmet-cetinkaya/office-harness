// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::common::errors::PortError;
use crate::common::models::StoredCeoGuide;

/// Where the office keeps the CEO guide that the person saved (0073 D1). No
/// saved guide means the default guide.
pub trait CeoGuideStore: Send + Sync {
    /// # Errors
    /// `Storage`, also for a stored row that this build cannot read.
    fn find(&self) -> Result<Option<StoredCeoGuide>, PortError>;

    /// Replaces the saved guide.
    ///
    /// # Errors
    /// `Storage`.
    fn save(&self, guide: &StoredCeoGuide) -> Result<(), PortError>;

    /// Removes the saved guide.
    ///
    /// # Errors
    /// `Storage`.
    fn delete(&self) -> Result<(), PortError>;
}
