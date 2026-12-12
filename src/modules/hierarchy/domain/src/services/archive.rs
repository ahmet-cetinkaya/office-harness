// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::ArchiveSetId;

use crate::services::tree_rules::TreeRow;

/// One archived agent as storage holds it: its last place (the place columns
/// the archive leaves as they were) and the set it was archived in (0044 D2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchivedRow {
    pub row: TreeRow,
    pub set_id: ArchiveSetId,
}
