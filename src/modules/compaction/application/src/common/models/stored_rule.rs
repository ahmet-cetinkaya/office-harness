// SPDX-License-Identifier: AGPL-3.0-or-later

use compaction_domain::Rule;
use kernel::Timestamp;

/// The rule row of one agent as kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredRule {
    pub rule: Rule,
    /// The reason that the latest session of the agent showed for no reading.
    pub share_blocked: Option<String>,
    pub updated_at: Timestamp,
}
