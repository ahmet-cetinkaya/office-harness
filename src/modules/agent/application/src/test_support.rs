// SPDX-License-Identifier: AGPL-3.0-or-later

//! In-memory fakes of the ports, shared by the unit tests.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use agent_domain::entities::{
    AdditionsRecord, Agent, DefinitionChange, DefinitionOutcome, Project, Session,
};
use agent_domain::enums::AgentStatus;
use agent_domain::services::Briefing;
use agent_domain::value_objects::{
    AgentCommand, AgentWorktree, ApprovedField, ApprovedSettings, ArchiveMark, DefinitionApproval,
    DefinitionWrite, DisplayName, ExitResult, MachineId, OwnChange, PendingValue, ProjectId,
    SessionId, Settings, TaskSessionId, TaskText,
};
use kernel::{Actor, AgentId, ArchiveSetId, Timestamp};

use crate::commands::continue_session::ContinueSessionHandler;
use crate::commands::create_agent::CreateAgentHandler;
use crate::commands::delete_agent::DeleteAgentHandler;
use crate::commands::end_session::EndSessionHandler;
use crate::commands::rename_session::{RenameSessionHandler, RenameSessionStores};
use crate::commands::restore_system_prompt::RestoreSystemPromptHandler;
use crate::commands::resume_agent::ResumeAgentHandler;
use crate::commands::set_expert_mode::SetExpertModeHandler;
use crate::commands::set_keep_awake::SetKeepAwakeHandler;
use crate::commands::set_office_additions::SetOfficeAdditionsHandler;
use crate::commands::set_persona::SetPersonaHandler;
use crate::commands::set_system_prompt::SetSystemPromptHandler;
use crate::commands::set_task_text::SetTaskTextHandler;
use crate::commands::sleep_agent::SleepAgentHandler;
use crate::commands::start_agent::StartAgentHandler;
use crate::commands::start_new_task::StartNewTaskHandler;
use crate::commands::stop_agent::StopAgentHandler;
use crate::commands::update_definition::UpdateDefinitionHandler;
use crate::common::action_journal::ActionJournal;
use crate::common::briefing_start::BriefingStart;
use crate::common::briefing_text_gate::BriefingTextGate;
use crate::common::errors::{ApplicationError, PortError, ProjectInUse, TerminalHostError};
use crate::common::hook_options_gate::StatusOptionsOffer;
use crate::common::interfaces::{
    ActionRecorder, AdditionsStore, AgentStore, BriefingQueue, Briefings, CliAdapter, CliAdapters,
    Clock, CreatedWorktree, FailureReporter, Presence, ProcessProbe, ProjectStore, SessionKeys,
    SessionNameStore, SessionProcessStore, SessionStore, SessionTracking, SettingsStore, SleepGate,
    StatusCommandRunner, SystemPromptWrite, TerminalHost, WorktreeCreate, WorktreeError,
    WorktreeInfo, WorktreeManager, WorktreeStatus,
};
use crate::common::models::{
    AgentActionEntry, BriefingView, CliVersion, GivenBriefing, PrepareLaunch, PreparedLaunch,
    ProbeError, ProcessKind, SessionCommand, SessionNameChange, SessionNameWrite, SessionNaming,
    SessionPlan, SessionProcess, SignIn, StartTerminal, StatusCommand, StatusHookStyle, StatusRun,
    StatusRunResult, StoredProcess, StoredSessionName, TrackedSession, TrackingRequest,
};
use crate::common::session_ender::SessionEnder;
use crate::common::session_launcher::{LauncherServices, SessionLauncher};
use crate::common::session_process_recorder::SessionProcessRecorder;
use crate::common::sign_in_check::SIGN_IN_TIMEOUT;
use crate::queries::get_office_additions::GetOfficeAdditionsHandler;
use crate::queries::list_sessions::ListSessionsHandler;

const NOW_MILLIS: i64 = 1_700_000_000_000;

fn locked<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[must_use]
pub fn absolute_folder(name: &str) -> PathBuf {
    std::env::temp_dir().join(name)
}

#[must_use]
pub fn project_named(name: &str) -> Project {
    Project::new(
        ProjectId::generate(),
        DisplayName::parse("project name", name).expect("name"),
        absolute_folder("project"),
    )
    .expect("project")
}

#[must_use]
pub fn agent_in_project(name: &str, project_id: ProjectId) -> Agent {
    Agent::new(
        AgentId::generate(),
        DisplayName::parse("agent name", name).expect("name"),
        AgentCommand::parse("claude").expect("command"),
        None,
        Some(project_id),
        MachineId::generate(),
        Timestamp::from_unix_millis(NOW_MILLIS),
    )
    .expect("agent")
}

#[derive(Default)]
pub struct MemoryAgents(Mutex<Vec<Agent>>, Mutex<HashMap<AgentId, ApprovedSettings>>);

impl MemoryAgents {
    #[must_use]
    pub fn all(&self) -> Vec<Agent> {
        locked(&self.0).clone()
    }

    /// Marks the agent archived, as the archive of the hierarchy module does.
    pub fn archive(&self, id: AgentId) {
        let mut agents = locked(&self.0);
        let agent = agents
            .iter_mut()
            .find(|agent| agent.id == id)
            .expect("an agent to archive");
        agent.archive = Some(ArchiveMark {
            at: Timestamp::from_unix_millis(NOW_MILLIS),
            by: Actor::User,
            set_id: ArchiveSetId::generate(),
        });
    }

    #[must_use]
    pub fn status_of(&self, id: AgentId) -> Option<AgentStatus> {
        locked(&self.0)
            .iter()
            .find(|agent| agent.id == id)
            .map(|agent| agent.status)
    }
}

impl AgentStore for MemoryAgents {
    fn insert(&self, agent: &Agent) -> Result<(), PortError> {
        let mut agents = locked(&self.0);
        let key = agent.name.uniqueness_key();
        if agents
            .iter()
            .any(|other| other.name.uniqueness_key() == key)
        {
            return Err(PortError::Duplicate {
                what: format!("agent {}", agent.name),
            });
        }
        agents.push(agent.clone());
        Ok(())
    }

    fn find(&self, id: AgentId) -> Result<Option<Agent>, PortError> {
        Ok(locked(&self.0).iter().find(|agent| agent.id == id).cloned())
    }

    fn list(&self) -> Result<Vec<Agent>, PortError> {
        Ok(self.all())
    }

    fn update_status(&self, id: AgentId, status: AgentStatus) -> Result<(), PortError> {
        let mut agents = locked(&self.0);
        let agent = agents
            .iter_mut()
            .find(|agent| agent.id == id)
            .ok_or_else(|| PortError::NotFound {
                what: format!("agent {id}"),
            })?;
        agent.status = status;
        Ok(())
    }

    fn update_task(&self, id: AgentId, task: Option<&TaskText>) -> Result<(), PortError> {
        let mut agents = locked(&self.0);
        let agent = agents
            .iter_mut()
            .find(|agent| agent.id == id)
            .ok_or_else(|| PortError::NotFound {
                what: format!("agent {id}"),
            })?;
        agent.task = task.cloned();
        Ok(())
    }

    fn write_persona(
        &self,
        id: AgentId,
        persona: Option<&agent_domain::value_objects::Persona>,
    ) -> Result<(), PortError> {
        let mut agents = locked(&self.0);
        let agent = agents
            .iter_mut()
            .find(|agent| agent.id == id)
            .ok_or_else(|| PortError::NotFound {
                what: format!("agent {id}"),
            })?;
        agent.persona = persona.cloned();
        Ok(())
    }

    fn write_system_prompt(
        &self,
        id: AgentId,
        system_prompt: Option<&agent_domain::value_objects::SystemPrompt>,
    ) -> Result<SystemPromptWrite, PortError> {
        let mut agents = locked(&self.0);
        let agent = agents
            .iter_mut()
            .find(|agent| agent.id == id)
            .ok_or_else(|| PortError::NotFound {
                what: format!("agent {id}"),
            })?;
        if system_prompt.is_some() && !agent.is_expert_mode {
            return Ok(SystemPromptWrite::ExpertModeOff);
        }
        if system_prompt.is_none() && agent.system_prompt.is_none() {
            return Ok(SystemPromptWrite::NothingToClear);
        }
        let previous = std::mem::replace(&mut agent.system_prompt, system_prompt.cloned());
        Ok(SystemPromptWrite::Written { previous })
    }

    fn write_expert_mode(&self, id: AgentId, is_on: bool) -> Result<(), PortError> {
        let mut agents = locked(&self.0);
        let agent = agents
            .iter_mut()
            .find(|agent| agent.id == id)
            .ok_or_else(|| PortError::NotFound {
                what: format!("agent {id}"),
            })?;
        agent.is_expert_mode = is_on;
        Ok(())
    }

    fn write_keep_awake(&self, id: AgentId, is_on: bool) -> Result<(), PortError> {
        let mut agents = locked(&self.0);
        let agent = agents
            .iter_mut()
            .find(|agent| agent.id == id)
            .ok_or_else(|| PortError::NotFound {
                what: format!("agent {id}"),
            })?;
        agent.keep_awake = is_on;
        Ok(())
    }

    fn update_temp_objective(
        &self,
        id: AgentId,
        objective: &agent_domain::value_objects::Objective,
    ) -> Result<(), PortError> {
        let mut agents = locked(&self.0);
        let agent = agents
            .iter_mut()
            .find(|agent| agent.id == id)
            .ok_or_else(|| PortError::NotFound {
                what: format!("agent {id}"),
            })?;
        if let Some(temp) = agent.temp.as_mut() {
            temp.objective = objective.clone();
        }
        Ok(())
    }

    fn update_status_at_version(
        &self,
        id: AgentId,
        status: AgentStatus,
        version: u32,
    ) -> Result<bool, PortError> {
        let mut agents = locked(&self.0);
        let Some(agent) = agents
            .iter_mut()
            .find(|agent| agent.id == id && agent.definition_version == version)
        else {
            return Ok(false);
        };
        agent.status = status;
        Ok(true)
    }

    /// Does not fill the sessions' missing origins: agents and sessions are
    /// separate fakes, so only the database store covers that fill.
    fn update_definition(
        &self,
        current: &Agent,
        next: &Agent,
    ) -> Result<DefinitionOutcome, PortError> {
        let mut agents = locked(&self.0);
        let Some(position) = agents.iter().position(|agent| agent.id == current.id) else {
            return Ok(DefinitionOutcome::NotFound);
        };
        let stored = &agents[position];
        if stored.definition_version != current.definition_version {
            return Ok(DefinitionOutcome::VersionMoved);
        }
        let locked_fields: Vec<_> = current
            .changed_fields(next)
            .into_iter()
            .filter(|field| field.is_locked_by_status())
            .collect();
        if stored.status.locks_definition() && !locked_fields.is_empty() {
            return Ok(DefinitionOutcome::Locked(locked_fields));
        }
        let key = next.name.uniqueness_key();
        let is_taken = agents
            .iter()
            .any(|other| other.id != next.id && other.name.uniqueness_key() == key);
        if is_taken {
            return Ok(DefinitionOutcome::Taken);
        }
        let kept = &mut agents[position];
        kept.name = next.name.clone();
        kept.command = next.command.clone();
        kept.working_folder.clone_from(&next.working_folder);
        kept.project_id = next.project_id;
        kept.definition_version += 1;
        Ok(DefinitionOutcome::Kept(Box::new(kept.clone())))
    }

    fn update_definition_approved(
        &self,
        current: &Agent,
        next: &Agent,
        approval: &DefinitionApproval,
    ) -> Result<DefinitionWrite, PortError> {
        let outcome = self.update_definition(current, next)?;
        let mut dropped_pending = Vec::new();
        if matches!(outcome, DefinitionOutcome::Kept(_)) {
            let mut approved = locked(&self.1);
            let settings = approved.entry(current.id).or_default();
            for field in current
                .changed_fields(next)
                .into_iter()
                .filter_map(ApprovedField::from_definition)
            {
                apply_approval(settings, field, next, approval, &mut dropped_pending);
            }
        }
        Ok(DefinitionWrite {
            outcome,
            dropped_pending,
        })
    }

    fn approve_current(&self, id: AgentId) -> Result<(), PortError> {
        let agent = self.find(id)?.ok_or_else(|| PortError::NotFound {
            what: format!("agent {id}"),
        })?;
        let mut approved = locked(&self.1);
        let settings = approved.entry(id).or_default();
        settings.command = Some(agent.command.as_str().to_owned());
        settings.folder = Some(folder_text(&agent));
        settings.command_changed_by_agent = None;
        settings.folder_changed_by_agent = None;
        Ok(())
    }

    fn set_pending(
        &self,
        id: AgentId,
        change: OwnChange<'_>,
        item_id: &str,
    ) -> Result<(), PortError> {
        let pending = |value: &str| PendingValue {
            value: value.to_owned(),
            item_id: Some(item_id.to_owned()),
        };
        let mut approved = locked(&self.1);
        let settings = approved.entry(id).or_default();
        if let Some(command) = change.command {
            settings.pending_command = Some(pending(command));
        }
        if let Some(folder) = change.folder {
            settings.pending_folder = Some(pending(folder));
        }
        Ok(())
    }

    fn take_pending(
        &self,
        id: AgentId,
        field: ApprovedField,
    ) -> Result<Option<PendingValue>, PortError> {
        let mut approved = locked(&self.1);
        let settings = approved.entry(id).or_default();
        Ok(match field {
            ApprovedField::Command => settings.pending_command.take(),
            ApprovedField::WorkingFolder => settings.pending_folder.take(),
        })
    }

    fn clear_pending(&self, id: AgentId, field: ApprovedField) -> Result<bool, PortError> {
        Ok(self.take_pending(id, field)?.is_some())
    }

    fn approved_settings(&self, id: AgentId) -> Result<Option<ApprovedSettings>, PortError> {
        if self.find(id)?.is_none() {
            return Ok(None);
        }
        Ok(Some(locked(&self.1).get(&id).cloned().unwrap_or_default()))
    }

    fn delete(&self, id: AgentId) -> Result<(), PortError> {
        let mut agents = locked(&self.0);
        let before = agents.len();
        agents.retain(|agent| agent.id != id);
        if agents.len() == before {
            return Err(PortError::NotFound {
                what: format!("agent {id}"),
            });
        }
        Ok(())
    }
}

fn folder_text(agent: &Agent) -> String {
    agent
        .working_folder
        .as_ref()
        .map_or_default(|folder| folder.to_string_lossy().into_owned())
}

/// The approved columns of one changed field, as the database store writes
/// them.
fn apply_approval(
    settings: &mut ApprovedSettings,
    field: ApprovedField,
    next: &Agent,
    approval: &DefinitionApproval,
    dropped_pending: &mut Vec<ApprovedField>,
) {
    let (approved, mark, pending) = match field {
        ApprovedField::Command => (
            &mut settings.command,
            &mut settings.command_changed_by_agent,
            &mut settings.pending_command,
        ),
        ApprovedField::WorkingFolder => (
            &mut settings.folder,
            &mut settings.folder_changed_by_agent,
            &mut settings.pending_folder,
        ),
    };
    if approval.is_person_approved {
        *approved = Some(match field {
            ApprovedField::Command => next.command.as_str().to_owned(),
            ApprovedField::WorkingFolder => folder_text(next),
        });
        *mark = None;
        if pending.take().is_some() {
            dropped_pending.push(field);
        }
    } else if approval.agent_change.is_some() {
        *mark = approval.agent_change;
    }
}

pub struct MemoryProjects {
    projects: Mutex<Vec<Project>>,
    agents: Arc<MemoryAgents>,
}

impl MemoryProjects {
    #[must_use]
    pub fn new(agents: Arc<MemoryAgents>) -> Self {
        Self {
            projects: Mutex::new(Vec::new()),
            agents,
        }
    }

    #[must_use]
    pub fn all(&self) -> Vec<Project> {
        locked(&self.projects).clone()
    }
}

impl ProjectStore for MemoryProjects {
    fn insert(&self, project: &Project) -> Result<(), PortError> {
        let mut projects = locked(&self.projects);
        let key = project.name.uniqueness_key();
        if projects
            .iter()
            .any(|other| other.name.uniqueness_key() == key)
        {
            return Err(PortError::Duplicate {
                what: format!("project {}", project.name),
            });
        }
        projects.push(project.clone());
        Ok(())
    }

    fn find(&self, id: ProjectId) -> Result<Option<Project>, PortError> {
        Ok(locked(&self.projects)
            .iter()
            .find(|project| project.id == id)
            .cloned())
    }

    fn list(&self) -> Result<Vec<Project>, PortError> {
        Ok(self.all())
    }

    fn rename(&self, id: ProjectId, name: &DisplayName) -> Result<(), PortError> {
        let mut projects = locked(&self.projects);
        let key = name.uniqueness_key();
        if projects
            .iter()
            .any(|other| other.id != id && other.name.uniqueness_key() == key)
        {
            return Err(PortError::Duplicate {
                what: format!("project {name}"),
            });
        }
        let project = projects
            .iter_mut()
            .find(|project| project.id == id)
            .ok_or_else(|| PortError::NotFound {
                what: format!("project {id}"),
            })?;
        project.name = name.clone();
        Ok(())
    }

    fn set_folder(&self, id: ProjectId, current: &Path, folder: &Path) -> Result<bool, PortError> {
        let mut projects = locked(&self.projects);
        let project = projects
            .iter_mut()
            .find(|project| project.id == id)
            .ok_or_else(|| PortError::NotFound {
                what: format!("project {id}"),
            })?;
        if project.folder != current {
            return Ok(false);
        }
        project.folder = folder.to_path_buf();
        Ok(true)
    }

    fn delete(&self, id: ProjectId, team_names: &[String]) -> Result<(), PortError> {
        let users: Vec<String> = self
            .agents
            .all()
            .iter()
            .filter(|agent| agent.project_id == Some(id))
            .map(|agent| agent.name.to_string())
            .collect();
        let mut projects = locked(&self.projects);
        let name = projects
            .iter()
            .find(|project| project.id == id)
            .map(|project| project.name.to_string())
            .ok_or_else(|| PortError::NotFound {
                what: format!("project {id}"),
            })?;
        if !users.is_empty() || !team_names.is_empty() {
            return Err(PortError::ProjectInUse(ProjectInUse {
                project: name,
                agents: users,
                teams: team_names.to_vec(),
            }));
        }
        projects.retain(|project| project.id != id);
        Ok(())
    }
}

#[derive(Default)]
pub struct MemorySettings(Mutex<Settings>);

impl MemorySettings {
    #[must_use]
    pub fn current(&self) -> Settings {
        locked(&self.0).clone()
    }
}

impl SettingsStore for MemorySettings {
    fn load(&self) -> Result<Settings, PortError> {
        Ok(self.current())
    }

    fn save(&self, settings: &Settings) -> Result<(), PortError> {
        locked(&self.0).clone_from(settings);
        Ok(())
    }
}

/// Sessions in memory.
#[derive(Default)]
pub struct MemorySessions {
    rows: Mutex<Vec<Session>>,
    fails_next_insert: AtomicBool,
}

impl MemorySessions {
    /// Makes the next `insert` fail, once.
    pub fn fail_next_insert(&self) {
        self.fails_next_insert.store(true, Ordering::SeqCst);
    }

    #[must_use]
    pub fn all(&self) -> Vec<Session> {
        locked(&self.rows).clone()
    }
}

impl SessionStore for MemorySessions {
    fn insert(&self, session: &Session) -> Result<(), PortError> {
        if self.fails_next_insert.swap(false, Ordering::SeqCst) {
            return Err(PortError::Storage {
                message: "session insert failed".to_owned(),
                is_disk_failure: true,
            });
        }
        locked(&self.rows).push(session.clone());
        Ok(())
    }

    fn find(&self, id: SessionId) -> Result<Option<Session>, PortError> {
        Ok(locked(&self.rows)
            .iter()
            .find(|session| session.id == id)
            .cloned())
    }

    fn list_for_agent(&self, agent_id: AgentId) -> Result<Vec<Session>, PortError> {
        let mut sessions: Vec<Session> = locked(&self.rows)
            .iter()
            .filter(|session| session.agent_id == agent_id)
            .cloned()
            .collect();
        sessions.reverse();
        Ok(sessions)
    }

    fn latest_for_agent(&self, agent_id: AgentId) -> Result<Option<Session>, PortError> {
        Ok(self.list_for_agent(agent_id)?.into_iter().next())
    }

    fn set_cli_session_id(&self, id: SessionId, cli_session_id: &str) -> Result<(), PortError> {
        let mut sessions = locked(&self.rows);
        let session = sessions
            .iter_mut()
            .find(|session| session.id == id)
            .ok_or_else(|| PortError::NotFound {
                what: format!("session {id}"),
            })?;
        session.cli_session_id = Some(cli_session_id.to_owned());
        Ok(())
    }

    fn cli_session_id_exists(&self, cli_session_id: &str) -> Result<bool, PortError> {
        Ok(locked(&self.rows)
            .iter()
            .any(|session| session.cli_session_id.as_deref() == Some(cli_session_id)))
    }

    fn set_task_session_id(
        &self,
        id: SessionId,
        task_session_id: TaskSessionId,
    ) -> Result<(), PortError> {
        let mut sessions = locked(&self.rows);
        let session = sessions
            .iter_mut()
            .find(|session| session.id == id)
            .ok_or_else(|| PortError::NotFound {
                what: format!("session {id}"),
            })?;
        session.task_session_id = Some(task_session_id);
        Ok(())
    }

    fn running(&self) -> Result<Vec<Session>, PortError> {
        Ok(locked(&self.rows)
            .iter()
            .filter(|session| session.is_running())
            .cloned()
            .collect())
    }

    fn end_running(
        &self,
        agent_id: AgentId,
        result: &ExitResult,
        at: Timestamp,
    ) -> Result<bool, PortError> {
        let mut sessions = locked(&self.rows);
        let running = sessions
            .iter_mut()
            .find(|session| session.agent_id == agent_id && session.is_running());
        Ok(running
            .map(|session| session.end(result.clone(), at))
            .is_some())
    }
}

#[derive(Default)]
pub struct MemoryAdditions(Mutex<Vec<(AgentId, AdditionsRecord)>>);

impl AdditionsStore for MemoryAdditions {
    fn load(&self, agent_id: AgentId) -> Result<Option<AdditionsRecord>, PortError> {
        Ok(locked(&self.0)
            .iter()
            .find(|(id, _)| *id == agent_id)
            .map(|(_, record)| record.clone()))
    }

    fn save(&self, agent_id: AgentId, record: &AdditionsRecord) -> Result<(), PortError> {
        let mut rows = locked(&self.0);
        rows.retain(|(id, _)| *id != agent_id);
        rows.push((agent_id, record.clone()));
        Ok(())
    }
}

/// Reports nothing: the tests that need no background failure.
pub struct IgnoredFailures;

impl FailureReporter for IgnoredFailures {
    fn report(&self, _error: &PortError) {}

    fn note(&self, _message: &str) {}
}

/// Adapters that build recognizable command lines. A program named `generic`
/// cannot continue, a program named `tracked` learns its id after the
/// start, as `codex` does, a program named `versioned` needs version 1.6.1
/// and falls back to the general adapter below it, and a program named `signin` has a sign-in
/// status command and sign-in screen words (0019).
pub struct FakeAdapters;

/// The sign-in knowledge of the program named `signin`.
pub const FAKE_SIGN_IN: SignIn = SignIn {
    cli: "signin",
    status: Some(StatusCommand {
        arguments: &["auth", "status"],
        not_signed_in_words: &["not logged in"],
        key_variables: &["SIGNIN_API_KEY"],
        own_settings_example: "--settings <file>",
    }),
    screen_words: &["please sign in"],
};

/// The minimum version of the program named `versioned`.
pub const FAKE_MINIMUM_VERSION: CliVersion = CliVersion::new(1, 6, 1);

/// The longest session name of the program named `named`.
pub const FAKE_NAME_LIMIT: usize = 200;

struct FakeAdapter {
    supports_continue: bool,
    naming: SessionNaming,
    tracked_id: Option<&'static str>,
    /// The tracked CLI writes its session only at the first submit (`codex`).
    is_tracked_at_first_submit: bool,
    /// A CLI whose session the tracking never finds (`codex` before its
    /// first submit).
    is_untracked: bool,
    sign_in: SignIn,
    /// The program named `versioned` has a minimum version.
    minimum_version: Option<CliVersion>,
    quirk: Quirk,
}

/// What a fake adapter does that the plain one does not.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Quirk {
    None,
    /// The program named `checked` checks its stored sessions before a
    /// continue and takes the session name at its start, as `pi` does.
    ChecksPresence,
    /// The program named `chooser` chooses its own session, so its continue
    /// has no command line, and says why.
    ChoosesOwnSession,
    /// The adapter of `CliAdapters::general`: it starts with no session id.
    General,
    /// The program named `optioned` takes the status options on its command
    /// line, and refuses them for a command that holds `--own-hook`.
    RunOptions,
}

/// The argument that keeps the status options off the fake `optioned`.
pub const FAKE_OWN_HOOK_ARGUMENT: &str = "--own-hook";

/// What the fake `optioned` says when its command holds its own hook option.
pub const FAKE_OWN_HOOK_REASON: &str = "the command sets its own hook options";

/// The value that the fake host offers as the status options.
pub const FAKE_STATUS_OPTION_VALUE: &str = "hooks={}";

/// What the program named `chooser` says when it cannot continue.
pub const FAKE_OWN_SESSION_REASON: &str = "the command chooses its own session";

struct ImmediateTracking {
    id: &'static str,
    appears_at_first_submit: bool,
}

struct UnmatchedTracking;

impl SessionTracking for UnmatchedTracking {
    fn follow(self: Box<Self>, report: Box<dyn FnOnce(TrackedSession) + Send>) {
        report(TrackedSession::Unmatched("no session file".to_owned()));
    }
}

impl SessionTracking for ImmediateTracking {
    fn follow(self: Box<Self>, report: Box<dyn FnOnce(TrackedSession) + Send>) {
        report(TrackedSession::Found(self.id.to_owned()));
    }

    fn appears_at_first_submit(&self) -> bool {
        self.appears_at_first_submit
    }
}

fn command_line(plan: &SessionPlan<'_>, middle: &[&str], with_prompt: bool) -> SessionCommand {
    let mut arguments: Vec<String> = plan.fixed_arguments.to_vec();
    arguments.extend(plan.flags.iter().cloned());
    arguments.extend(middle.iter().map(|word| (*word).to_owned()));
    arguments.extend(plan.briefing_arguments.iter().cloned());
    if let Some(name) = plan.session_name {
        arguments.extend(["--name".to_owned(), name.to_owned()]);
    }
    let typed_input = plan
        .startup_prompt
        .filter(|_| with_prompt)
        .map(str::to_owned);
    SessionCommand {
        arguments,
        typed_input,
        names_session: plan.session_name.is_some(),
        ..SessionCommand::default()
    }
}

impl CliAdapter for FakeAdapter {
    fn supports_continue(&self) -> bool {
        self.supports_continue
    }

    fn new_session(&self, plan: &SessionPlan<'_>) -> SessionCommand {
        if self.tracked_id.is_some() || self.is_untracked || self.quirk == Quirk::General {
            return command_line(plan, &[], true);
        }
        let mut command = command_line(plan, &["--session-id", plan.proposed_cli_session_id], true);
        command.cli_session_id = Some(plan.proposed_cli_session_id.to_owned());
        command
    }

    fn continue_session(
        &self,
        plan: &SessionPlan<'_>,
        cli_session_id: &str,
    ) -> Option<SessionCommand> {
        (self.supports_continue && self.quirk != Quirk::ChoosesOwnSession)
            .then(|| command_line(plan, &["--resume", cli_session_id], false))
    }

    fn continue_refusal(&self, _plan: &SessionPlan<'_>) -> Option<String> {
        (self.quirk == Quirk::ChoosesOwnSession).then(|| FAKE_OWN_SESSION_REASON.to_owned())
    }

    fn checks_presence_before_continue(&self) -> bool {
        self.quirk == Quirk::ChecksPresence
    }

    fn track_new_session(
        &self,
        _request: &TrackingRequest<'_>,
    ) -> Option<Box<dyn SessionTracking>> {
        if self.is_untracked {
            return Some(Box::new(UnmatchedTracking));
        }
        self.tracked_id.map(|id| {
            Box::new(ImmediateTracking {
                id,
                appears_at_first_submit: self.is_tracked_at_first_submit,
            }) as Box<dyn SessionTracking>
        })
    }

    fn sign_in(&self) -> SignIn {
        self.sign_in
    }

    fn session_naming(&self) -> SessionNaming {
        self.naming
    }

    fn minimum_version(&self) -> Option<CliVersion> {
        self.minimum_version
    }

    fn status_hook_style(&self) -> StatusHookStyle {
        match self.quirk {
            Quirk::RunOptions => StatusHookStyle::RunOptions,
            _ => StatusHookStyle::None,
        }
    }

    fn status_options_refusal(
        &self,
        fixed_arguments: &[String],
        flags: &[String],
    ) -> Option<String> {
        fixed_arguments
            .iter()
            .chain(flags)
            .any(|argument| argument == FAKE_OWN_HOOK_ARGUMENT)
            .then(|| FAKE_OWN_HOOK_REASON.to_owned())
    }
}

/// A status command runner that runs nothing: it keeps each run and gives
/// the result set last, exit 0 by default.
pub struct FakeStatusCommands {
    runs: Mutex<Vec<StatusRun>>,
    result: Mutex<StatusRunResult>,
    /// The answer to a run of `--version`, version 1.9.1 by default.
    version_result: Mutex<StatusRunResult>,
    /// The answer to the features list without any option, exit 0 by default.
    plain_features_result: Mutex<StatusRunResult>,
}

impl Default for FakeStatusCommands {
    fn default() -> Self {
        Self {
            runs: Mutex::default(),
            result: Mutex::new(StatusRunResult::Ended {
                exit_code: Some(0),
                output: String::new(),
            }),
            version_result: Mutex::new(StatusRunResult::Ended {
                exit_code: Some(0),
                output: "1.9.1\n".to_owned(),
            }),
            plain_features_result: Mutex::new(StatusRunResult::Ended {
                exit_code: Some(0),
                output: String::new(),
            }),
        }
    }
}

impl FakeStatusCommands {
    /// The answer to the version check of every later start.
    pub fn answer_version_with(&self, result: StatusRunResult) {
        *locked(&self.version_result) = result;
    }

    #[must_use]
    pub fn runs(&self) -> Vec<StatusRun> {
        locked(&self.runs).clone()
    }

    pub fn answer_with(&self, result: StatusRunResult) {
        *locked(&self.result) = result;
    }

    /// The answer to the features list that carries no option.
    pub fn answer_plain_features_with(&self, result: StatusRunResult) {
        *locked(&self.plain_features_result) = result;
    }
}

impl StatusCommandRunner for FakeStatusCommands {
    fn run(&self, run: &StatusRun) -> StatusRunResult {
        locked(&self.runs).push(run.clone());
        let is_version_check = run.arguments == ["--version"];
        let is_plain_features = run.arguments == ["features", "list"];
        let answer = if is_version_check {
            &self.version_result
        } else if is_plain_features {
            &self.plain_features_result
        } else {
            &self.result
        };
        locked(answer).clone()
    }
}

impl CliAdapters for FakeAdapters {
    fn for_program(&self, program: &str) -> Arc<dyn CliAdapter> {
        Arc::new(FakeAdapter {
            supports_continue: program != "generic",
            naming: match program {
                "named" => SessionNaming::StartOption {
                    max_chars: FAKE_NAME_LIMIT,
                },
                "checked" => SessionNaming::StartOptionChecked {
                    max_chars: FAKE_NAME_LIMIT,
                },
                _ => SessionNaming::OfficeOnly,
            },
            tracked_id: matches!(program, "tracked" | "tracked-at-submit").then_some("tracked-id"),
            is_tracked_at_first_submit: program == "tracked-at-submit",
            is_untracked: program == "untracked",
            sign_in: if program == "signin" {
                FAKE_SIGN_IN
            } else {
                SignIn::default()
            },
            minimum_version: (program == "versioned").then_some(FAKE_MINIMUM_VERSION),
            quirk: match program {
                "checked" => Quirk::ChecksPresence,
                "chooser" => Quirk::ChoosesOwnSession,
                "optioned" => Quirk::RunOptions,
                _ => Quirk::None,
            },
        })
    }

    fn general(&self) -> Arc<dyn CliAdapter> {
        Arc::new(FakeAdapter {
            supports_continue: false,
            naming: SessionNaming::OfficeOnly,
            tracked_id: None,
            is_tracked_at_first_submit: false,
            is_untracked: false,
            sign_in: SignIn::default(),
            minimum_version: None,
            quirk: Quirk::General,
        })
    }
}

pub struct FixedClock;

impl Clock for FixedClock {
    fn now(&self) -> Timestamp {
        Timestamp::from_unix_millis(NOW_MILLIS)
    }
}

/// Keeps every entry; after `fail_from_now` it refuses every write.
#[derive(Default)]
pub struct RecordingRecorder {
    entries: Mutex<Vec<AgentActionEntry>>,
    is_failing: Mutex<bool>,
}

impl RecordingRecorder {
    #[must_use]
    pub fn entries(&self) -> Vec<AgentActionEntry> {
        locked(&self.entries).clone()
    }

    pub fn fail_from_now(&self) {
        *locked(&self.is_failing) = true;
    }
}

impl ActionRecorder for RecordingRecorder {
    fn record(&self, entry: &AgentActionEntry) -> Result<(), PortError> {
        if *locked(&self.is_failing) {
            return Err(PortError::Storage {
                message: "the record is full".to_owned(),
                is_disk_failure: true,
            });
        }
        locked(&self.entries).push(entry.clone());
        Ok(())
    }
}

/// A terminal host that starts nothing: it keeps the requests, and a command
/// whose program is in `unstartable` fails with a text.
#[derive(Default)]
pub struct FakeTerminals {
    started: Mutex<Vec<StartTerminal>>,
    prepared: Mutex<Vec<PrepareLaunch>>,
    stopped: Mutex<Vec<(AgentId, Duration)>>,
    unstartable: Mutex<Vec<String>>,
    batch_programs: Mutex<Vec<String>>,
    hook_arguments: Mutex<Vec<String>>,
    programs_without_name_option: Mutex<Vec<String>>,
    programs_without_snapshot_option: Mutex<Vec<String>>,
    instructions: Mutex<Vec<(SessionId, String)>>,
    refuses_instructions: Mutex<bool>,
    ended_on_its_own: Mutex<bool>,
    ignores_stop_requests: Mutex<bool>,
    refuses_stop_requests: Mutex<bool>,
    agents_with_waiting_retry: Mutex<Vec<AgentId>>,
}

impl FakeTerminals {
    #[must_use]
    pub fn started(&self) -> Vec<StartTerminal> {
        locked(&self.started).clone()
    }

    /// Every prepare request, so a test sees whether a credential was asked
    /// for.
    #[must_use]
    pub fn prepared(&self) -> Vec<PrepareLaunch> {
        locked(&self.prepared).clone()
    }

    #[must_use]
    pub fn stopped(&self) -> Vec<(AgentId, Duration)> {
        locked(&self.stopped).clone()
    }

    /// Every instructions file that was written, by its session.
    #[must_use]
    pub fn instructions(&self) -> Vec<(SessionId, String)> {
        locked(&self.instructions).clone()
    }

    /// From now on no instructions file can be written.
    pub fn refuse_instructions(&self) {
        *locked(&self.refuses_instructions) = true;
    }

    /// From now on a stop finds no running terminal, as when the child
    /// exited just before the request.
    pub fn end_children_on_their_own(&self) {
        *locked(&self.ended_on_its_own) = true;
    }

    /// The agent's run ended early and its retry waits, as the host holds it
    /// after an early exit with the status options.
    pub fn hold_retry_of(&self, agent_id: AgentId) {
        locked(&self.agents_with_waiting_retry).push(agent_id);
    }

    /// Whether the agent's retry still waits.
    #[must_use]
    pub fn has_waiting_retry(&self, agent_id: AgentId) -> bool {
        locked(&self.agents_with_waiting_retry).contains(&agent_id)
    }

    /// From now on a stop takes the whole grace period, as when the child
    /// ignores the request and is forced at the end.
    pub fn ignore_stop_requests(&self) {
        *locked(&self.ignores_stop_requests) = true;
    }

    /// From now on a stop fails, as when the child cannot be ended.
    pub fn refuse_stop_requests(&self) {
        *locked(&self.refuses_stop_requests) = true;
    }

    /// From now on a stop works again.
    pub fn accept_stop_requests(&self) {
        *locked(&self.refuses_stop_requests) = false;
    }

    pub fn make_unstartable(&self, program: &str) {
        locked(&self.unstartable).push(program.to_owned());
    }

    pub fn make_startable(&self, program: &str) {
        locked(&self.unstartable).retain(|unstartable| unstartable != program);
    }

    /// The program counts as a Windows batch script: arguments with `%` are
    /// refused.
    pub fn make_batch_script(&self, program: &str) {
        locked(&self.batch_programs).push(program.to_owned());
    }

    /// The program's version does not take the session name as a start
    /// option, as `claude` before 2.1.76 (0052 D2).
    pub fn take_no_name_option(&self, program: &str) {
        locked(&self.programs_without_name_option).push(program.to_owned());
    }

    /// The program's version does not take the option for new start
    /// instructions in a continued session, as `claude` before 2.1.257.
    pub fn take_no_snapshot_option(&self, program: &str) {
        locked(&self.programs_without_snapshot_option).push(program.to_owned());
    }

    /// From now on a prepared launch names these hook arguments, as for a
    /// CLI that gets the office settings file.
    pub fn give_hook_arguments(&self, arguments: &[&str]) {
        *locked(&self.hook_arguments) = arguments.iter().map(|word| (*word).to_owned()).collect();
    }
}

impl TerminalHost for FakeTerminals {
    fn prepare(&self, request: &PrepareLaunch) -> Result<PreparedLaunch, TerminalHostError> {
        locked(&self.prepared).push(request.clone());
        if locked(&self.unstartable).contains(&request.program) {
            return Err(TerminalHostError::Failed(format!(
                "the command {} was not found on the login PATH",
                request.program
            )));
        }
        Ok(PreparedLaunch {
            instructions_file: PathBuf::from(format!("/instructions/{}.md", request.session_id)),
            program: request.program.clone(),
            environment: request.environment_additions.clone(),
            is_batch_script: locked(&self.batch_programs).contains(&request.program),
            hook_arguments: locked(&self.hook_arguments).clone(),
            hook_note: None,
            takes_name_option: request.wants_name_option
                && !locked(&self.programs_without_name_option).contains(&request.program),
            takes_setting: request.setting_version.is_some()
                && !locked(&self.programs_without_snapshot_option).contains(&request.program),
        })
    }

    fn validate_arguments(
        &self,
        prepared: &PreparedLaunch,
        arguments: &[String],
    ) -> Result<(), TerminalHostError> {
        let unsafe_argument = arguments.iter().position(|argument| argument.contains('%'));
        match unsafe_argument {
            Some(index) if prepared.is_batch_script => Err(TerminalHostError::Refused(format!(
                "argument {index} contains '%', which a batch script cannot receive safely"
            ))),
            _ => Ok(()),
        }
    }

    fn write_instructions(
        &self,
        _agent_id: AgentId,
        session_id: SessionId,
        text: &str,
    ) -> Result<(), TerminalHostError> {
        if *locked(&self.refuses_instructions) {
            return Err(TerminalHostError::Failed("the disk is full".to_owned()));
        }
        locked(&self.instructions).push((session_id, text.to_owned()));
        Ok(())
    }

    fn start(&self, request: &StartTerminal) -> Result<(), TerminalHostError> {
        locked(&self.started).push(request.clone());
        Ok(())
    }

    fn stop(&self, agent_id: AgentId, grace: Duration) -> Result<(), TerminalHostError> {
        if *locked(&self.ended_on_its_own) {
            return Err(TerminalHostError::NotRunning);
        }
        if *locked(&self.refuses_stop_requests) {
            return Err(TerminalHostError::Failed(
                "the child ignored the end".to_owned(),
            ));
        }
        if *locked(&self.ignores_stop_requests) {
            thread::sleep(grace);
        }
        locked(&self.stopped).push((agent_id, grace));
        Ok(())
    }

    fn take_pending_retry(&self, agent_id: AgentId) -> bool {
        let mut waiting = locked(&self.agents_with_waiting_retry);
        let before = waiting.len();
        waiting.retain(|waiting_agent| *waiting_agent != agent_id);
        waiting.len() != before
    }
}

/// Session process rows in memory.
#[derive(Default)]
pub struct MemoryProcessStore {
    rows: Mutex<Vec<StoredProcess>>,
    limited: Mutex<Vec<SessionId>>,
}

impl MemoryProcessStore {
    #[must_use]
    pub fn rows(&self) -> Vec<StoredProcess> {
        locked(&self.rows).clone()
    }

    /// The sessions that were marked as over the helper limit.
    #[must_use]
    pub fn limited(&self) -> Vec<SessionId> {
        locked(&self.limited).clone()
    }
}

impl SessionProcessStore for MemoryProcessStore {
    fn insert_open(
        &self,
        session_id: SessionId,
        kind: ProcessKind,
        process: &SessionProcess,
    ) -> Result<bool, PortError> {
        let mut rows = locked(&self.rows);
        let exists = rows.iter().any(|row| {
            row.session_id == session_id
                && row.process.pid == process.pid
                && row.process.started_at == process.started_at
        });
        if exists {
            return Ok(false);
        }
        let id = i64::try_from(rows.len()).expect("row count") + 1;
        rows.push(StoredProcess {
            id,
            session_id,
            kind,
            process: process.clone(),
        });
        Ok(true)
    }

    fn open_for_session(&self, session_id: SessionId) -> Result<Vec<StoredProcess>, PortError> {
        Ok(locked(&self.rows)
            .iter()
            .filter(|row| row.session_id == session_id)
            .cloned()
            .collect())
    }

    fn update_command(&self, id: i64, process: &SessionProcess) -> Result<(), PortError> {
        for row in locked(&self.rows).iter_mut().filter(|row| row.id == id) {
            row.process.command_hash = process.command_hash;
            row.process
                .command_display
                .clone_from(&process.command_display);
        }
        Ok(())
    }

    fn replace_cli(&self, id: i64, process: &SessionProcess) -> Result<(), PortError> {
        for row in locked(&self.rows)
            .iter_mut()
            .filter(|row| row.id == id && row.kind == ProcessKind::Cli)
        {
            row.process = process.clone();
        }
        Ok(())
    }

    fn drop_helper(&self, id: i64) -> Result<(), PortError> {
        locked(&self.rows).retain(|row| !(row.id == id && row.kind == ProcessKind::Helper));
        Ok(())
    }

    fn mark_helper_limit(&self, session_id: SessionId) -> Result<(), PortError> {
        locked(&self.limited).push(session_id);
        Ok(())
    }
}

/// A process table that a test sets: the CLI process of each agent, the
/// descendants of a process, and what a read of each process id gives.
#[derive(Default)]
pub struct FakeProbe {
    cli: Mutex<HashMap<AgentId, u32>>,
    descendants: Mutex<Vec<u32>>,
    reads: Mutex<HashMap<u32, Result<SessionProcess, ProbeError>>>,
    unreadable_reads_left: Mutex<u32>,
}

impl FakeProbe {
    pub fn set_cli(&self, agent_id: AgentId, pid: u32) {
        locked(&self.cli).insert(agent_id, pid);
    }

    pub fn set_descendants(&self, pids: &[u32]) {
        *locked(&self.descendants) = pids.to_vec();
    }

    /// The next `count` reads of any process answer `NotReadable`.
    pub fn make_next_reads_unreadable(&self, count: u32) {
        *locked(&self.unreadable_reads_left) = count;
    }

    pub fn set_read(&self, pid: u32, read: Result<SessionProcess, ProbeError>) {
        locked(&self.reads).insert(pid, read);
    }
}

impl ProcessProbe for FakeProbe {
    fn cli_process_id(&self, agent_id: AgentId) -> Option<u32> {
        locked(&self.cli).get(&agent_id).copied()
    }

    fn read(&self, pid: u32) -> Result<SessionProcess, ProbeError> {
        let mut unreadable = locked(&self.unreadable_reads_left);
        if *unreadable > 0 {
            *unreadable -= 1;
            return Err(ProbeError::NotReadable);
        }
        drop(unreadable);
        locked(&self.reads)
            .get(&pid)
            .cloned()
            .unwrap_or(Err(ProbeError::NotRunning))
    }

    fn descendants(&self, _root: u32) -> Vec<u32> {
        locked(&self.descendants).clone()
    }
}

/// A process identity whose command line is `command`.
#[must_use]
pub fn process_running(pid: u32, started_at: u64, command: &str) -> SessionProcess {
    SessionProcess {
        pid,
        started_at,
        command_hash: digest_of(command),
        command_display: command.to_owned(),
        boot: "boot".to_owned(),
    }
}

fn digest_of(text: &str) -> [u8; 32] {
    use std::hash::{DefaultHasher, Hash, Hasher};
    // Only equality matters to these tests, so a cheap digest does.
    let mut digest = [0_u8; 32];
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    digest[..8].copy_from_slice(&hasher.finish().to_le_bytes());
    digest
}

/// A sleep gate that blocks with the reason it is given, if any, and keeps
/// the order of `begin` and `end` calls.
#[derive(Default)]
pub struct FakeSleepGate {
    reason: Mutex<Option<String>>,
    reason_after_begin: Mutex<Option<String>>,
    calls: Mutex<Vec<&'static str>>,
}

impl FakeSleepGate {
    pub fn block_with(&self, reason: &str) {
        *locked(&self.reason) = Some(reason.to_owned());
    }

    /// Blocks from the moment the sleep step tells the gate that it begins, as
    /// an entry that is accepted after the first check does.
    pub fn block_after_begin_with(&self, reason: &str) {
        *locked(&self.reason_after_begin) = Some(reason.to_owned());
    }

    /// `"begin"` and `"end"`, in the order the gate was told.
    #[must_use]
    pub fn calls(&self) -> Vec<&'static str> {
        locked(&self.calls).clone()
    }
}

impl SleepGate for FakeSleepGate {
    fn blocking_reason(&self, _agent_id: AgentId) -> Option<String> {
        locked(&self.reason).clone()
    }

    fn blocking_reason_except_idle(&self, agent_id: AgentId) -> Option<String> {
        self.blocking_reason(agent_id)
    }

    fn begin(&self, _agent_id: AgentId) {
        locked(&self.calls).push("begin");
        if let Some(reason) = locked(&self.reason_after_begin).take() {
            *locked(&self.reason) = Some(reason);
        }
    }

    fn end(&self, _agent_id: AgentId) {
        locked(&self.calls).push("end");
    }
}

/// What the launcher told the session keys port, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionKeyCall {
    Starting { agent_id: AgentId, continues: bool },
    Stored { agent_id: AgentId, key: String },
}

/// The briefing service of a test: it builds a fixed text, or fails when no
/// text is set, so a test that does not ask for a briefing starts sessions
/// with none. It keeps what the launcher gives and what fails.
#[derive(Default)]
pub struct FakeBriefings {
    text: Mutex<Option<String>>,
    default_system_prompt: Mutex<Option<String>>,
    given: Mutex<HashMap<AgentId, GivenBriefing>>,
    failures: Mutex<Vec<(AgentId, String)>>,
    queued: Mutex<Vec<AgentId>>,
}

impl FakeBriefings {
    /// The text that every agent's briefing has from now on.
    pub fn say(&self, text: &str) {
        *self.text.lock().expect("text") = Some(text.to_owned());
    }

    /// The default system prompt that every agent's role has from now on.
    pub fn default_system_prompt_is(&self, text: &str) {
        *self
            .default_system_prompt
            .lock()
            .expect("default system prompt") = Some(text.to_owned());
    }

    pub fn put_given(&self, given: GivenBriefing) {
        self.given
            .lock()
            .expect("given")
            .insert(given.agent_id, given);
    }

    #[must_use]
    pub fn given_to(&self, agent_id: AgentId) -> Option<GivenBriefing> {
        self.given.lock().expect("given").get(&agent_id).cloned()
    }

    #[must_use]
    pub fn failures(&self) -> Vec<(AgentId, String)> {
        self.failures.lock().expect("failures").clone()
    }

    /// The agents whose start put their briefing at the head of the queue.
    #[must_use]
    pub fn queued(&self) -> Vec<AgentId> {
        self.queued.lock().expect("queued").clone()
    }
}

impl BriefingQueue for FakeBriefings {
    fn session_started(&self, agent_id: AgentId, start: &BriefingStart) {
        if start.to_queue.is_some() {
            self.queued.lock().expect("queued").push(agent_id);
        }
    }
}

impl Briefings for FakeBriefings {
    fn view(
        &self,
        _agent_id: AgentId,
        _is_running: bool,
        _command: &AgentCommand,
    ) -> Result<BriefingView, ApplicationError> {
        unreachable!("a start reads no view")
    }

    fn current(&self, _agent_id: AgentId) -> Result<Briefing, ApplicationError> {
        let text = self.text.lock().expect("text").clone();
        text.map(|text| Briefing {
            compared_text: text.clone(),
            text,
            cut_parts: Vec::new(),
            parts: Vec::new(),
        })
        .ok_or_else(|| ApplicationError::Internal("no briefing in this test".to_owned()))
    }

    fn given(&self, agent_id: AgentId) -> Result<Option<GivenBriefing>, ApplicationError> {
        Ok(self.given_to(agent_id))
    }

    fn record_given(&self, given: &GivenBriefing) -> Result<(), ApplicationError> {
        self.put_given(given.clone());
        Ok(())
    }

    fn record_failure(&self, agent_id: AgentId, reason: String) {
        self.failures
            .lock()
            .expect("failures")
            .push((agent_id, reason));
    }

    fn default_system_prompt(
        &self,
        _agent_id: AgentId,
    ) -> Result<Option<String>, ApplicationError> {
        Ok(self
            .default_system_prompt
            .lock()
            .expect("default system prompt")
            .clone())
    }
}

#[derive(Default)]
pub struct RecordedSessionKeys(Mutex<Vec<SessionKeyCall>>);

impl RecordedSessionKeys {
    #[must_use]
    pub fn calls(&self) -> Vec<SessionKeyCall> {
        locked(&self.0).clone()
    }
}

impl SessionKeys for RecordedSessionKeys {
    fn starting(&self, agent_id: AgentId, continues: bool) {
        locked(&self.0).push(SessionKeyCall::Starting {
            agent_id,
            continues,
        });
    }

    fn stored(&self, agent_id: AgentId, key: String) {
        locked(&self.0).push(SessionKeyCall::Stored { agent_id, key });
    }
}

/// Every port as an in-memory fake, with the handlers built on them.
pub struct Office {
    pub agents: Arc<MemoryAgents>,
    pub projects: Arc<MemoryProjects>,
    pub sessions: Arc<MemorySessions>,
    pub tasks: Arc<MemoryTasks>,
    pub session_names: Arc<MemorySessionNames>,
    pub presence: Arc<FakePresence>,
    pub additions: Arc<MemoryAdditions>,
    pub settings: Arc<MemorySettings>,
    pub recorder: Arc<RecordingRecorder>,
    pub terminals: Arc<FakeTerminals>,
    pub processes: Arc<MemoryProcessStore>,
    pub probe: Arc<FakeProbe>,
    pub sleep_gate: Arc<FakeSleepGate>,
    pub status_commands: Arc<FakeStatusCommands>,
    pub session_keys: Arc<RecordedSessionKeys>,
    pub briefings: Arc<FakeBriefings>,
    pub machine_id: MachineId,
}

impl Office {
    #[must_use]
    pub fn new() -> Self {
        let agents = Arc::new(MemoryAgents::default());
        Self {
            projects: Arc::new(MemoryProjects::new(agents.clone())),
            agents,
            sessions: Arc::new(MemorySessions::default()),
            tasks: Arc::new(MemoryTasks::default()),
            session_names: Arc::new(MemorySessionNames::default()),
            presence: Arc::new(FakePresence::default()),
            additions: Arc::new(MemoryAdditions::default()),
            settings: Arc::new(MemorySettings::default()),
            recorder: Arc::new(RecordingRecorder::default()),
            terminals: Arc::new(FakeTerminals::default()),
            processes: Arc::new(MemoryProcessStore::default()),
            probe: Arc::new(FakeProbe::default()),
            sleep_gate: Arc::new(FakeSleepGate::default()),
            status_commands: Arc::new(FakeStatusCommands::default()),
            session_keys: Arc::new(RecordedSessionKeys::default()),
            briefings: Arc::new(FakeBriefings::default()),
            machine_id: MachineId::generate(),
        }
    }

    pub fn journal(&self) -> ActionJournal {
        ActionJournal::new(self.recorder.clone(), Arc::new(FixedClock))
    }

    /// The create use case with the fake worktree service attached.
    #[must_use]
    pub fn create_agent_with(&self, worktrees: &Arc<FakeWorktrees>) -> CreateAgentHandler {
        self.create_agent()
            .with_worktrees(Arc::clone(worktrees) as Arc<dyn WorktreeManager>)
    }

    /// The delete use case with the fake worktree service attached.
    #[must_use]
    pub fn delete_agent_with(&self, worktrees: &Arc<FakeWorktrees>) -> DeleteAgentHandler {
        self.delete_agent()
            .with_worktrees(Arc::clone(worktrees) as Arc<dyn WorktreeManager>)
    }

    #[must_use]
    pub fn create_agent(&self) -> CreateAgentHandler {
        CreateAgentHandler::new(
            self.agents.clone(),
            self.projects.clone(),
            self.additions.clone(),
            Arc::new(FixedClock),
            self.settings.clone(),
            self.journal(),
            self.machine_id,
            unreplaced_texts(),
        )
    }

    #[must_use]
    pub fn clock() -> Arc<dyn Clock> {
        Arc::new(FixedClock)
    }

    #[must_use]
    pub fn process_recorder(&self) -> SessionProcessRecorder {
        SessionProcessRecorder::new(
            self.sessions.clone(),
            self.processes.clone(),
            self.probe.clone(),
            self.journal(),
            Arc::new(IgnoredFailures),
        )
    }

    #[must_use]
    pub fn ender(&self) -> SessionEnder {
        SessionEnder::new(
            self.agents.clone(),
            self.settings.clone(),
            self.sessions.clone(),
            self.terminals.clone(),
            Arc::new(FixedClock),
        )
    }

    #[must_use]
    pub fn launcher(&self) -> SessionLauncher {
        self.launcher_with(self.presence.clone())
    }

    /// A launcher whose presence checks go to `presence`.
    #[must_use]
    pub fn launcher_with(
        &self,
        presence: Arc<dyn crate::common::interfaces::SessionPresence>,
    ) -> SessionLauncher {
        SessionLauncher::new(
            self.agents.clone(),
            self.projects.clone(),
            self.additions.clone(),
            self.sessions.clone(),
            LauncherServices {
                terminals: self.terminals.clone(),
                adapters: Arc::new(FakeAdapters),
                clock: Arc::new(FixedClock),
                failures: Arc::new(IgnoredFailures),
                processes: self.process_recorder(),
                status_commands: self.status_commands.clone(),
                sign_in_timeout: SIGN_IN_TIMEOUT,
                session_keys: self.session_keys.clone(),
                presence,
                briefings: self.briefings.clone(),
                journal: self.journal(),
                settings: self.settings.clone(),
                status_options: StatusOptionsOffer::Value(FAKE_STATUS_OPTION_VALUE.to_owned()),
            },
        )
        .with_briefing_queue(self.briefings.clone())
    }

    #[must_use]
    pub fn start_agent(&self) -> StartAgentHandler {
        StartAgentHandler::new(self.agents.clone(), self.launcher(), self.journal())
    }

    #[must_use]
    pub fn start_new_task(&self) -> StartNewTaskHandler {
        StartNewTaskHandler::new(
            self.agents.clone(),
            self.ender(),
            self.launcher(),
            self.journal(),
        )
    }

    #[must_use]
    pub fn continue_session(&self) -> ContinueSessionHandler {
        ContinueSessionHandler::new(
            self.agents.clone(),
            self.sessions.clone(),
            Arc::new(FakeAdapters),
            self.tasks.clone(),
            self.ender(),
            self.launcher(),
            self.journal(),
        )
    }

    #[must_use]
    pub fn resume_agent(&self) -> ResumeAgentHandler {
        ResumeAgentHandler::new(
            self.agents.clone(),
            self.sessions.clone(),
            Arc::new(FakeAdapters),
            self.launcher(),
            self.journal(),
        )
    }

    #[must_use]
    pub fn stop_agent(&self) -> StopAgentHandler {
        StopAgentHandler::new(self.agents.clone(), self.ender(), self.journal())
    }

    #[must_use]
    pub fn sleep_agent(&self) -> SleepAgentHandler {
        SleepAgentHandler::new(
            self.agents.clone(),
            self.ender(),
            self.journal(),
            self.sleep_gate.clone(),
        )
    }

    #[must_use]
    pub fn end_session(&self) -> EndSessionHandler {
        EndSessionHandler::new(self.sessions.clone(), Arc::new(FixedClock))
    }

    #[must_use]
    pub fn set_task_text(&self) -> SetTaskTextHandler {
        SetTaskTextHandler::new(self.agents.clone(), Arc::new(FixedClock), self.journal())
    }

    #[must_use]
    pub fn set_keep_awake(&self) -> SetKeepAwakeHandler {
        SetKeepAwakeHandler::new(self.agents.clone(), self.journal())
    }

    #[must_use]
    pub fn set_persona(&self) -> SetPersonaHandler {
        SetPersonaHandler::new(self.agents.clone(), self.journal(), unreplaced_texts())
    }

    /// The rename of a session, with the values that `gate` replaces.
    #[must_use]
    pub fn rename_session(&self, gate: BriefingTextGate) -> RenameSessionHandler {
        RenameSessionHandler::new(
            RenameSessionStores {
                agents: self.agents.clone(),
                projects: self.projects.clone(),
                sessions: self.sessions.clone(),
                tasks: self.tasks.clone(),
                names: self.session_names.clone(),
            },
            Arc::new(FakeAdapters),
            self.journal(),
            gate,
        )
    }

    #[must_use]
    pub fn set_expert_mode(&self) -> SetExpertModeHandler {
        SetExpertModeHandler::new(self.agents.clone(), self.journal())
    }

    #[must_use]
    pub fn set_system_prompt(&self) -> SetSystemPromptHandler {
        SetSystemPromptHandler::new(
            self.agents.clone(),
            self.briefings.clone(),
            self.journal(),
            unreplaced_texts(),
        )
    }

    #[must_use]
    pub fn restore_system_prompt(&self) -> RestoreSystemPromptHandler {
        RestoreSystemPromptHandler::new(
            self.agents.clone(),
            self.briefings.clone(),
            self.journal(),
            unreplaced_texts(),
        )
    }

    #[must_use]
    pub fn update_definition(&self) -> UpdateDefinitionHandler {
        UpdateDefinitionHandler::new(self.agents.clone(), self.projects.clone(), self.journal())
    }

    #[must_use]
    pub fn set_additions(&self) -> SetOfficeAdditionsHandler {
        SetOfficeAdditionsHandler::new(
            self.agents.clone(),
            self.additions.clone(),
            Arc::new(FixedClock),
        )
    }

    #[must_use]
    pub fn get_additions(&self) -> GetOfficeAdditionsHandler {
        GetOfficeAdditionsHandler::new(self.agents.clone(), self.additions.clone())
    }

    #[must_use]
    pub fn list_sessions(&self) -> ListSessionsHandler {
        ListSessionsHandler::new(
            self.agents.clone(),
            self.projects.clone(),
            self.sessions.clone(),
            Arc::new(FakeAdapters),
            self.tasks.clone(),
            self.session_names.clone(),
        )
    }

    #[must_use]
    pub fn delete_agent(&self) -> DeleteAgentHandler {
        DeleteAgentHandler::new(
            self.agents.clone(),
            self.settings.clone(),
            self.terminals.clone(),
            self.journal(),
        )
    }

    /// Saves a definition change the way the store keeps it, so a test sees
    /// what a start does after a save.
    ///
    /// # Panics
    /// When the agent is unknown or the store does not keep the change.
    pub fn change_definition(&self, id: AgentId, change: &DefinitionChange) -> Agent {
        let current = self.agents.find(id).expect("find").expect("agent");
        let next = current.redefine(change).expect("redefine");
        match self.agents.update_definition(&current, &next) {
            Ok(DefinitionOutcome::Kept(agent)) => *agent,
            other => panic!("the change was not kept: {other:?}"),
        }
    }

    /// Stores an agent with the command, folder, and status given.
    pub fn add_agent(
        &self,
        name: &str,
        command: &str,
        folder: &Path,
        status: AgentStatus,
    ) -> Agent {
        let mut agent = Agent::new(
            AgentId::generate(),
            DisplayName::parse("agent name", name).expect("name"),
            AgentCommand::parse(command).expect("command"),
            Some(folder.to_path_buf()),
            None,
            self.machine_id,
            Timestamp::from_unix_millis(NOW_MILLIS),
        )
        .expect("agent");
        agent.status = status;
        self.agents.insert(&agent).expect("insert");
        agent
    }
}

/// A clean, reachable worktree whose branch has no own commits.
#[must_use]
pub fn clean_status(hash: &str) -> WorktreeStatus {
    WorktreeStatus {
        folder_exists: true,
        reachable: true,
        changed_files: 0,
        status_hash: hash.to_owned(),
        own_commits: Some(0),
        base_exists: true,
        branch_commit: Some("c0".to_owned()),
    }
}

/// The git worktree service as a script: it records each call, answers the
/// statuses queued in `statuses` one by one (the last one repeats), and
/// fails what the test asks it to.
pub struct FakeWorktrees {
    pub folder: PathBuf,
    calls: Mutex<Vec<String>>,
    statuses: Mutex<Vec<WorktreeStatus>>,
    pub create_error: Mutex<Option<WorktreeError>>,
    pub remove_fails: Mutex<bool>,
}

impl FakeWorktrees {
    #[must_use]
    pub fn new(folder: &Path) -> Arc<Self> {
        Arc::new(Self {
            folder: folder.to_path_buf(),
            calls: Mutex::new(Vec::new()),
            statuses: Mutex::new(vec![clean_status("h0")]),
            create_error: Mutex::new(None),
            remove_fails: Mutex::new(false),
        })
    }

    #[must_use]
    pub fn calls(&self) -> Vec<String> {
        locked(&self.calls).clone()
    }

    pub fn queue_statuses(&self, statuses: Vec<WorktreeStatus>) {
        *locked(&self.statuses) = statuses;
    }

    fn record(&self, call: &str) {
        locked(&self.calls).push(call.to_owned());
    }

    /// The worktree the fake makes for an agent.
    #[must_use]
    pub fn worktree(&self) -> AgentWorktree {
        AgentWorktree {
            repository: absolute_folder("repo"),
            base: "main".to_owned(),
            branch: "office-harness/ana".to_owned(),
            folder: self.folder.clone(),
        }
    }
}

impl WorktreeManager for FakeWorktrees {
    fn info(&self, folder: &Path, agent_name: &str) -> Result<Option<WorktreeInfo>, WorktreeError> {
        self.record("info");
        Ok(Some(WorktreeInfo {
            top: folder.to_path_buf(),
            subfolder: String::new(),
            base: "main".to_owned(),
            base_is_branch: true,
            branches: vec!["main".to_owned()],
            branch_name: format!("office-harness/{}", agent_name.to_lowercase()),
            shares_dependencies: false,
        }))
    }

    fn create(&self, request: &WorktreeCreate<'_>) -> Result<CreatedWorktree, WorktreeError> {
        self.record(&format!("create {}", request.folder.display()));
        if let Some(error) = locked(&self.create_error).clone() {
            return Err(error);
        }
        Ok(CreatedWorktree {
            worktree: self.worktree(),
            working_folder: self.folder.join("sub"),
        })
    }

    fn status(&self, _worktree: &AgentWorktree) -> WorktreeStatus {
        self.record("status");
        let mut statuses = locked(&self.statuses);
        if statuses.len() > 1 {
            statuses.remove(0)
        } else {
            statuses[0].clone()
        }
    }

    fn remove(&self, _worktree: &AgentWorktree, force: bool) -> Result<(), WorktreeError> {
        self.record(if force { "remove --force" } else { "remove" });
        if *locked(&self.remove_fails) {
            return Err(WorktreeError::Failed("git refused".to_owned()));
        }
        Ok(())
    }

    fn delete_branch(&self, _worktree: &AgentWorktree, _commit: &str) -> Result<(), WorktreeError> {
        self.record("branch -D");
        Ok(())
    }

    fn discard(&self, _worktree: &AgentWorktree) {
        self.record("discard");
    }
}

/// A CLI that has every session, or none after `lose_every_session`, or
/// cannot tell after `leave_every_session_unchecked` (0052 D10, 0053 D6). It
/// keeps the flags of every query.
#[derive(Default)]
pub struct FakePresence {
    answer: Mutex<Option<Presence>>,
    flags_seen: Mutex<Vec<Vec<String>>>,
}

impl FakePresence {
    pub fn lose_every_session(&self, reason: &str) {
        *locked(&self.answer) = Some(Presence::Missing(reason.to_owned()));
    }

    pub fn leave_every_session_unchecked(&self, reason: &str) {
        *locked(&self.answer) = Some(Presence::Unchecked(reason.to_owned()));
    }

    /// The additions' flags of each query, in order.
    pub fn flags_seen(&self) -> Vec<Vec<String>> {
        locked(&self.flags_seen).clone()
    }
}

impl crate::common::interfaces::SessionPresence for FakePresence {
    fn check(&self, query: &crate::common::interfaces::PresenceQuery<'_>) -> Presence {
        locked(&self.flags_seen).push(query.flags.to_vec());
        locked(&self.answer).clone().unwrap_or(Presence::Present)
    }
}

/// Tasks and task sessions in memory (0052). The fake keeps no deliveries:
/// the tests that use it read the session list and the agent's current task.
#[derive(Default)]
pub struct MemoryTasks {
    tasks: Mutex<Vec<agent_domain::entities::Task>>,
    task_sessions: Mutex<Vec<agent_domain::entities::TaskSession>>,
}

impl crate::common::interfaces::TaskStore for MemoryTasks {
    fn find_task(&self, task_id: &str) -> Result<Option<agent_domain::entities::Task>, PortError> {
        Ok(locked(&self.tasks)
            .iter()
            .find(|task| task.task_id.eq_ignore_ascii_case(task_id))
            .cloned())
    }

    fn insert_or_find_task(
        &self,
        task_id: &str,
        name: &str,
        at: Timestamp,
    ) -> Result<agent_domain::entities::Task, PortError> {
        if let Some(task) = self.find_task(task_id)? {
            return Ok(task);
        }
        let task = agent_domain::entities::Task {
            task_id: task_id.to_owned(),
            name: name.to_owned(),
            first_sent_at: at,
        };
        locked(&self.tasks).push(task.clone());
        Ok(task)
    }

    fn insert_numbered_task(
        &self,
        name: &str,
        at: Timestamp,
    ) -> Result<agent_domain::entities::Task, PortError> {
        let next = locked(&self.tasks)
            .iter()
            .filter_map(|task| task.task_id.strip_prefix("T-")?.parse::<u64>().ok())
            .max()
            .map_or(1, |largest| largest + 1);
        self.insert_or_find_task(&format!("T-{next}"), name, at)
    }

    fn insert_task_session(
        &self,
        session: &agent_domain::entities::TaskSession,
    ) -> Result<(), PortError> {
        locked(&self.task_sessions).push(session.clone());
        Ok(())
    }

    fn find_task_session(
        &self,
        id: agent_domain::value_objects::TaskSessionId,
    ) -> Result<Option<agent_domain::entities::TaskSession>, PortError> {
        Ok(locked(&self.task_sessions)
            .iter()
            .find(|session| session.id == id)
            .cloned())
    }

    fn reopenable_task_session(
        &self,
        agent_id: AgentId,
        task_id: &str,
    ) -> Result<Option<agent_domain::entities::TaskSession>, PortError> {
        Ok(locked(&self.task_sessions)
            .iter()
            .find(|session| {
                session.agent_id == agent_id
                    && session.can_reopen
                    && session.task_id.eq_ignore_ascii_case(task_id)
            })
            .cloned())
    }

    fn task_sessions_of_agent(
        &self,
        agent_id: AgentId,
    ) -> Result<Vec<agent_domain::entities::TaskSession>, PortError> {
        let mut sessions: Vec<_> = locked(&self.task_sessions)
            .iter()
            .filter(|session| session.agent_id == agent_id)
            .cloned()
            .collect();
        sessions.reverse();
        Ok(sessions)
    }

    fn update_task_session(
        &self,
        session: &agent_domain::entities::TaskSession,
    ) -> Result<(), PortError> {
        let mut sessions = locked(&self.task_sessions);
        let stored = sessions
            .iter_mut()
            .find(|stored| stored.id == session.id)
            .ok_or_else(|| PortError::NotFound {
                what: format!("task session {}", session.id),
            })?;
        *stored = session.clone();
        Ok(())
    }

    fn change_task_session(
        &self,
        id: TaskSessionId,
        change: &mut dyn FnMut(&mut agent_domain::entities::TaskSession),
    ) -> Result<agent_domain::entities::TaskSession, PortError> {
        let mut sessions = locked(&self.task_sessions);
        let stored = sessions
            .iter_mut()
            .find(|stored| stored.id == id)
            .ok_or_else(|| PortError::NotFound {
                what: format!("task session {id}"),
            })?;
        change(stored);
        Ok(stored.clone())
    }

    fn insert_delivery(
        &self,
        _delivery: &agent_domain::entities::TaskDelivery,
    ) -> Result<(), PortError> {
        Ok(())
    }

    fn set_delivery_session(
        &self,
        _id: agent_domain::value_objects::TaskDeliveryId,
        _task_session_id: agent_domain::value_objects::TaskSessionId,
    ) -> Result<(), PortError> {
        Ok(())
    }

    fn end_delivery(
        &self,
        _id: agent_domain::value_objects::TaskDeliveryId,
        _reason: agent_domain::entities::DeliveryEnd,
        _at: Timestamp,
    ) -> Result<bool, PortError> {
        Ok(false)
    }

    fn open_deliveries(&self) -> Result<Vec<agent_domain::entities::TaskDelivery>, PortError> {
        Ok(Vec::new())
    }
}

/// The gate of an office that stores no secret.
#[must_use]
pub fn unreplaced_texts() -> BriefingTextGate {
    BriefingTextGate::new(Arc::new(kernel::NoRedaction))
}

/// Replaces one value until a change of the secret makes it forget it. The
/// change starts at the first replacement, on a thread of its own that takes
/// the gate as a secret request does, so a writer that does not hold the gate
/// to the end of its record shows the value there (0096 D1).
pub struct ForgettingRedactor {
    value: &'static str,
    gate: std::sync::OnceLock<BriefingTextGate>,
    is_forgotten: Arc<AtomicBool>,
    has_begun: AtomicBool,
}

/// How long the change of the secret has to get past a gate that is open.
const CHANGE_TIME: std::time::Duration = std::time::Duration::from_millis(100);

impl ForgettingRedactor {
    /// The redactor and its gate.
    #[must_use]
    pub fn gate_of(value: &'static str) -> BriefingTextGate {
        let redactor = Arc::new(Self {
            value,
            gate: std::sync::OnceLock::new(),
            is_forgotten: Arc::default(),
            has_begun: AtomicBool::new(false),
        });
        let gate = BriefingTextGate::new(redactor.clone());
        let _ = redactor.gate.set(gate.clone());
        gate
    }
}

impl kernel::TextRedactor for ForgettingRedactor {
    fn redact_text(&self, text: &str) -> String {
        if let Some(gate) = self.gate.get()
            && !self.has_begun.swap(true, Ordering::SeqCst)
        {
            let gate = gate.clone();
            let is_forgotten = Arc::clone(&self.is_forgotten);
            std::thread::spawn(move || {
                let _held = gate.hold_for_values();
                is_forgotten.store(true, Ordering::SeqCst);
            });
            std::thread::sleep(CHANGE_TIME);
        }
        if self.is_forgotten.load(Ordering::SeqCst) {
            return text.to_owned();
        }
        text.replace(self.value, "[secret API_KEY]")
    }

    fn stream(&self) -> Box<dyn kernel::StreamRedactor> {
        kernel::NoRedaction.stream()
    }
}

/// The names of the runs of `MemorySessions`, each run on its own: the chain
/// of runs is the work of the real store.
#[derive(Default)]
pub struct MemorySessionNames {
    names: Mutex<HashMap<SessionId, StoredSessionName>>,
}

impl MemorySessionNames {
    pub fn put(&self, run_id: SessionId, name: StoredSessionName) {
        locked(&self.names).insert(run_id, name);
    }
}

impl SessionNameStore for MemorySessionNames {
    fn name_of(&self, run_id: SessionId) -> Result<Option<StoredSessionName>, PortError> {
        Ok(Some(
            locked(&self.names)
                .get(&run_id)
                .cloned()
                .unwrap_or_default(),
        ))
    }

    fn names_of_agent(
        &self,
        _agent_id: AgentId,
    ) -> Result<HashMap<SessionId, StoredSessionName>, PortError> {
        Ok(locked(&self.names).clone())
    }

    fn rename(
        &self,
        run_id: SessionId,
        change: &SessionNameChange,
    ) -> Result<SessionNameWrite, PortError> {
        let mut names = locked(&self.names);
        let before = names.get(&run_id).cloned().unwrap_or_default();
        let Some(after) = before.changed(change) else {
            return Ok(SessionNameWrite::NamedByPerson);
        };
        names.insert(run_id, after.clone());
        Ok(SessionNameWrite::Written { before, after })
    }

    fn mark_in_cli(&self, run_id: SessionId, shown: &str) -> Result<bool, PortError> {
        let mut names = locked(&self.names);
        let is_current = names
            .get(&run_id)
            .is_some_and(|name| name.name.as_deref() == Some(shown));
        if is_current && let Some(name) = names.get_mut(&run_id) {
            name.is_in_cli = true;
        }
        Ok(is_current)
    }
}
