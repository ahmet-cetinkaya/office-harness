// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{Actor, Timestamp};

use super::AgentAction;

/// An action record entry that names no agent: the office itself is the
/// target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfficeActionEntry {
    pub actor: Actor,
    pub action: AgentAction,
    pub detail: Option<String>,
    pub at: Timestamp,
}
