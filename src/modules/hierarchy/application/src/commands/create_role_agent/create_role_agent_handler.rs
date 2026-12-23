// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use hierarchy_domain::entities::{Team, TeamId};
use hierarchy_domain::{Placement, Role, check_placement, parent_in_team, resolved_parent};
use kernel::AgentId;

use crate::commands::place_change::place_and_record;
use crate::common::errors::HierarchyApplicationError;
use crate::common::interfaces::{ArchiveStore, HierarchyStore, TreeExclusion};
use crate::common::ports::{AgentCreator, AgentSeed, CreatorError, PlaceChangeJournal};

/// Why a project that differs from the team's is refused (A6).
const PROJECT_IS_TEAMS_MESSAGE: &str =
    "a member's or lead's project is its team's project; send no project_id or the team's";

/// What `agent.create` with a `role` object carries (FR-003): the agent's
/// own fields as a seed, plus the place it asks for in the tree.
#[derive(Debug, Clone)]
pub struct CreateRoleAgentRequest {
    pub seed: AgentSeed,
    pub role: Role,
    pub parent_agent_id: Option<AgentId>,
    pub team_id: Option<TeamId>,
}

/// Creates an agent and gives it its place in the tree in one step
/// (`agent.create` with `role`, FR-003). An agent the tree cannot place
/// leaves nothing behind.
pub struct CreateRoleAgentHandler {
    store: Arc<dyn HierarchyStore>,
    creator: Arc<dyn AgentCreator>,
    /// Where the archived teams are read, so a lead is not placed over the
    /// archived team of another lead (0044 D2).
    archive: Option<Arc<dyn ArchiveStore>>,
    /// Where the members that an arriving lead takes over are recorded.
    journal: Option<Arc<dyn PlaceChangeJournal>>,
}

impl CreateRoleAgentHandler {
    #[must_use]
    pub fn new(store: Arc<dyn HierarchyStore>, creator: Arc<dyn AgentCreator>) -> Self {
        Self {
            store,
            creator,
            archive: None,
            journal: None,
        }
    }

    /// Attaches the archive, which a lead for a team that is gone is read
    /// against.
    #[must_use]
    pub fn with_archive(mut self, archive: Arc<dyn ArchiveStore>) -> Self {
        self.archive = Some(archive);
        self
    }

    /// Attaches the record of the members that an arriving lead takes over.
    #[must_use]
    pub fn with_journal(mut self, journal: Arc<dyn PlaceChangeJournal>) -> Self {
        self.journal = Some(journal);
        self
    }

    /// # Errors
    /// `Invalid` naming the broken place rule: a second CEO, a parent that
    /// is not in the tree, or a role that cannot sit under that parent.
    /// `Conflict` when the team asked for already holds its lead. `Refused`
    /// for a lead whose team is archived, and `NotFound` for a lead whose
    /// team does not exist. The
    /// `InvalidInput`, `NotFoundInput`, `ConflictInput`, or `Storage` of the
    /// agent module's own refusal or failure, keeping its message.
    ///
    /// The caller holds the tree exclusion across this call, so a concurrent
    /// placement cannot join the tree between the check and the create+place
    /// (the subtree handlers' hold pattern, FR-006, FR-007): two callers
    /// racing for the last CEO seat see one tree.
    pub fn handle(
        &self,
        request: CreateRoleAgentRequest,
        // The caller's held exclusion; the parameter keeps the guard alive
        // for the whole body without a second, never-returning take.
        _tree: &TreeExclusion<'_>,
    ) -> Result<AgentId, HierarchyApplicationError> {
        let snapshot = self.store.snapshot()?;
        // A member named by its team takes the parent that the team gives
        // (0098); one named by its parent takes the parent's team (A6), which
        // wins over whatever team the caller sent.
        let joins_by_team = request.role == Role::Member
            && request.parent_agent_id.is_none()
            && request.team_id.is_some();
        if request.role == Role::Lead || joins_by_team {
            self.require_active_team(request.team_id, &snapshot.teams)?;
        }
        let parent_agent_id = match request.team_id {
            Some(team_id) if joins_by_team => parent_in_team(&snapshot.rows, team_id),
            _ => request.parent_agent_id,
        };
        let team_id = match request.role {
            Role::Member if !joins_by_team => member_team(&snapshot.rows, parent_agent_id)?,
            Role::Member | Role::Lead => request.team_id,
            Role::Ceo => None,
        };
        refuse_temp_without_lead(&request.seed, &snapshot.teams, team_id)?;
        // The place is refused before anything is created, so a refused
        // create leaves no agent behind. The agent does not exist yet and
        // cannot collide with a row, so the check's id is a stand-in.
        let placement = Placement {
            agent_id: AgentId::generate(),
            role: request.role,
            parent_agent_id,
            team_id,
        };
        check_placement(&snapshot.rows, placement)
            .map_err(HierarchyApplicationError::from_place)?;
        let seed = with_team_project(request.seed, &snapshot.teams, team_id)?;
        let agent_id = self
            .creator
            .create(seed)
            .map_err(CreatorError::into_application)?;
        match place_and_record(
            self.store.as_ref(),
            self.journal.as_deref(),
            agent_id,
            request.role,
            resolved_parent(
                &snapshot.rows,
                Placement {
                    agent_id,
                    ..placement
                },
            ),
            team_id,
        ) {
            Ok(()) => Ok(agent_id),
            // The placement failure is the one to report; the removal is
            // only the cleanup. When the cleanup also fails, the agent
            // stays behind unplaced, so its failure rides along in the
            // message and the user can find and delete the leftover.
            Err(placing) => Err(self.remove_or_absorb(agent_id, placing)),
        }
    }

    /// A lead takes the seat of an active team only: the seat of an archived
    /// team stays with its archived lead, whom a restore needs it for (0044
    /// FR-004). A lead without a team is left to the place rules.
    fn require_active_team(
        &self,
        team_id: Option<TeamId>,
        active_teams: &[Team],
    ) -> Result<(), HierarchyApplicationError> {
        let Some(team_id) = team_id else {
            return Ok(());
        };
        if active_teams.iter().any(|team| team.id() == team_id) {
            return Ok(());
        }
        let archived_team = match &self.archive {
            Some(archive) => archive
                .archived()?
                .teams
                .into_iter()
                .find(|team| team.id() == team_id),
            None => None,
        };
        Err(match archived_team {
            Some(team) => HierarchyApplicationError::Refused(format!(
                "the team {} is archived; restore its lead first",
                team.name().display()
            )),
            None => HierarchyApplicationError::NotFound(format!(
                "team {} was not found",
                team_id.as_uuid_text()
            )),
        })
    }

    /// Removes the created agent again; when that cleanup fails too, the
    /// placement failure gains the cleanup's text instead of losing it.
    fn remove_or_absorb(
        &self,
        agent_id: AgentId,
        placing: HierarchyApplicationError,
    ) -> HierarchyApplicationError {
        let Err(removal) = self.creator.remove(agent_id) else {
            return placing;
        };
        if let HierarchyApplicationError::Storage(reason) = &placing {
            // Place failures are `Storage` by the store contract, so the
            // cleanup text rides in the same payload.
            return HierarchyApplicationError::Storage(format!(
                "{reason}; the unplaced agent {agent_id} could not be removed either: {}",
                removal.message
            ));
        }
        placing
    }
}

/// A temp needs a lead in its team: it would end under the CEO, where its end
/// could take the team or its members with it (0098).
fn refuse_temp_without_lead(
    seed: &AgentSeed,
    teams: &[Team],
    team_id: Option<TeamId>,
) -> Result<(), HierarchyApplicationError> {
    let joins_team_without_lead = teams
        .iter()
        .any(|team| Some(team.id()) == team_id && team.lead_agent_id().is_none());
    if seed.temp.is_some() && joins_team_without_lead {
        return Err(HierarchyApplicationError::Refused(
            "a temp cannot join a team without a lead; add a lead first".to_owned(),
        ));
    }
    Ok(())
}

/// The seed with its team's project, when the team has one: a member's or
/// lead's project is its team's project, and an empty working folder then
/// means that project's folder (A6, 0001 A6). Without this, a member
/// created with no folder was refused for having neither. A project the
/// client names that is not the team's is refused, so the client never
/// believes the agent got a project that the server then replaced.
fn with_team_project(
    seed: AgentSeed,
    teams: &[Team],
    team_id: Option<TeamId>,
) -> Result<AgentSeed, HierarchyApplicationError> {
    let Some(team) = team_id.and_then(|id| teams.iter().find(|team| team.id() == id)) else {
        return Ok(seed);
    };
    let team_project = team.project_id();
    if seed
        .project_id
        .is_some_and(|sent| Some(sent) != team_project)
    {
        return Err(HierarchyApplicationError::InvalidInput(
            PROJECT_IS_TEAMS_MESSAGE.to_owned(),
        ));
    }
    Ok(AgentSeed {
        project_id: team_project.or(seed.project_id),
        ..seed
    })
}

/// The team a member joins: its lead's team. A member without a lead, or
/// under a lead with no team, has no place.
fn member_team(
    rows: &[hierarchy_domain::TreeRow],
    parent_agent_id: Option<AgentId>,
) -> Result<Option<TeamId>, hierarchy_domain::HierarchyError> {
    let parent = parent_agent_id.ok_or(hierarchy_domain::HierarchyError::LeadMissing)?;
    rows.iter()
        .find(|row| row.agent_id == parent)
        .map(|row| row.team_id)
        .ok_or(hierarchy_domain::HierarchyError::ParentNotFound)
}

#[cfg(test)]
#[path = "create_role_agent_handler.tests.rs"]
mod tests;
