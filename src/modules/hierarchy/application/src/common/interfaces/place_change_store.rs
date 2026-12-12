// SPDX-License-Identifier: AGPL-3.0-or-later

use hierarchy_domain::entities::TeamId;
use hierarchy_domain::{Hold, Team, TreeRow};

use crate::common::errors::HierarchyApplicationError;
use crate::common::interfaces::TreeExclusion;

/// What one change of place writes: the new place of every agent it moved,
/// every team whose project or lead changed, the team it deleted, and the
/// holds the moved agents keep (0040 D4, D5).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlaceChangeWrite {
    pub rows: Vec<TreeRow>,
    pub teams: Vec<Team>,
    pub deleted_team: Option<TeamId>,
    pub kept_holds: Vec<Hold>,
}

/// Where a change of place is written.
pub trait PlaceChangeStore: Send + Sync {
    /// Writes the whole change in one transaction. The caller holds the
    /// tree exclusion across its check and this write; the guard is the
    /// proof.
    ///
    /// # Errors
    /// `Storage` when the write fails; nothing is half-written.
    fn write_place_change_held(
        &self,
        exclusion: &TreeExclusion<'_>,
        write: &PlaceChangeWrite,
    ) -> Result<(), HierarchyApplicationError>;
}
