// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the paths of an agent, a hook, and a terminal ask about archived
//! agents (0044 D10, D11): whether an agent is archived, or is being
//! archived now, and whether the caller could have acted on it at its last
//! place.

use std::path::PathBuf;
use std::sync::Arc;

use agent_application::common::errors::ApplicationError;
use agent_application::queries::list_agents::ListAgentsHandler;
use hierarchy_application::{ArchivingList, HierarchyApplicationError, TreeQuery};
use hierarchy_domain::check_descendant;
use kernel::AgentId;
use serde_json::json;
use wire::{ErrorCode, Response};

/// The reason that every refusal on an archived agent names, which a window
/// reads in `error.fields.reason`.
pub(super) const ARCHIVED_REASON: &str = "archived";

#[derive(Clone)]
pub struct ArchiveGuard {
    archiving: ArchivingList,
    agents: ListAgentsHandler,
    tree: Arc<TreeQuery>,
}

impl ArchiveGuard {
    #[must_use]
    pub fn new(archiving: ArchivingList, agents: ListAgentsHandler, tree: Arc<TreeQuery>) -> Self {
        Self {
            archiving,
            agents,
            tree,
        }
    }

    /// True while the agent is archived, and while an archive that names it
    /// runs: nothing acts by or on it from the confirm to the write. An agent
    /// that does not exist is not archived; the rules behind refuse it.
    ///
    /// # Errors
    /// The text of a failed read.
    pub fn is_archived(&self, agent_id: AgentId) -> Result<bool, String> {
        if self.archiving.contains(agent_id) {
            return Ok(true);
        }
        match self.agents.handle_one(agent_id) {
            Ok(agent) => Ok(agent.is_archived()),
            Err(ApplicationError::NotFound(_)) => Ok(false),
            Err(error) => Err(error.to_string()),
        }
    }

    /// The working folder that the row of the agent records; `None` when the
    /// row records none.
    ///
    /// # Errors
    /// The text of a failed read.
    pub fn working_folder_of(&self, agent_id: AgentId) -> Result<Option<PathBuf>, String> {
        self.agents
            .handle_one(agent_id)
            .map(|agent| agent.working_folder)
            .map_err(|error| error.to_string())
    }

    /// True when the target is archived and 0002/FR-008 would let the caller
    /// act on it at its last place, so the refusal can name the archive
    /// instead of the subtree rule.
    ///
    /// # Errors
    /// The text of a failed read.
    pub fn is_archived_in_subtree(&self, caller: AgentId, target: AgentId) -> Result<bool, String> {
        if !self.is_archived(target)? {
            return Ok(false);
        }
        let read_failed = |error: HierarchyApplicationError| error.to_string();
        let mut rows = self.tree.store_snapshot().map_err(read_failed)?;
        rows.extend(self.tree.archived_rows().map_err(read_failed)?);
        Ok(check_descendant(&rows, caller, target).is_ok())
    }

    /// The archived agents below `target` that were archived in its set, which
    /// a permanent delete of `target` takes with it.
    ///
    /// # Errors
    /// The text of a failed read.
    pub fn archived_below(&self, target: AgentId) -> Result<Vec<AgentId>, String> {
        self.tree
            .archived_below(target)
            .map_err(|error| error.to_string())
    }
}

/// The text of a refusal that names the archive.
pub(super) fn archived_reason(agent_id: AgentId) -> String {
    format!("the agent {agent_id} is archived")
}

/// The answer to a request by or on an archived agent: `refused` with the
/// reason `archived`, as the person's requests answer.
pub(super) fn archived_refusal(request_id: u32, agent_id: AgentId) -> Response {
    Response::failure_with_fields(
        request_id,
        ErrorCode::Refused,
        archived_reason(agent_id),
        Some(json!({"reason": ARCHIVED_REASON})),
    )
}
