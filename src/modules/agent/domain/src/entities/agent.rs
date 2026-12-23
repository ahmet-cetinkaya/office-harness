// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::{Path, PathBuf};

use kernel::{AgentId, Timestamp};

use crate::enums::{AgentStatus, StatusEvent};
use crate::errors::AgentError;
use crate::services::next_status;
use crate::value_objects::{
    AgentCommand, AgentWorktree, ArchiveMark, DisplayName, MachineId, Persona, ProjectId,
    SystemPrompt, TaskText, TempMark,
};

/// The version of a definition that was never changed.
pub const FIRST_DEFINITION_VERSION: u32 = 1;

/// An agent definition and its status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Agent {
    pub id: AgentId,
    pub name: DisplayName,
    pub command: AgentCommand,
    /// Empty means the project folder.
    pub working_folder: Option<PathBuf>,
    pub project_id: Option<ProjectId>,
    pub machine_id: MachineId,
    pub status: AgentStatus,
    pub created_at: Timestamp,
    /// The last task the office gave the agent, if any (0011).
    pub task: Option<TaskText>,
    /// The agent's own branch and worktree, when it was created with one
    /// (0010). The working folder then lies inside the worktree.
    pub worktree: Option<AgentWorktree>,
    /// Present for a temp agent: its objective and who made it (0020).
    pub temp: Option<TempMark>,
    /// Rises by one with each kept definition change, so a start and a save
    /// never mix old and new values (0037).
    pub definition_version: u32,
    /// Present while the agent is archived (0044): the office keeps its row
    /// but does not run it or count it.
    pub archive: Option<ArchiveMark>,
    /// How the person wants the agent to work, given in its briefing (0068).
    /// Not a definition field: a change takes no lock and no version.
    pub persona: Option<Persona>,
    /// The custom system prompt the person gave this agent in Expert mode
    /// (0079). `None` means the default text of its role. Not a definition
    /// field: a change takes no lock and no version.
    pub system_prompt: Option<SystemPrompt>,
    /// Whether the person turned Expert mode on for this agent, which lets
    /// them change its system prompt (0079). Off for a new agent.
    pub is_expert_mode: bool,
    /// Whether the office keeps this agent awake while it is a CEO of the
    /// tree (0088). The agent store has no role, so the switch counts only
    /// where the hierarchy gives the agent that role. Not a definition field.
    pub keep_awake: bool,
}

impl Agent {
    /// A new agent that never ran, so it shows `stopped`.
    ///
    /// # Errors
    /// `RelativePath` when the working folder is not absolute, and
    /// `NoWorkingFolderOrProject` when the agent has neither.
    pub fn new(
        id: AgentId,
        name: DisplayName,
        command: AgentCommand,
        working_folder: Option<PathBuf>,
        project_id: Option<ProjectId>,
        machine_id: MachineId,
        created_at: Timestamp,
    ) -> Result<Self, AgentError> {
        if working_folder
            .as_ref()
            .is_some_and(|folder| !folder.is_absolute())
        {
            return Err(AgentError::RelativePath {
                field: "working folder",
            });
        }
        Self::stored(
            id,
            name,
            command,
            working_folder,
            project_id,
            machine_id,
            created_at,
        )
    }

    /// An agent as the office stored it. Its working folder is not judged
    /// again: an import may bring a folder of another system (0061), which the
    /// agent cannot start in until the person edits it.
    ///
    /// # Errors
    /// `NoWorkingFolderOrProject` when the agent has neither.
    pub fn stored(
        id: AgentId,
        name: DisplayName,
        command: AgentCommand,
        working_folder: Option<PathBuf>,
        project_id: Option<ProjectId>,
        machine_id: MachineId,
        created_at: Timestamp,
    ) -> Result<Self, AgentError> {
        if working_folder.is_none() && project_id.is_none() {
            return Err(AgentError::NoWorkingFolderOrProject);
        }
        Ok(Self {
            id,
            name,
            command,
            working_folder,
            project_id,
            machine_id,
            status: AgentStatus::Stopped,
            created_at,
            task: None,
            worktree: None,
            temp: None,
            definition_version: FIRST_DEFINITION_VERSION,
            archive: None,
            persona: None,
            system_prompt: None,
            is_expert_mode: false,
            keep_awake: true,
        })
    }

    #[must_use]
    pub const fn is_archived(&self) -> bool {
        self.archive.is_some()
    }

    /// The folder the agent's CLI starts in: its working folder, else the
    /// folder of its project, which the caller reads (0010/FR-002).
    #[must_use]
    pub fn effective_folder(&self, project_folder: Option<&Path>) -> Option<PathBuf> {
        self.working_folder
            .clone()
            .or_else(|| project_folder.map(Path::to_path_buf))
    }

    /// Whether the agent starts in the folder of its project: it has neither
    /// a working folder nor a worktree of its own (0097 Terms, folder agent).
    #[must_use]
    pub const fn starts_in_project_folder(&self) -> bool {
        self.working_folder.is_none() && self.worktree.is_none() && self.project_id.is_some()
    }

    /// Moves the agent along the status state machine.
    ///
    /// # Errors
    /// `InvalidTransition` when the event is not allowed in the current status.
    pub fn apply(&mut self, event: StatusEvent) -> Result<(), AgentError> {
        self.status = next_status(self.status, event)?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "agent.tests.rs"]
mod tests;
