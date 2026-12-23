// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use agent_domain::entities::{AdditionsRecord, Agent};
use agent_domain::errors::AgentError;
use agent_domain::services::temp_name;
use agent_domain::value_objects::{
    AgentCommand, AgentWorktree, DisplayName, MachineId, Objective, OfficeAdditions, ProjectId,
    TempMark,
};
use kernel::{Actor, AgentId};

use crate::commands::set_persona::storable_persona;
use crate::common::action_journal::ActionJournal;
use crate::common::actor_scope::ActorScope;
use crate::common::additions_input::AdditionsInput;
use crate::common::approval_scope::ApprovalScope;
use crate::common::briefing_text_gate::BriefingTextGate;
use crate::common::command_line::split_command;
use crate::common::errors::ApplicationError;
use crate::common::interfaces::{
    AdditionsStore, AgentStore, Clock, CreatedWorktree, ProjectStore, SettingsStore,
    WorktreeCreate, WorktreeManager,
};
use crate::common::lookup::require_project;
use crate::common::models::AgentAction;

#[derive(Debug, Clone)]
pub struct CreateAgentRequest {
    pub name: String,
    pub command: String,
    /// Empty or absent means the project folder.
    pub working_folder: Option<PathBuf>,
    pub project_id: Option<ProjectId>,
    /// Absent means no additions.
    pub additions: Option<AdditionsInput>,
    /// Present asks for the agent's own branch and worktree (0010).
    pub worktree: Option<OwnWorktree>,
    /// Present makes the agent a temp (0020).
    pub temp: Option<NewTemp>,
    /// The persona as typed; absent or blank means none (0068 D6).
    pub persona: Option<String>,
}

/// The temp choice of a create: the objective as entered and who asks. The
/// caller names the creator, so an agent-made create never reads as the user's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewTemp {
    pub objective: String,
    pub creator: Actor,
    /// The schedule's name at the run, for a temp that a schedule creates.
    pub creator_label: Option<String>,
    /// The name of the agent that made that schedule; `None` for the person.
    pub creator_maker: Option<String>,
    /// Present makes the handler name the temp `<base> <n>` (0034 D6) and
    /// ignore the request's name; the number is the lowest free one, and a
    /// name conflict at the insert tries the next.
    pub name_base: Option<String>,
}

/// Tries of a numbered name before the create gives up with the conflict.
const NAME_TRIES: usize = 10;

/// Held from the count of temps to the insert of the new one, so two creates
/// at once cannot both take the last place under the cap (0020 D3). Clones
/// share one lock.
#[derive(Clone, Default)]
pub struct TempCapLock(Arc<Mutex<()>>);

impl TempCapLock {
    fn hold(&self) -> MutexGuard<'_, ()> {
        // The lock guards no data, so a poisoned lock is safe to reuse.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The own worktree choice of a create (0010 FR-002). Absent fields take
/// the chosen folder's base and the free branch name of now.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OwnWorktree {
    pub base: Option<String>,
    pub branch_name: Option<String>,
}

/// The text when no git worktree service is attached or none can be used.
pub const NEEDS_REPOSITORY: &str = "own worktree needs a git repository";

/// Creates an agent that never ran, so it shows `stopped` (`agent.create`,
/// FR-012). With a temp choice the agent is a temp, counted against the temp
/// cap (0020).
#[derive(Clone)]
pub struct CreateAgentHandler {
    agents: Arc<dyn AgentStore>,
    projects: Arc<dyn ProjectStore>,
    additions: Arc<dyn AdditionsStore>,
    clock: Arc<dyn Clock>,
    settings: Arc<dyn SettingsStore>,
    journal: ActionJournal,
    machine_id: MachineId,
    temp_cap_lock: TempCapLock,
    gate: BriefingTextGate,
    /// Absent refuses every own-worktree create.
    worktrees: Option<Arc<dyn WorktreeManager>>,
}

impl CreateAgentHandler {
    #[must_use]
    #[allow(
        clippy::too_many_arguments,
        reason = "one store or rule per argument, wired once at startup"
    )]
    pub fn new(
        agents: Arc<dyn AgentStore>,
        projects: Arc<dyn ProjectStore>,
        additions: Arc<dyn AdditionsStore>,
        clock: Arc<dyn Clock>,
        settings: Arc<dyn SettingsStore>,
        journal: ActionJournal,
        machine_id: MachineId,
        gate: BriefingTextGate,
    ) -> Self {
        Self {
            agents,
            projects,
            additions,
            clock,
            settings,
            journal,
            machine_id,
            temp_cap_lock: TempCapLock::default(),
            gate,
            worktrees: None,
        }
    }

    /// Attaches the git worktree service, so a create can ask for an own
    /// worktree (0010).
    #[must_use]
    pub fn with_worktrees(mut self, worktrees: Arc<dyn WorktreeManager>) -> Self {
        self.worktrees = Some(worktrees);
        self
    }

    /// # Errors
    /// `Invalid` naming the field at fault, `NotFound` for an unknown project,
    /// and `Conflict` when another agent has the name, ignoring case. A
    /// malformed addition is `Invalid` and creates nothing. An own worktree
    /// that cannot be made creates nothing either: no agent, branch, or
    /// folder is left (0010 FR-004). A temp with a bad objective is `Invalid`,
    /// and one past the temp cap is `Refused`; both create nothing (0020).
    pub fn handle(&self, request: CreateAgentRequest) -> Result<Agent, ApplicationError> {
        self.create(request, ApprovalScope::is_entered())
    }

    /// As [`Self::handle`] for the person's own create: the command and the
    /// working folder that the agent starts with are stored as the approved
    /// ones (0074 D10) when the actor is the person. The window's own creates
    /// get the same through [`ApprovalScope`]; the actor never implies this
    /// approval, so a create that an agent makes leaves them null.
    ///
    /// # Errors
    /// As [`Self::handle`].
    pub fn handle_approved(&self, request: CreateAgentRequest) -> Result<Agent, ApplicationError> {
        self.create(request, true)
    }

    fn create(
        &self,
        request: CreateAgentRequest,
        is_person_approved: bool,
    ) -> Result<Agent, ApplicationError> {
        let name = self.first_name(&request)?;
        let command = AgentCommand::parse(&request.command)?;
        // A command that cannot be split would fail every start.
        split_command(&command)?;
        let additions = request.additions.unwrap_or_default().into_additions()?;
        let temp = request.temp.as_ref().map(temp_mark).transpose()?;
        // Refused before any worktree is made. The insert replaces the text
        // again, because a secret may change until then (0096 D2).
        self.check_persona(request.persona.as_deref())?;
        if let Some(project_id) = request.project_id {
            require_project(&*self.projects, project_id)?;
        }
        let working_folder = request
            .working_folder
            .filter(|folder| !folder.as_os_str().is_empty());
        // A temp past the cap is refused before any worktree is made, so a
        // refusal costs no checkout and leaves no branch behind when the undo
        // fails. The check under the lock at the insert stays the one that
        // counts, because another create may take the last place between.
        if temp.is_some() && request.worktree.is_some() {
            self.require_room_for_temp()?;
        }
        let agent_id = AgentId::generate();
        let created = match &request.worktree {
            Some(own) => Some(self.make_worktree(
                agent_id,
                &name,
                working_folder.as_deref(),
                request.project_id,
                own,
            )?),
            None => None,
        };
        // A refused agent discards the worktree made for it.
        let mut agent = self.new_agent(
            agent_id,
            name,
            command,
            working_folder,
            request.project_id,
            created,
        )?;
        agent.temp = temp;
        let numbered = request
            .temp
            .as_ref()
            .and_then(|temp| temp.name_base.as_deref());
        if let Err(error) =
            self.insert_with_persona(&mut agent, numbered, request.persona.as_deref())
        {
            self.discard_worktree(&agent);
            return Err(error);
        }
        self.save_additions_or_undo_insert(&agent, additions)?;
        if is_person_approved && ActorScope::current() == Actor::User {
            self.approve_or_undo_insert(&agent)?;
        }
        if let Err(recording) = self.journal.record(agent.id, AgentAction::Create, None) {
            // A create the record cannot hold is undone whole, so the role
            // route that never learns the id leaves no agent, branch, or
            // folder behind.
            self.undo_insert(&agent);
            return Err(recording);
        }
        Ok(agent)
    }

    /// The agent the create stores. With an own worktree the working folder
    /// is the worktree's copy of the chosen folder (FR-002).
    fn new_agent(
        &self,
        agent_id: AgentId,
        name: DisplayName,
        command: AgentCommand,
        working_folder: Option<PathBuf>,
        project_id: Option<ProjectId>,
        created: Option<CreatedWorktree>,
    ) -> Result<Agent, ApplicationError> {
        let Some(created) = created else {
            return Ok(Agent::new(
                agent_id,
                name,
                command,
                working_folder,
                project_id,
                self.machine_id,
                self.clock.now(),
            )?);
        };
        let made = Agent::new(
            agent_id,
            name,
            command,
            Some(created.working_folder),
            project_id,
            self.machine_id,
            self.clock.now(),
        );
        match made {
            Ok(mut agent) => {
                agent.worktree = Some(created.worktree);
                Ok(agent)
            }
            Err(error) => {
                self.discard(&created.worktree);
                Err(error.into())
            }
        }
    }

    /// The name the create starts with: the request's, or the first free
    /// numbered name when the temp asks for one.
    fn first_name(&self, request: &CreateAgentRequest) -> Result<DisplayName, ApplicationError> {
        match request
            .temp
            .as_ref()
            .and_then(|temp| temp.name_base.as_deref())
        {
            Some(base) => self.free_numbered_name(base),
            None => Ok(DisplayName::parse("agent name", &request.name)?),
        }
    }

    fn free_numbered_name(&self, base: &str) -> Result<DisplayName, ApplicationError> {
        let agents = self.agents.list()?;
        Ok(temp_name(
            base,
            agents.iter().map(|agent| agent.name.as_str()),
        )?)
    }

    fn check_persona(&self, text: Option<&str>) -> Result<(), ApplicationError> {
        if let Some(text) = text {
            storable_persona(text, &self.gate.hold())?;
        }
        Ok(())
    }

    /// Stores the agent with its persona as the gate lets it be stored; the
    /// gate stays held until the insert is done. An agent with no persona has
    /// no briefing text to store, so it does not wait for the gate.
    fn insert_with_persona(
        &self,
        agent: &mut Agent,
        numbered_from: Option<&str>,
        persona: Option<&str>,
    ) -> Result<(), ApplicationError> {
        let Some(text) = persona else {
            return self.insert_agent(agent, numbered_from);
        };
        let held = self.gate.hold();
        agent.persona = storable_persona(text, &held)?;
        self.insert_agent(agent, numbered_from)
    }

    /// Stores the agent. A temp is counted against the cap under the lock,
    /// which stays held until the insert is done. A numbered name that
    /// another create took first is renamed to the next free number.
    fn insert_agent(
        &self,
        agent: &mut Agent,
        numbered_from: Option<&str>,
    ) -> Result<(), ApplicationError> {
        let _place = agent.temp.is_some().then(|| self.temp_cap_lock.hold());
        if agent.temp.is_some() {
            self.require_room_for_temp()?;
        }
        let tries = if numbered_from.is_some() {
            NAME_TRIES
        } else {
            1
        };
        let mut outcome = self.insert_once(agent);
        for _ in 1..tries {
            let (Err(ApplicationError::Conflict(_)), Some(base)) = (&outcome, numbered_from) else {
                break;
            };
            agent.name = self.free_numbered_name(base)?;
            outcome = self.insert_once(agent);
        }
        outcome
    }

    fn insert_once(&self, agent: &Agent) -> Result<(), ApplicationError> {
        self.agents.insert(agent).map_err(|error| {
            let taken = ApplicationError::from_insert(error, "agent name", agent.name.as_str());
            match taken {
                ApplicationError::Conflict(_) if self.is_name_of_archived(agent) => {
                    ApplicationError::Conflict(format!(
                        "agent name {} is used by an archived agent; restore or delete it first",
                        agent.name.as_str()
                    ))
                }
                other => other,
            }
        })
    }

    /// True when an archived agent holds the name of `agent` (0044 D13). A
    /// failed read counts as no: the plain refusal then stands.
    fn is_name_of_archived(&self, agent: &Agent) -> bool {
        let key = agent.name.uniqueness_key();
        self.agents.list().is_ok_and(|agents| {
            agents
                .iter()
                .any(|other| other.is_archived() && other.name.uniqueness_key() == key)
        })
    }

    /// Counts temps of every status, so an ended-but-not-yet-removed temp
    /// still holds its place.
    fn require_room_for_temp(&self) -> Result<(), ApplicationError> {
        let cap = self.settings.load()?.temp_cap;
        let temps = self
            .agents
            .list()?
            .iter()
            .filter(|agent| agent.temp.is_some())
            .count();
        if temps >= usize::try_from(cap).unwrap_or(usize::MAX) {
            return Err(AgentError::TempCapReached { cap }.into());
        }
        Ok(())
    }

    /// Makes the branch and the worktree from the chosen folder, which is
    /// the working folder or else the project's folder.
    fn make_worktree(
        &self,
        agent_id: AgentId,
        name: &DisplayName,
        working_folder: Option<&Path>,
        project_id: Option<ProjectId>,
        own: &OwnWorktree,
    ) -> Result<CreatedWorktree, ApplicationError> {
        let Some(worktrees) = &self.worktrees else {
            return Err(ApplicationError::Invalid(NEEDS_REPOSITORY.to_owned()));
        };
        let chosen = match (working_folder, project_id) {
            (Some(folder), _) => folder.to_path_buf(),
            (None, Some(project_id)) => require_project(&*self.projects, project_id)?.folder,
            (None, None) => return Err(AgentError::NoWorkingFolderOrProject.into()),
        };
        if !chosen.is_absolute() {
            return Err(AgentError::RelativePath {
                field: "working folder",
            }
            .into());
        }
        Ok(worktrees.create(&WorktreeCreate {
            folder: &chosen,
            agent_id,
            agent_name: name.as_str(),
            base: own.base.as_deref(),
            branch_name: own.branch_name.as_deref(),
            link_dependencies: self.links_dependencies()?,
        })?)
    }

    fn links_dependencies(&self) -> Result<bool, ApplicationError> {
        Ok(self.settings.load()?.worktree_dependency_links)
    }

    fn discard_worktree(&self, agent: &Agent) {
        if let Some(worktree) = &agent.worktree {
            self.discard(worktree);
        }
    }

    fn discard(&self, worktree: &AgentWorktree) {
        if let Some(worktrees) = &self.worktrees {
            worktrees.discard(worktree);
        }
    }

    /// The agent and its additions are one create: when the additions cannot
    /// be saved, the agent is removed, so no half-made agent stays behind.
    fn save_additions_or_undo_insert(
        &self,
        agent: &Agent,
        additions: OfficeAdditions,
    ) -> Result<(), ApplicationError> {
        let record = AdditionsRecord {
            additions,
            updated_at: agent.created_at,
        };
        let Err(saving) = self.additions.save(agent.id, &record) else {
            return Ok(());
        };
        self.undo_insert(agent);
        Err(saving.into())
    }

    /// The person's create stores its values as approved; when that fails the
    /// agent is removed, so no agent stays behind that the person never
    /// approved.
    fn approve_or_undo_insert(&self, agent: &Agent) -> Result<(), ApplicationError> {
        let Err(approving) = self.agents.approve_current(agent.id) else {
            return Ok(());
        };
        self.undo_insert(agent);
        Err(approving.into())
    }

    /// Removes a stored agent and its worktree. The failure that caused the
    /// undo is the one to report; a failed undo adds nothing the user can
    /// act on.
    fn undo_insert(&self, agent: &Agent) {
        let _ = self.agents.delete(agent.id);
        self.discard_worktree(agent);
    }
}

fn temp_mark(new: &NewTemp) -> Result<TempMark, AgentError> {
    Ok(TempMark {
        objective: Objective::new(&new.objective)?,
        creator: new.creator,
        creator_label: new.creator_label.clone(),
        creator_maker: new.creator_maker.clone(),
    })
}

#[cfg(test)]
#[path = "create_agent_handler.tests.rs"]
mod tests;
