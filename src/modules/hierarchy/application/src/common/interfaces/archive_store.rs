// SPDX-License-Identifier: AGPL-3.0-or-later

use hierarchy_domain::{ArchivedRow, Hold, RestoredPlace, Team};
use kernel::{AgentId, ArchiveSetId, Timestamp};

use crate::common::errors::HierarchyApplicationError;
use crate::common::interfaces::TreeExclusion;

/// The archived part of the office, in one read: the archived agents with
/// their last place, and the teams whose lead is archived (0044 D2, D3).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArchivedSnapshot {
    pub agents: Vec<ArchivedRow>,
    pub teams: Vec<Team>,
}

/// What one archive writes: the marks of every agent of the set and the holds
/// that the agents keep (0044 D5, D6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveWrite {
    pub agent_ids: Vec<AgentId>,
    pub archived_at: Timestamp,
    pub set_id: ArchiveSetId,
    pub kept_holds: Vec<Hold>,
}

/// What one restore writes: the place of every restored agent, whose marks
/// clear with it (0044 D8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreWrite {
    pub places: Vec<RestoredPlace>,
}

/// Where the archive use cases read and write the archived agents and teams.
/// The active tree comes from `HierarchyStore::snapshot`, which leaves them
/// out.
pub trait ArchiveStore: Send + Sync {
    /// # Errors
    /// `Storage` when the read fails.
    fn archived(&self) -> Result<ArchivedSnapshot, HierarchyApplicationError>;

    /// Writes the whole archive in one transaction: the marks, the status
    /// `stopped`, and the kept holds. The caller holds the tree exclusion
    /// across its check and this write; the guard is the proof.
    ///
    /// # Errors
    /// `Storage` when the write fails; nothing is half-written.
    fn write_archive_held(
        &self,
        exclusion: &TreeExclusion<'_>,
        write: &ArchiveWrite,
    ) -> Result<(), HierarchyApplicationError>;

    /// Clears the marks and writes the places of the restored agents in one
    /// transaction. The status stays `stopped`, and no hold changes. The
    /// caller holds the tree exclusion across its check and this write.
    ///
    /// # Errors
    /// `Storage` when the write fails; nothing is half-written.
    fn write_restore_held(
        &self,
        exclusion: &TreeExclusion<'_>,
        write: &RestoreWrite,
    ) -> Result<(), HierarchyApplicationError>;

    /// Removes the teams whose lead is one of `lead_agent_ids`, with their
    /// membership rows, in one transaction: a permanent delete takes the
    /// archived team of a deleted lead with it (0044 D9). The caller holds the
    /// tree exclusion.
    ///
    /// # Errors
    /// `Storage` when the write fails; nothing is half-written.
    fn delete_teams_led_by_held(
        &self,
        exclusion: &TreeExclusion<'_>,
        lead_agent_ids: &[AgentId],
    ) -> Result<(), HierarchyApplicationError>;
}
