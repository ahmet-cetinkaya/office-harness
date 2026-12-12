// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{Actor, ArchiveSetId, Timestamp};

/// When, by whom, and with which agents an agent was archived (0044). The
/// agent's place columns stay as its last place; this mark does not copy them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArchiveMark {
    pub at: Timestamp,
    pub by: Actor,
    pub set_id: ArchiveSetId,
}
