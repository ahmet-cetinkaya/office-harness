// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;

use agent_domain::value_objects::SessionId;
use kernel::AgentId;

use crate::common::errors::PortError;
use crate::common::models::{SessionNameChange, SessionNameWrite, StoredSessionName};

/// The names of the sessions (0102 D1). The name belongs to the session that
/// a run holds: its task session, or the chain of runs that continue each
/// other, which all have the same name.
pub trait SessionNameStore: Send + Sync {
    /// The name of the session that the run holds; `None` for an unknown run.
    ///
    /// # Errors
    /// `Storage`.
    fn name_of(&self, run_id: SessionId) -> Result<Option<StoredSessionName>, PortError>;

    /// The names of all runs of the agent.
    ///
    /// # Errors
    /// `Storage`.
    fn names_of_agent(
        &self,
        agent_id: AgentId,
    ) -> Result<HashMap<SessionId, StoredSessionName>, PortError>;

    /// Checks the giver of the current name and writes the new one as one
    /// step (0102/FR-009).
    ///
    /// # Errors
    /// `NotFound` for an unknown run; `Storage`.
    fn rename(
        &self,
        run_id: SessionId,
        change: &SessionNameChange,
    ) -> Result<SessionNameWrite, PortError>;

    /// Notes that the CLI shows `shown`. False when the session has another
    /// name by now, which stays unmarked.
    ///
    /// # Errors
    /// `Storage`.
    fn mark_in_cli(&self, run_id: SessionId, shown: &str) -> Result<bool, PortError>;
}
