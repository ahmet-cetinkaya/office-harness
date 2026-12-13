// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::AgentId;

/// The `compacting` note that the office sends for a session that does not
/// report its own compaction. It changes no status and blocks no typing.
pub trait CompactingNote: Send + Sync {
    fn set(&self, agent: &AgentId, is_compacting: bool);
}
