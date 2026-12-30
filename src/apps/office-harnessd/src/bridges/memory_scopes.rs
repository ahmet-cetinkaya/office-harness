// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashSet;
use std::sync::Arc;

use agent_application::common::interfaces::ProjectStore;
use hierarchy_application::queries::tree::TreeQuery;
use hierarchy_domain::TeamId;
use kernel::{AgentId, ProjectId};
use memory_application::services::{DeleteFault, DeleteScopes, MeaningEntries};
use memory_domain::Scope;
use serde_json::{Map, Value, json};
use wire::{ErrorCode, Request, Response};

use super::MemoryNews;
use crate::bootstrap::ServerLog;

pub const EXPECTED_ENTRIES_FIELD: &str = "expected_memory_entries";
const COUNT_CHANGED: &str = "the number of memory entries that go with it changed";
const TEAM_DELETE: &str = "team.delete";
const PROJECT_DELETE: &str = "project.delete";
const AGENT_DELETE: &str = "agent.delete";

/// Takes the memory of a project or a team along when the office deletes it
/// (0100/FR-007, D5).
pub struct MemoryScopes {
    deletes: DeleteScopes,
    meaning: Arc<MeaningEntries>,
    tree: Arc<TreeQuery>,
    projects: Arc<dyn ProjectStore>,
    news: MemoryNews,
    log: ServerLog,
}

/// What a request deletes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeleteTarget {
    Team(String),
    Project(String),
    /// An archived agent: the archived teams that it and the agents of its
    /// set lead go with it (0044/FR-007).
    Agent(AgentId),
}

impl DeleteTarget {
    /// The target of a delete request; `None` for every other request and for
    /// one that names nothing, which the handler behind refuses.
    fn of(request: &Request) -> Option<Self> {
        let named = |field: &str| named_text(&request.fields, field);
        match request.kind.as_str() {
            TEAM_DELETE => named("team_id").map(Self::Team),
            PROJECT_DELETE => named("project_id").map(Self::Project),
            AGENT_DELETE => named("agent_id")
                .and_then(|id| AgentId::from_uuid_text(&id))
                .map(Self::Agent),
            _ => None,
        }
    }

    /// The one target that the fields name.
    #[must_use]
    pub fn named_in(fields: &Map<String, Value>) -> Option<Self> {
        if fields.len() != 1 {
            return None;
        }
        named_text(fields, "team_id")
            .map(Self::Team)
            .or_else(|| named_text(fields, "project_id").map(Self::Project))
            .or_else(|| {
                named_text(fields, "agent_id")
                    .and_then(|id| AgentId::from_uuid_text(&id))
                    .map(Self::Agent)
            })
    }
}

/// Keeps the scopes of a running delete closed. When it drops, the entries of
/// the scopes that are gone go too, and the others open again.
pub struct DeleteTurn<'scopes> {
    scopes: &'scopes MemoryScopes,
    closed: Vec<Scope>,
}

impl MemoryScopes {
    #[must_use]
    pub fn new(
        (deletes, meaning): (DeleteScopes, Arc<MeaningEntries>),
        tree: Arc<TreeQuery>,
        projects: Arc<dyn ProjectStore>,
        news: MemoryNews,
        log: ServerLog,
    ) -> Self {
        Self {
            deletes,
            meaning,
            tree,
            projects,
            news,
            log,
        }
    }

    #[must_use]
    pub fn deletes(&self) -> &DeleteScopes {
        &self.deletes
    }

    /// Checks the number of entries that the delete request names and closes
    /// its scopes; `None` for a request that deletes no project or team. A
    /// request that names no number passes only without entries.
    ///
    /// # Errors
    /// The answer to the request; then nothing is closed.
    pub fn begin_delete(&self, request: &Request) -> Result<Option<DeleteTurn<'_>>, Response> {
        let Some(target) = DeleteTarget::of(request) else {
            return Ok(None);
        };
        let internal = |error: String| Response::failure(request.id, ErrorCode::Internal, error);
        let closed = self.scopes_of(&target).map_err(internal)?;
        let expected = match request.fields.get(EXPECTED_ENTRIES_FIELD) {
            None | Some(Value::Null) => 0,
            Some(number) => number
                .as_u64()
                .and_then(|number| usize::try_from(number).ok())
                .ok_or_else(|| {
                    let message = format!("{EXPECTED_ENTRIES_FIELD} is not a whole number");
                    Response::failure(request.id, ErrorCode::Invalid, message)
                })?,
        };
        match self.deletes.begin(&closed, expected) {
            Ok(()) => Ok(Some(DeleteTurn {
                scopes: self,
                closed,
            })),
            Err(DeleteFault::CountChanged { current }) => Err(Response::failure_with_fields(
                request.id,
                ErrorCode::Conflict,
                COUNT_CHANGED,
                Some(json!({"memory_entry_count": current})),
            )),
            Err(DeleteFault::Memory(error)) => Err(internal(error.to_string())),
        }
    }

    /// How many entries a delete of the target takes, 0 for a request that
    /// deletes no project or team.
    ///
    /// # Errors
    /// The text of a failed read.
    pub fn entries_taken_by(&self, request: &Request) -> Result<usize, String> {
        let Some(target) = DeleteTarget::of(request) else {
            return Ok(0);
        };
        self.deletes
            .count(&self.scopes_of(&target)?)
            .map_err(|error| error.to_string())
    }

    /// The scopes that go with the target.
    ///
    /// # Errors
    /// The text of a failed read.
    pub fn scopes_of(&self, target: &DeleteTarget) -> Result<Vec<Scope>, String> {
        match target {
            DeleteTarget::Team(id) => Ok(TeamId::from_uuid_text(id)
                .map(team_scope)
                .into_iter()
                .collect()),
            DeleteTarget::Project(id) => Ok(ProjectId::from_uuid_text(id)
                .map(project_scope)
                .into_iter()
                .collect()),
            DeleteTarget::Agent(id) => {
                let read_failed =
                    |error: hierarchy_application::HierarchyApplicationError| error.to_string();
                let mut leads = self.tree.archived_below(*id).map_err(read_failed)?;
                leads.push(*id);
                let teams = self.tree.archived_teams().map_err(read_failed)?;
                Ok(teams
                    .iter()
                    .filter(|team| {
                        team.lead_agent_id()
                            .is_some_and(|lead| leads.contains(&lead))
                    })
                    .map(|team| team_scope(team.id()))
                    .collect())
            }
        }
    }

    /// Removes the entries that a stop in the middle of a delete left. It
    /// removes nothing when it cannot read which scopes exist.
    pub fn sweep(&self) {
        let swept = self.existing().and_then(|existing| {
            self.deletes
                .sweep(&existing)
                .map_err(|error| error.to_string())
        });
        match swept {
            Ok(0) => {}
            Ok(count) => self.log.info(&format!(
                "memory entries of deleted projects and teams removed: {count}"
            )),
            Err(error) => self
                .log
                .error(&format!("the memory was not swept: {error}")),
        }
    }

    /// After an archive: the vectors of the teams that went with it go too
    /// (0120/FR-006).
    pub fn forget_archived(&self) {
        let forgotten = self.open().and_then(|open| {
            self.meaning
                .forget_outside(&open)
                .map_err(|error| error.to_string())
        });
        if let Err(error) = forgotten {
            self.log.error(&format!(
                "the vectors of an archived team are left: {error}"
            ));
        }
    }

    /// Every project and every team, without those of archived leads.
    fn open(&self) -> Result<Vec<Scope>, String> {
        let tree = self.tree.snapshot().map_err(|error| error.to_string())?;
        let projects = self.projects.list().map_err(|error| error.to_string())?;
        Ok(tree
            .teams
            .iter()
            .map(|team| team_scope(team.id()))
            .chain(projects.iter().map(|project| project_scope(project.id)))
            .collect())
    }

    /// Every project and every team, those of archived leads included.
    fn existing(&self) -> Result<HashSet<Scope>, String> {
        let teams = self.tree.every_team().map_err(|error| error.to_string())?;
        let projects = self.projects.list().map_err(|error| error.to_string())?;
        Ok(teams
            .iter()
            .map(|team| team_scope(team.id()))
            .chain(projects.iter().map(|project| project_scope(project.id)))
            .collect())
    }

    fn end_delete(&self, closed: &[Scope]) {
        let gone: Vec<Scope> = match self.existing() {
            Ok(existing) => closed
                .iter()
                .filter(|scope| !existing.contains(scope))
                .cloned()
                .collect(),
            Err(error) => {
                self.log
                    .error(&format!("the memory waits for the next start: {error}"));
                Vec::new()
            }
        };
        if let Err(error) = self.deletes.end(closed, &gone) {
            self.log
                .error(&format!("the memory waits for the next start: {error}"));
        }
        for scope in &gone {
            self.news.removed(scope);
        }
    }
}

impl Drop for DeleteTurn<'_> {
    fn drop(&mut self) {
        self.scopes.end_delete(&self.closed);
    }
}

pub(super) fn team_scope(id: TeamId) -> Scope {
    Scope::team(id.as_uuid_text())
}

pub(super) fn project_scope(id: ProjectId) -> Scope {
    Scope::project(id.as_uuid_text())
}

fn named_text(fields: &Map<String, Value>, field: &str) -> Option<String> {
    fields.get(field).and_then(Value::as_str).map(str::to_owned)
}

#[cfg(test)]
#[path = "memory_scopes.tests.rs"]
mod tests;
