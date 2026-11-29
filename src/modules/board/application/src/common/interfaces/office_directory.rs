// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashSet;

use crate::common::errors::BoardApplicationError;

/// What the office knows about the agents and the projects that a card may
/// name. The host answers it; the board keeps both only as ids in text.
pub trait OfficeDirectory: Send + Sync {
    /// # Errors
    /// `Storage` when the office cannot be read.
    fn agent_exists(&self, id: &str) -> Result<bool, BoardApplicationError>;

    /// # Errors
    /// `Storage` when the office cannot be read.
    fn project_exists(&self, id: &str) -> Result<bool, BoardApplicationError>;

    /// The ids of every agent of the office, a temp included.
    ///
    /// # Errors
    /// `Storage` when the office cannot be read.
    fn live_agent_ids(&self) -> Result<HashSet<String>, BoardApplicationError>;

    /// The ids of every project of the office.
    ///
    /// # Errors
    /// `Storage` when the office cannot be read.
    fn live_project_ids(&self) -> Result<HashSet<String>, BoardApplicationError>;
}
