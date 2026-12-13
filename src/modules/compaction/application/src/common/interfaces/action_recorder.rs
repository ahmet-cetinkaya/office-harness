// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{Actor, AgentId};

use crate::common::models::CompactionAction;

/// The action record, written by the host.
pub trait ActionRecorder: Send + Sync {
    fn record(&self, agent: &AgentId, actor: Actor, kind: CompactionAction, detail: &str);
}
