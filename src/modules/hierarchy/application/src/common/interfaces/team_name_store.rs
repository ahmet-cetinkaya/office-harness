// SPDX-License-Identifier: AGPL-3.0-or-later

use hierarchy_domain::entities::TeamId;
use hierarchy_domain::value_objects::TeamName;

use crate::common::errors::HierarchyApplicationError;
use crate::common::interfaces::TreeExclusion;

/// Where a team's new name is written.
pub trait TeamNameStore: Send + Sync {
    /// Writes the name and its case-free key in one statement. The caller
    /// holds the tree exclusion across its check and this write.
    ///
    /// # Errors
    /// `Storage` when the write fails.
    fn rename_team_held(
        &self,
        exclusion: &TreeExclusion<'_>,
        team_id: TeamId,
        name: &TeamName,
    ) -> Result<(), HierarchyApplicationError>;
}
