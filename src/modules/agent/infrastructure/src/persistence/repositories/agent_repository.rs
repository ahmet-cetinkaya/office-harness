// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;

use agent_application::common::interfaces::SystemPromptWrite;
use agent_domain::entities::{Agent, DefinitionField, DefinitionOutcome};
use agent_domain::enums::AgentStatus;
use agent_domain::services::command_program_stem;
use agent_domain::value_objects::{
    AgentChangeMark, AgentCommand, AgentWorktree, ApprovedField, ApprovedSettings, ArchiveMark,
    DefinitionApproval, DefinitionWrite, DisplayName, KeepAwakeRow, Objective, OwnChange,
    PendingValue, Persona, ProjectId, SystemPrompt, TaskSource, TaskText, TempMark, creator_text,
    parse_creator,
};
use kernel::{AgentId, ArchiveSetId, Timestamp};
use rusqlite::ffi::{SQLITE_CONSTRAINT_FOREIGNKEY, SQLITE_CONSTRAINT_UNIQUE};
use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::persistence::{PersistenceError, SharedConnection};

const SELECT_AGENT: &str = "SELECT id, name, command, working_folder, project_id, machine_id, \
                            status, created_at, task_text, task_set_at, task_source, \
                            worktree_repository, worktree_base, worktree_branch, \
                            worktree_folder, temp_objective, temp_creator, \
                            temp_creator_label, temp_creator_maker, definition_version, \
                            archived_at, archived_by, archive_set_id, persona, system_prompt, is_expert_mode, \
                            keep_awake FROM agent_agents";

pub struct AgentRepository {
    connection: SharedConnection,
}

struct AgentRow {
    id: String,
    name: String,
    command: String,
    working_folder: Option<String>,
    project_id: Option<String>,
    machine_id: String,
    status: String,
    created_at: i64,
    task: StoredTask,
    worktree: StoredWorktree,
    temp: StoredTemp,
    definition_version: u32,
    archive: StoredArchive,
    persona: Option<String>,
    system_prompt: Option<String>,
    is_expert_mode: bool,
    keep_awake: bool,
}

/// The three archive columns as stored; they are all set or all NULL.
struct StoredArchive {
    at: Option<i64>,
    by: Option<String>,
    set_id: Option<String>,
}

impl StoredArchive {
    /// A row with only some of the columns set, or one the domain cannot read,
    /// reads as active: the agent still lists, and the next archive overwrites
    /// the columns.
    fn into_mark(self) -> Option<ArchiveMark> {
        let (Some(at), Some(by), Some(set_id)) = (self.at, self.by, self.set_id) else {
            return None;
        };
        Some(ArchiveMark {
            at: Timestamp::from_unix_millis(at),
            by: parse_creator(&by)?,
            set_id: ArchiveSetId::from_uuid_text(&set_id)?,
        })
    }
}

/// The three task columns as stored; they are all set or all NULL.
struct StoredTask {
    text: Option<String>,
    set_at: Option<i64>,
    source: Option<String>,
}

/// The four worktree columns as stored; they are all set or all NULL.
struct StoredWorktree {
    repository: Option<String>,
    base: Option<String>,
    branch: Option<String>,
    folder: Option<String>,
}

/// The objective and creator columns as stored; they are both set or both
/// NULL. The label and the maker are set only for a schedule creator.
struct StoredTemp {
    objective: Option<String>,
    creator: Option<String>,
    creator_label: Option<String>,
    creator_maker: Option<String>,
}

impl StoredTemp {
    /// A row with only one column set, or one the domain rejects, reads as no
    /// temp, as a partly written task does: the agent still lists and starts.
    fn into_temp(self) -> Option<TempMark> {
        let (Some(objective), Some(creator)) = (self.objective, self.creator) else {
            return None;
        };
        Some(TempMark {
            objective: Objective::new(&objective).ok()?,
            creator: parse_creator(&creator)?,
            creator_label: self.creator_label,
            creator_maker: self.creator_maker,
        })
    }
}

impl StoredWorktree {
    /// A row with only some of the columns set reads as no worktree, as a
    /// partly written task does: the agent still lists and starts.
    fn into_worktree(self) -> Option<AgentWorktree> {
        let (Some(repository), Some(base), Some(branch), Some(folder)) =
            (self.repository, self.base, self.branch, self.folder)
        else {
            return None;
        };
        Some(AgentWorktree {
            repository: PathBuf::from(repository),
            base,
            branch,
            folder: PathBuf::from(folder),
        })
    }
}

impl StoredTask {
    /// A row that the domain rejects (too long, or a source this version does
    /// not know) reads as no task: a task line is not worth failing the read
    /// of every agent, and the next change to the task overwrites the row.
    fn into_task(self) -> Option<TaskText> {
        let (Some(text), Some(set_at), Some(source)) = (self.text, self.set_at, self.source) else {
            return None;
        };
        let source = source.parse::<TaskSource>().ok()?;
        TaskText::from_input(&text, Timestamp::from_unix_millis(set_at), source)
            .ok()
            .flatten()
    }
}

impl AgentRow {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            name: row.get(1)?,
            command: row.get(2)?,
            working_folder: row.get(3)?,
            project_id: row.get(4)?,
            machine_id: row.get(5)?,
            status: row.get(6)?,
            created_at: row.get(7)?,
            task: StoredTask {
                text: row.get(8)?,
                set_at: row.get(9)?,
                source: row.get(10)?,
            },
            worktree: StoredWorktree {
                repository: row.get(11)?,
                base: row.get(12)?,
                branch: row.get(13)?,
                folder: row.get(14)?,
            },
            temp: StoredTemp {
                objective: row.get(15)?,
                creator: row.get(16)?,
                creator_label: row.get(17)?,
                creator_maker: row.get(18)?,
            },
            definition_version: row.get(19)?,
            archive: StoredArchive {
                at: row.get(20)?,
                by: row.get(21)?,
                set_id: row.get(22)?,
            },
            persona: row.get(23)?,
            system_prompt: row.get(24)?,
            is_expert_mode: row.get(25)?,
            keep_awake: row.get(26)?,
        })
    }

    fn into_agent(self) -> Result<Agent, PersistenceError> {
        let mut agent = Agent::stored(
            self.id.parse()?,
            DisplayName::parse("agent name", &self.name)?,
            AgentCommand::parse(&self.command)?,
            self.working_folder.map(PathBuf::from),
            self.project_id.map(|id| id.parse()).transpose()?,
            self.machine_id.parse()?,
            Timestamp::from_unix_millis(self.created_at),
        )?;
        agent.status = self.status.parse()?;
        agent.task = self.task.into_task();
        agent.worktree = self.worktree.into_worktree();
        agent.temp = self.temp.into_temp();
        agent.definition_version = self.definition_version;
        agent.archive = self.archive.into_mark();
        // A stored text passed the rules when it was written; one that a later
        // rule refuses reads as none rather than hiding the agent.
        agent.persona = self.persona.and_then(|text| Persona::stored(&text));
        agent.system_prompt = self
            .system_prompt
            .and_then(|text| SystemPrompt::stored(&text));
        agent.is_expert_mode = self.is_expert_mode;
        agent.keep_awake = self.keep_awake;
        Ok(agent)
    }
}

impl AgentRepository {
    #[must_use]
    pub fn new(connection: SharedConnection) -> Self {
        Self { connection }
    }

    /// # Errors
    /// `Duplicate` when another agent has the name, ignoring case.
    pub fn insert(&self, agent: &Agent) -> Result<(), PersistenceError> {
        let worktree = agent.worktree.as_ref();
        self.connection.with(|connection| {
            connection
                .execute(
                    "INSERT INTO agent_agents (id, name, name_key, command, working_folder, \
                     project_id, machine_id, status, created_at, worktree_repository, \
                     worktree_base, worktree_branch, worktree_folder, temp_objective, \
                     temp_creator, temp_creator_label, temp_creator_maker, persona, system_prompt, \
                     is_expert_mode, keep_awake) \
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, \
                     ?16, ?17, ?18, ?19, ?20, ?21)",
                    params![
                        agent.id.to_string(),
                        agent.name.as_str(),
                        agent.name.uniqueness_key(),
                        agent.command.as_str(),
                        agent
                            .working_folder
                            .as_ref()
                            .map(|folder| folder.to_string_lossy()),
                        agent.project_id.map(|id| id.to_string()),
                        agent.machine_id.to_string(),
                        agent.status.as_str(),
                        agent.created_at.as_unix_millis(),
                        worktree.map(|worktree| worktree.repository.to_string_lossy()),
                        worktree.map(|worktree| worktree.base.as_str()),
                        worktree.map(|worktree| worktree.branch.as_str()),
                        worktree.map(|worktree| worktree.folder.to_string_lossy()),
                        agent.temp.as_ref().map(|temp| temp.objective.as_str()),
                        agent.temp.as_ref().map(|temp| creator_text(temp.creator)),
                        agent
                            .temp
                            .as_ref()
                            .and_then(|temp| temp.creator_label.as_deref()),
                        agent
                            .temp
                            .as_ref()
                            .and_then(|temp| temp.creator_maker.as_deref()),
                        agent.persona.as_ref().map(Persona::as_str),
                        agent.system_prompt.as_ref().map(SystemPrompt::as_str),
                        agent.is_expert_mode,
                        agent.keep_awake,
                    ],
                )
                .map_err(|error| {
                    PersistenceError::from_insert(error, format!("agent {}", agent.name))
                })?;
            Ok(())
        })
    }

    /// # Errors
    /// A storage failure or a stored row that the domain rejects.
    pub fn find(&self, id: AgentId) -> Result<Option<Agent>, PersistenceError> {
        self.connection
            .with(|connection| read_agent(connection, id))
    }

    /// All agents, oldest first.
    ///
    /// # Errors
    /// A storage failure or a stored row that the domain rejects.
    pub fn list(&self) -> Result<Vec<Agent>, PersistenceError> {
        self.connection.with(|connection| {
            let mut statement =
                connection.prepare(&format!("{SELECT_AGENT} ORDER BY created_at, rowid"))?;
            let rows = statement
                .query_map([], AgentRow::read)?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            rows.into_iter().map(AgentRow::into_agent).collect()
        })
    }

    /// # Errors
    /// `NotFound` when no agent has the id.
    pub fn update_status(&self, id: AgentId, status: AgentStatus) -> Result<(), PersistenceError> {
        self.connection.with(|connection| {
            let changed = connection.execute(
                "UPDATE agent_agents SET status = ?2 WHERE id = ?1",
                params![id.to_string(), status.as_str()],
            )?;
            require_one_row(changed, id)
        })
    }

    /// Sets the status only while the definition version is `version`.
    /// Returns false when the version moved or no agent has the id.
    ///
    /// # Errors
    /// A storage failure.
    pub fn update_status_at_version(
        &self,
        id: AgentId,
        status: AgentStatus,
        version: u32,
    ) -> Result<bool, PersistenceError> {
        self.connection.with(|connection| {
            let changed = connection.execute(
                "UPDATE agent_agents SET status = ?2 WHERE id = ?1 AND definition_version = ?3",
                params![id.to_string(), status.as_str(), version],
            )?;
            Ok(changed > 0)
        })
    }

    /// Stores the task text, or clears all three columns for `None`.
    ///
    /// # Errors
    /// `NotFound` when no agent has the id.
    pub fn update_task(
        &self,
        id: AgentId,
        task: Option<&TaskText>,
    ) -> Result<(), PersistenceError> {
        self.connection.with(|connection| {
            let changed = connection.execute(
                "UPDATE agent_agents SET task_text = ?2, task_set_at = ?3, task_source = ?4 \
                 WHERE id = ?1",
                params![
                    id.to_string(),
                    task.map(TaskText::text),
                    task.map(|task| task.set_at().as_unix_millis()),
                    task.map(|task| task.source().as_str()),
                ],
            )?;
            require_one_row(changed, id)
        })
    }

    /// Replaces the objective of a temp agent.
    ///
    /// # Errors
    /// `NotFound` when no temp agent has the id.
    pub fn update_temp_objective(
        &self,
        id: AgentId,
        objective: &Objective,
    ) -> Result<(), PersistenceError> {
        self.connection.with(|connection| {
            let changed = connection.execute(
                "UPDATE agent_agents SET temp_objective = ?2 \
                 WHERE id = ?1 AND temp_objective IS NOT NULL",
                params![id.to_string(), objective.as_str()],
            )?;
            require_one_row(changed, id)
        })
    }

    /// Replaces the persona of an agent; `None` clears it. A persona is not a
    /// definition field, so the definition version stays (0068 D6).
    ///
    /// # Errors
    /// `NotFound` when no agent has the id.
    pub fn write_persona(
        &self,
        id: AgentId,
        persona: Option<&Persona>,
    ) -> Result<(), PersistenceError> {
        self.connection.with(|connection| {
            let changed = connection.execute(
                "UPDATE agent_agents SET persona = ?2 WHERE id = ?1",
                params![id.to_string(), persona.map(Persona::as_str)],
            )?;
            require_one_row(changed, id)
        })
    }

    /// Replaces the custom system prompt of an agent; `None` clears it, which
    /// needs no Expert mode. A custom text is written only while Expert mode
    /// is on, and the check and the write are one statement, so a switch
    /// turned off in another window refuses the save exactly (0079 D7). The
    /// custom text that was replaced is read in the same step, so the record
    /// of the change names it. A system prompt is not a definition field, so
    /// the definition version stays.
    ///
    /// # Errors
    /// `NotFound` when no agent has the id.
    pub fn write_system_prompt(
        &self,
        id: AgentId,
        system_prompt: Option<&SystemPrompt>,
    ) -> Result<SystemPromptWrite, PersistenceError> {
        self.connection.with(|connection| {
            let previous = read_agent(connection, id)?
                .ok_or_else(|| PersistenceError::NotFound {
                    what: format!("agent {id}"),
                })?
                .system_prompt;
            let Some(text) = system_prompt else {
                if previous.is_none() {
                    return Ok(SystemPromptWrite::NothingToClear);
                }
                connection.execute(
                    "UPDATE agent_agents SET system_prompt = NULL WHERE id = ?1",
                    params![id.to_string()],
                )?;
                return Ok(SystemPromptWrite::Written { previous });
            };
            let changed = connection.execute(
                "UPDATE agent_agents SET system_prompt = ?2 \
                 WHERE id = ?1 AND is_expert_mode = 1",
                params![id.to_string(), text.as_str()],
            )?;
            Ok(if changed == 0 {
                SystemPromptWrite::ExpertModeOff
            } else {
                SystemPromptWrite::Written { previous }
            })
        })
    }

    /// Turns Expert mode on or off for an agent. The custom text stays.
    ///
    /// # Errors
    /// `NotFound` when no agent has the id.
    pub fn write_expert_mode(&self, id: AgentId, is_on: bool) -> Result<(), PersistenceError> {
        self.connection.with(|connection| {
            let changed = connection.execute(
                "UPDATE agent_agents SET is_expert_mode = ?2 WHERE id = ?1",
                params![id.to_string(), is_on],
            )?;
            require_one_row(changed, id)
        })
    }

    /// Replaces the keep-awake switch of an agent. Like the persona, it is not
    /// a definition field, so the definition version stays (0088).
    ///
    /// # Errors
    /// `NotFound` when no agent has the id.
    pub fn write_keep_awake(&self, id: AgentId, is_on: bool) -> Result<(), PersistenceError> {
        self.connection.with(|connection| {
            let changed = connection.execute(
                "UPDATE agent_agents SET keep_awake = ?2 WHERE id = ?1",
                params![id.to_string(), is_on],
            )?;
            require_one_row(changed, id)
        })
    }

    /// The keep-awake state of a CEO; `None` when it has no row.
    ///
    /// # Errors
    /// A storage failure.
    pub fn keep_awake_row(&self, id: AgentId) -> Result<Option<KeepAwakeRow>, PersistenceError> {
        self.connection.with(|connection| {
            Ok(connection
                .query_row(
                    "SELECT short_runs, last_start_at, gave_up, in_flight FROM agent_keep_awake \
                     WHERE agent_id = ?1",
                    params![id.to_string()],
                    |row| {
                        Ok(KeepAwakeRow {
                            short_runs: row.get(0)?,
                            last_start_at: row
                                .get::<_, Option<i64>>(1)?
                                .map(Timestamp::from_unix_millis),
                            gave_up: row.get(2)?,
                            is_in_flight: row.get(3)?,
                        })
                    },
                )
                .optional()?)
        })
    }

    /// Stores the keep-awake state of a CEO, replacing an earlier one.
    ///
    /// # Errors
    /// `NotFound` when no agent has the id.
    pub fn save_keep_awake_row(
        &self,
        id: AgentId,
        row: &KeepAwakeRow,
    ) -> Result<(), PersistenceError> {
        self.connection.with(|connection| {
            connection
                .execute(
                    "INSERT INTO agent_keep_awake (agent_id, short_runs, last_start_at, gave_up, \
                     in_flight) VALUES (?1, ?2, ?3, ?4, ?5) \
                     ON CONFLICT(agent_id) DO UPDATE SET short_runs = excluded.short_runs, \
                     last_start_at = excluded.last_start_at, gave_up = excluded.gave_up, \
                     in_flight = excluded.in_flight",
                    params![
                        id.to_string(),
                        row.short_runs,
                        row.last_start_at.map(Timestamp::as_unix_millis),
                        row.gave_up,
                        row.is_in_flight
                    ],
                )
                .map_err(|error| match constraint_of(&error) {
                    Some(SQLITE_CONSTRAINT_FOREIGNKEY) => PersistenceError::NotFound {
                        what: format!("agent {id}"),
                    },
                    _ => error.into(),
                })?;
            Ok(())
        })
    }

    /// Writes the definition of `next` over `current`, when the stored version
    /// is still the one of `current` and, for a change of command, working
    /// folder, or project, the status does not lock the definition. Those
    /// changes first fill the agent's sessions that have no origin with what
    /// `current` started under, in the same transaction (0037).
    ///
    /// # Errors
    /// A storage failure or a stored row that the domain rejects. A refused
    /// write is an outcome, not an error.
    pub fn update_definition(
        &self,
        current: &Agent,
        next: &Agent,
    ) -> Result<DefinitionOutcome, PersistenceError> {
        Ok(self
            .update_definition_approved(current, next, &DefinitionApproval::default())?
            .outcome)
    }

    /// As [`Self::update_definition`], with the approved columns of the
    /// changed command and working folder written in the same transaction.
    ///
    /// # Errors
    /// As [`Self::update_definition`].
    pub fn update_definition_approved(
        &self,
        current: &Agent,
        next: &Agent,
        approval: &DefinitionApproval,
    ) -> Result<DefinitionWrite, PersistenceError> {
        let locked_fields: Vec<DefinitionField> = current
            .changed_fields(next)
            .into_iter()
            .filter(|field| field.is_locked_by_status())
            .collect();
        self.connection.with(|connection| {
            let transaction = connection.transaction()?;
            let written = write_definition(&transaction, current, next, !locked_fields.is_empty())?;
            let mut dropped_pending = Vec::new();
            let outcome = match written {
                Written::Row => {
                    if !locked_fields.is_empty() {
                        fill_session_origin(&transaction, current)?;
                    }
                    dropped_pending = write_approval(&transaction, current, next, approval)?;
                    read_agent(&transaction, current.id)?
                        .map_or(DefinitionOutcome::NotFound, |agent| {
                            DefinitionOutcome::Kept(Box::new(agent))
                        })
                }
                Written::NoRow => refusal_of(&transaction, current, locked_fields)?,
                Written::Taken => DefinitionOutcome::Taken,
                Written::UnknownProject => DefinitionOutcome::UnknownProject,
            };
            transaction.commit()?;
            Ok(DefinitionWrite {
                outcome,
                dropped_pending,
            })
        })
    }

    /// Copies the stored command and working folder to the approved ones and
    /// clears both agent-change marks.
    ///
    /// # Errors
    /// `NotFound` when no agent has the id.
    pub fn approve_current(&self, id: AgentId) -> Result<(), PersistenceError> {
        self.connection.with(|connection| {
            let changed = connection.execute(
                "UPDATE agent_agents SET approved_command = command, \
                 approved_folder = COALESCE(working_folder, ''), \
                 agent_command_by = NULL, agent_command_at = NULL, \
                 agent_folder_by = NULL, agent_folder_at = NULL WHERE id = ?1",
                [id.to_string()],
            )?;
            require_one_row(changed, id)
        })
    }

    /// Stores a pending own change in one write, so its fields wait together
    /// or not at all. A newer value of a field replaces it.
    ///
    /// # Errors
    /// `NotFound` when no agent has the id.
    pub fn set_pending(
        &self,
        id: AgentId,
        change: OwnChange<'_>,
        item_id: &str,
    ) -> Result<(), PersistenceError> {
        self.connection.with(|connection| {
            let changed = connection.execute(
                "UPDATE agent_agents SET pending_command = COALESCE(?2, pending_command), \
                 pending_folder = COALESCE(?3, pending_folder), pending_item_id = ?4 \
                 WHERE id = ?1",
                params![id.to_string(), change.command, change.folder, item_id],
            )?;
            require_one_row(changed, id)
        })
    }

    /// Returns the pending value of a field and clears it.
    ///
    /// # Errors
    /// A storage failure.
    pub fn take_pending(
        &self,
        id: AgentId,
        field: ApprovedField,
    ) -> Result<Option<PendingValue>, PersistenceError> {
        self.connection.with(|connection| {
            let transaction = connection.transaction()?;
            let taken = read_pending(&transaction, id, field)?;
            if taken.is_some() {
                clear_pending_column(&transaction, id, field)?;
            }
            transaction.commit()?;
            Ok(taken)
        })
    }

    /// Clears the pending value of a field; true when there was one.
    ///
    /// # Errors
    /// A storage failure.
    pub fn clear_pending(
        &self,
        id: AgentId,
        field: ApprovedField,
    ) -> Result<bool, PersistenceError> {
        Ok(self.take_pending(id, field)?.is_some())
    }

    /// The approved values, the agent-change marks, and the pending values;
    /// `None` when no agent has the id.
    ///
    /// # Errors
    /// A storage failure.
    pub fn approved_settings(
        &self,
        id: AgentId,
    ) -> Result<Option<ApprovedSettings>, PersistenceError> {
        self.connection.with(|connection| {
            let row = connection
                .query_row(
                    "SELECT approved_command, approved_folder, \
                     agent_command_by, agent_command_at, agent_folder_by, agent_folder_at, \
                     pending_command, pending_folder, pending_item_id \
                     FROM agent_agents WHERE id = ?1",
                    [id.to_string()],
                    |row| {
                        Ok((
                            row.get::<_, Option<String>>(0)?,
                            row.get::<_, Option<String>>(1)?,
                            (
                                row.get::<_, Option<String>>(2)?,
                                row.get::<_, Option<i64>>(3)?,
                            ),
                            (
                                row.get::<_, Option<String>>(4)?,
                                row.get::<_, Option<i64>>(5)?,
                            ),
                            row.get::<_, Option<String>>(6)?,
                            row.get::<_, Option<String>>(7)?,
                            row.get::<_, Option<String>>(8)?,
                        ))
                    },
                )
                .optional()?;
            Ok(row.map(
                |(
                    command,
                    folder,
                    command_mark,
                    folder_mark,
                    pending_command,
                    pending_folder,
                    item,
                )| {
                    let pending = |value: Option<String>| {
                        value.map(|value| PendingValue {
                            value,
                            item_id: item.clone(),
                        })
                    };
                    ApprovedSettings {
                        command,
                        folder,
                        command_changed_by_agent: change_mark(command_mark),
                        folder_changed_by_agent: change_mark(folder_mark),
                        pending_command: pending(pending_command),
                        pending_folder: pending(pending_folder),
                    }
                },
            ))
        })
    }

    /// # Errors
    /// `NotFound` when no agent has the id.
    pub fn delete(&self, id: AgentId) -> Result<(), PersistenceError> {
        self.connection.with(|connection| {
            let changed =
                connection.execute("DELETE FROM agent_agents WHERE id = ?1", [id.to_string()])?;
            require_one_row(changed, id)
        })
    }

    /// Marks every agent that still shows a running status as `interrupted`
    /// and returns how many changed. The server calls it once at start, when no
    /// session can be alive (FR-004).
    ///
    /// # Errors
    /// A storage failure.
    pub fn mark_running_as_interrupted(&self) -> Result<usize, PersistenceError> {
        self.connection.with(|connection| {
            let running = AgentStatus::RUNNING.map(AgentStatus::as_str);
            let changed = connection.execute(
                "UPDATE agent_agents SET status = ?4 WHERE status IN (?1, ?2, ?3)",
                params![
                    running[0],
                    running[1],
                    running[2],
                    AgentStatus::Interrupted.as_str()
                ],
            )?;
            Ok(changed)
        })
    }
}

/// The columns that one approved field uses.
struct ApprovedColumns {
    approved: &'static str,
    agent_by: &'static str,
    agent_at: &'static str,
    pending: &'static str,
}

const fn columns_of(field: ApprovedField) -> ApprovedColumns {
    match field {
        ApprovedField::Command => ApprovedColumns {
            approved: "approved_command",
            agent_by: "agent_command_by",
            agent_at: "agent_command_at",
            pending: "pending_command",
        },
        ApprovedField::WorkingFolder => ApprovedColumns {
            approved: "approved_folder",
            agent_by: "agent_folder_by",
            agent_at: "agent_folder_at",
            pending: "pending_folder",
        },
    }
}

/// A mark that is half stored, or whose id the domain cannot read, reads as
/// no mark: the next change overwrites it.
fn change_mark((by, at): (Option<String>, Option<i64>)) -> Option<AgentChangeMark> {
    let (Some(by), Some(at)) = (by, at) else {
        return None;
    };
    Some(AgentChangeMark {
        agent_id: by.parse().ok()?,
        at: Timestamp::from_unix_millis(at),
    })
}

/// Writes the approved columns of the command and the working folder that the
/// kept save changed, and returns the pending changes that the person's save
/// dropped.
fn write_approval(
    connection: &Connection,
    current: &Agent,
    next: &Agent,
    approval: &DefinitionApproval,
) -> Result<Vec<ApprovedField>, PersistenceError> {
    let mut dropped = Vec::new();
    for field in current
        .changed_fields(next)
        .into_iter()
        .filter_map(ApprovedField::from_definition)
    {
        if approval.is_person_approved {
            let value = match field {
                ApprovedField::Command => next.command.as_str().to_owned(),
                ApprovedField::WorkingFolder => next
                    .working_folder
                    .as_ref()
                    .map_or_default(|folder| folder.to_string_lossy().into_owned()),
            };
            let columns = columns_of(field);
            connection.execute(
                &format!(
                    "UPDATE agent_agents SET {} = ?2, {} = NULL, {} = NULL WHERE id = ?1",
                    columns.approved, columns.agent_by, columns.agent_at
                ),
                params![current.id.to_string(), value],
            )?;
            if read_pending(connection, current.id, field)?.is_some() {
                clear_pending_column(connection, current.id, field)?;
                dropped.push(field);
            }
        } else if let Some(mark) = approval.agent_change {
            let columns = columns_of(field);
            connection.execute(
                &format!(
                    "UPDATE agent_agents SET {} = ?2, {} = ?3 WHERE id = ?1",
                    columns.agent_by, columns.agent_at
                ),
                params![
                    current.id.to_string(),
                    mark.agent_id.to_string(),
                    mark.at.as_unix_millis()
                ],
            )?;
        }
    }
    Ok(dropped)
}

fn read_pending(
    connection: &Connection,
    id: AgentId,
    field: ApprovedField,
) -> Result<Option<PendingValue>, PersistenceError> {
    let columns = columns_of(field);
    let row = connection
        .query_row(
            &format!(
                "SELECT {}, pending_item_id FROM agent_agents WHERE id = ?1",
                columns.pending
            ),
            [id.to_string()],
            |row| {
                Ok((
                    row.get::<_, Option<String>>(0)?,
                    row.get::<_, Option<String>>(1)?,
                ))
            },
        )
        .optional()?;
    Ok(row.and_then(|(value, item_id)| value.map(|value| PendingValue { value, item_id })))
}

/// Clears one pending column, and the item id when no pending value is left.
fn clear_pending_column(
    connection: &Connection,
    id: AgentId,
    field: ApprovedField,
) -> Result<(), PersistenceError> {
    let columns = columns_of(field);
    connection.execute(
        &format!(
            "UPDATE agent_agents SET {} = NULL WHERE id = ?1",
            columns.pending
        ),
        [id.to_string()],
    )?;
    connection.execute(
        "UPDATE agent_agents SET pending_item_id = NULL \
         WHERE id = ?1 AND pending_command IS NULL AND pending_folder IS NULL",
        [id.to_string()],
    )?;
    Ok(())
}

fn read_agent(connection: &Connection, id: AgentId) -> Result<Option<Agent>, PersistenceError> {
    let row = connection
        .query_row(
            &format!("{SELECT_AGENT} WHERE id = ?1"),
            [id.to_string()],
            AgentRow::read,
        )
        .optional()?;
    row.map(AgentRow::into_agent).transpose()
}

/// What one definition write did, before the reason of a miss is read.
enum Written {
    Row,
    NoRow,
    Taken,
    UnknownProject,
}

/// Writes when a row matches the id, the version, and, for a change that the
/// status can lock, a status that does not lock it. A name that another agent
/// has is `Taken`; a project that was deleted since the check is
/// `UnknownProject`.
fn write_definition(
    connection: &Connection,
    current: &Agent,
    next: &Agent,
    is_status_checked: bool,
) -> Result<Written, PersistenceError> {
    let locking = AgentStatus::LOCKS_DEFINITION.map(AgentStatus::as_str);
    let result = connection.execute(
        "UPDATE agent_agents SET name = ?3, name_key = ?4, command = ?5, \
         working_folder = ?6, project_id = ?7, definition_version = definition_version + 1 \
         WHERE id = ?1 AND definition_version = ?2 \
         AND (?8 = 0 OR status NOT IN (?9, ?10, ?11, ?12))",
        params![
            current.id.to_string(),
            current.definition_version,
            next.name.as_str(),
            next.name.uniqueness_key(),
            next.command.as_str(),
            next.working_folder
                .as_ref()
                .map(|folder| folder.to_string_lossy()),
            next.project_id.map(|id| id.to_string()),
            is_status_checked,
            locking[0],
            locking[1],
            locking[2],
            locking[3],
        ],
    );
    match result {
        Ok(0) => Ok(Written::NoRow),
        Ok(_) => Ok(Written::Row),
        Err(error) => match constraint_of(&error) {
            Some(SQLITE_CONSTRAINT_UNIQUE) => Ok(Written::Taken),
            Some(SQLITE_CONSTRAINT_FOREIGNKEY) => Ok(Written::UnknownProject),
            _ => Err(error.into()),
        },
    }
}

fn constraint_of(error: &rusqlite::Error) -> Option<i32> {
    match error {
        rusqlite::Error::SqliteFailure(failure, _) => Some(failure.extended_code),
        _ => None,
    }
}

/// Why the write matched no row: the agent is gone, another write moved the
/// version, or the status keeps the fields.
fn refusal_of(
    connection: &Connection,
    current: &Agent,
    locked_fields: Vec<DefinitionField>,
) -> Result<DefinitionOutcome, PersistenceError> {
    let stored_version = connection
        .query_row(
            "SELECT definition_version FROM agent_agents WHERE id = ?1",
            [current.id.to_string()],
            |row| row.get::<_, u32>(0),
        )
        .optional()?;
    Ok(match stored_version {
        None => DefinitionOutcome::NotFound,
        Some(version) if version != current.definition_version => DefinitionOutcome::VersionMoved,
        Some(_) => DefinitionOutcome::Locked(locked_fields),
    })
}

/// Gives the agent's sessions from before the origin was stored the program
/// and effective folder that the agent had before the change, so the change
/// cannot make them look as if they started under the new definition.
fn fill_session_origin(connection: &Connection, current: &Agent) -> Result<(), PersistenceError> {
    let project_folder = project_folder_of(connection, current)?;
    let folder = current.effective_folder(project_folder.as_deref());
    connection.execute(
        "UPDATE agent_sessions SET program = COALESCE(program, ?2), \
         folder = COALESCE(folder, ?3) \
         WHERE agent_id = ?1 AND (program IS NULL OR folder IS NULL)",
        params![
            current.id.to_string(),
            command_program_stem(&current.command),
            folder.map(|folder| folder.to_string_lossy().into_owned()),
        ],
    )?;
    Ok(())
}

/// Gives every session of the agents that start in the folder of the project
/// the program and folder of now, where it has none (0097).
pub(super) fn fill_origin_of_project_sessions(
    connection: &Connection,
    project_id: ProjectId,
) -> Result<(), PersistenceError> {
    let mut statement = connection.prepare(&format!("{SELECT_AGENT} WHERE project_id = ?1"))?;
    let rows = statement
        .query_map([project_id.to_string()], AgentRow::read)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for row in rows {
        let agent = row.into_agent()?;
        if agent.starts_in_project_folder() {
            fill_session_origin(connection, &agent)?;
        }
    }
    Ok(())
}

fn project_folder_of(
    connection: &Connection,
    agent: &Agent,
) -> Result<Option<PathBuf>, PersistenceError> {
    let Some(project_id) = agent.project_id else {
        return Ok(None);
    };
    let folder = connection
        .query_row(
            "SELECT folder FROM agent_projects WHERE id = ?1",
            [project_id.to_string()],
            |row| row.get::<_, String>(0),
        )
        .optional()?;
    Ok(folder.map(PathBuf::from))
}

fn require_one_row(changed: usize, id: AgentId) -> Result<(), PersistenceError> {
    if changed == 0 {
        return Err(PersistenceError::NotFound {
            what: format!("agent {id}"),
        });
    }
    Ok(())
}
