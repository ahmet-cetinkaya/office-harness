// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, OnceLock, Weak};

use agent_domain::value_objects::SessionId;
use kernel::AgentId;

/// The names that a continue gives to a CLI that does not show them yet
/// (0102 D5c).
pub trait ContinueNames: Send + Sync {
    /// The name to pass when the session of `run_id` continues, or `None`
    /// when it has none, when the CLI shows it, or when it cannot be read: a
    /// name never stops a start.
    fn name_to_give(&self, run_id: SessionId) -> Option<String>;

    /// The new run `run_id` started with its name on the command line.
    fn given(&self, agent_id: AgentId, run_id: SessionId);
}

/// The names before the host connects them, which it does before it serves a
/// request. Until then a continue passes no name. The names use the launcher
/// that holds this, so the link back is weak.
#[derive(Default)]
pub struct LateContinueNames {
    inner: OnceLock<Weak<dyn ContinueNames>>,
}

impl LateContinueNames {
    /// The host connects once; a second call has nothing to change.
    pub fn connect(&self, names: &Arc<dyn ContinueNames>) {
        let _ = self.inner.set(Arc::downgrade(names));
    }
}

impl ContinueNames for LateContinueNames {
    fn name_to_give(&self, run_id: SessionId) -> Option<String> {
        self.inner.get()?.upgrade()?.name_to_give(run_id)
    }

    fn given(&self, agent_id: AgentId, run_id: SessionId) {
        if let Some(names) = self.inner.get().and_then(Weak::upgrade) {
            names.given(agent_id, run_id);
        }
    }
}
