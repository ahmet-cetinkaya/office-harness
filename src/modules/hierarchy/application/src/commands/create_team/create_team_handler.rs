// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use hierarchy_domain::value_objects::TeamName;
use hierarchy_domain::{Placement, Role, Team, check_placement, resolved_parent};
use kernel::{AgentId, ProjectId};

use crate::common::errors::HierarchyApplicationError;
use crate::common::interfaces::{ArchiveStore, HierarchyStore};
use crate::common::ports::{AgentCreator, AgentSeed, CreatorError, KnownProjects, TeamClock};

/// What `team.create` carries.
#[derive(Debug, Clone)]
pub struct CreateTeamRequest {
    pub name: String,
    pub project_id: Option<ProjectId>,
    /// The lead agent, already created by the agent module with no role.
    pub lead_agent_id: AgentId,
}

/// What `team.create` carries when the lead is a new agent: the contract's
/// `lead` object, created by the agent module as `agent.create` does.
#[derive(Debug, Clone)]
pub struct CreateTeamWithLeadRequest {
    pub name: String,
    pub project_id: Option<ProjectId>,
    pub lead: AgentSeed,
}

/// Creates a team and places its lead under the CEO (FR-002). One write: the
/// team row and the lead's place columns go together or not at all.
pub struct CreateTeamHandler {
    store: Arc<dyn HierarchyStore>,
    clock: Arc<dyn TeamClock>,
    creator: Option<Arc<dyn AgentCreator>>,
    /// Where the archived agents are read, so an archived agent does not
    /// become the lead of a second team (0044 D2).
    archive: Option<Arc<dyn ArchiveStore>>,
    /// Where the project of a team without a lead is checked; with a lead,
    /// the create of the lead checks it.
    projects: Option<Arc<dyn KnownProjects>>,
}

impl CreateTeamHandler {
    #[must_use]
    pub fn new(store: Arc<dyn HierarchyStore>, clock: Arc<dyn TeamClock>) -> Self {
        Self {
            store,
            clock,
            creator: None,
            archive: None,
            projects: None,
        }
    }

    /// Attaches the archive, which a lead named by id is read against.
    #[must_use]
    pub fn with_archive(mut self, archive: Arc<dyn ArchiveStore>) -> Self {
        self.archive = Some(archive);
        self
    }

    /// Attaches the projects, which a team without a lead is checked against.
    #[must_use]
    pub fn with_projects(mut self, projects: Arc<dyn KnownProjects>) -> Self {
        self.projects = Some(projects);
        self
    }

    /// The agent module's create, which a team with a new lead needs.
    #[must_use]
    pub fn with_creator(mut self, creator: Arc<dyn AgentCreator>) -> Self {
        self.creator = Some(creator);
        self
    }

    /// # Errors
    /// `Refused` when the lead is archived: its last place stays as the
    /// archive left it. `Invalid` for a bad name; `Conflict` when the name is
    /// taken or the lead already leads another team; `Invalid` when the placement breaks
    /// another tree rule, naming the reason.
    pub fn handle(&self, request: &CreateTeamRequest) -> Result<Team, HierarchyApplicationError> {
        let name = self.free_name(&request.name)?;
        let team = Team::new(
            name,
            request.project_id,
            request.lead_agent_id,
            self.clock.now(),
        );
        // The archive is read under the exclusion an archive writes under,
        // so none can commit between the check and the team write.
        let exclusion = self.store.tree_exclusion();
        self.refuse_archived_lead(request.lead_agent_id)?;
        let snapshot = self.store.snapshot()?;
        // The lead is checked against the current tree first, so a refusal
        // writes nothing.
        let placement = lead_placement(&team, request.lead_agent_id);
        check_placement(&snapshot.rows, placement)
            .map_err(HierarchyApplicationError::from_place)?;
        let parent = resolved_parent(&snapshot.rows, placement);
        self.store
            .save_team_and_place_lead_held(&exclusion, &team, parent)?;
        Ok(team)
    }

    /// Creates the lead agent, then the team as `handle` does (the
    /// contract's `lead` object). The name and the lead's place are checked
    /// before the agent exists, so a refused team creates no agent; a team
    /// write that fails afterwards removes the new lead again.
    ///
    /// # Errors
    /// As `handle`, plus the agent module's own refusal of the lead, and
    /// `Storage` when no agent creator is attached.
    pub fn handle_with_new_lead(
        &self,
        request: CreateTeamWithLeadRequest,
    ) -> Result<Team, HierarchyApplicationError> {
        let creator = self.creator.as_ref().ok_or_else(|| {
            HierarchyApplicationError::Storage("no agent creator is attached".to_owned())
        })?;
        let name = self.free_name(&request.name)?;
        // The lead does not exist yet, so the check uses a stand-in id.
        let stand_in = Team::new(name, request.project_id, None, self.clock.now());
        check_placement(
            &self.store.snapshot()?.rows,
            lead_placement(&stand_in, AgentId::generate()),
        )
        .map_err(HierarchyApplicationError::from_place)?;
        let lead_agent_id = creator
            .create(request.lead)
            .map_err(CreatorError::into_application)?;
        self.handle(&CreateTeamRequest {
            name: request.name,
            project_id: request.project_id,
            lead_agent_id,
        })
        .map_err(|failure| remove_lead(creator.as_ref(), lead_agent_id, failure))
    }

    /// Creates a team without a lead (0098); a lead and members are added
    /// after it.
    ///
    /// # Errors
    /// `Invalid` for a bad name, `Conflict` for a taken one, `NotFound` for a
    /// project that does not exist, and `Storage` when a read or the write
    /// fails.
    pub fn handle_without_lead(
        &self,
        name: &str,
        project_id: Option<ProjectId>,
    ) -> Result<Team, HierarchyApplicationError> {
        let exclusion = self.store.tree_exclusion();
        let name = self.free_name(name)?;
        self.require_known_project(project_id)?;
        let team = Team::new(name, project_id, None, self.clock.now());
        self.store
            .save_team_and_place_lead_held(&exclusion, &team, None)?;
        Ok(team)
    }

    fn require_known_project(
        &self,
        project_id: Option<ProjectId>,
    ) -> Result<(), HierarchyApplicationError> {
        let Some(project_id) = project_id else {
            return Ok(());
        };
        let projects = self.projects.as_ref().ok_or_else(|| {
            HierarchyApplicationError::Storage("no project list is attached".to_owned())
        })?;
        if projects
            .exists(project_id)
            .map_err(HierarchyApplicationError::Storage)?
        {
            Ok(())
        } else {
            Err(HierarchyApplicationError::NotFound(
                "the project does not exist".to_owned(),
            ))
        }
    }

    fn refuse_archived_lead(
        &self,
        lead_agent_id: AgentId,
    ) -> Result<(), HierarchyApplicationError> {
        let Some(archive) = &self.archive else {
            return Ok(());
        };
        let archived = archive.archived()?.agents;
        match archived
            .iter()
            .find(|row| row.row.agent_id == lead_agent_id)
        {
            Some(row) => Err(HierarchyApplicationError::Refused(format!(
                "{} is archived; restore it first",
                row.row.name
            ))),
            None => Ok(()),
        }
    }

    fn free_name(&self, text: &str) -> Result<TeamName, HierarchyApplicationError> {
        let name = TeamName::parse(text)?;
        if let Some(message) = self.store.taken_team_name_message(&name)? {
            return Err(HierarchyApplicationError::Conflict(message));
        }
        Ok(name)
    }
}

/// The place a team's lead takes: under the CEO, leading this team.
fn lead_placement(team: &Team, lead_agent_id: AgentId) -> Placement {
    Placement {
        agent_id: lead_agent_id,
        role: Role::Lead,
        parent_agent_id: None,
        team_id: Some(team.id()),
    }
}

/// Removes the new lead after the team failed. The team failure is the one
/// to report; when the removal fails too, the leftover agent is named so
/// the user can find and delete it.
fn remove_lead(
    creator: &dyn AgentCreator,
    lead_agent_id: AgentId,
    failure: HierarchyApplicationError,
) -> HierarchyApplicationError {
    match creator.remove(lead_agent_id) {
        Ok(()) => failure,
        Err(removal) => HierarchyApplicationError::Storage(format!(
            "{failure}; the new lead {lead_agent_id} could not be removed either: {}",
            removal.message
        )),
    }
}

#[cfg(test)]
#[path = "create_team_handler.tests.rs"]
mod tests;
