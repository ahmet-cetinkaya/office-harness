// SPDX-License-Identifier: AGPL-3.0-or-later

use hierarchy_domain::{ArchivedRow, Team};

use crate::common::errors::HierarchyApplicationError;

/// The archived part of the office, in one read: the archived agents with
/// their last place, and the teams whose lead is archived (0044 D2, D3).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArchivedSnapshot {
    pub agents: Vec<ArchivedRow>,
    pub teams: Vec<Team>,
}

/// Where the archive use cases read the archived agents and teams. The active
/// tree comes from `HierarchyStore::snapshot`, which leaves them out.
pub trait ArchiveStore: Send + Sync {
    /// # Errors
    /// `Storage` when the read fails.
    fn archived(&self) -> Result<ArchivedSnapshot, HierarchyApplicationError>;
}
