// SPDX-License-Identifier: AGPL-3.0-or-later

//! Changing the definition of an agent: its name, command, working folder,
//! and project (0037).

use std::path::{Path, PathBuf};

use crate::entities::Agent;
use crate::errors::AgentError;
use crate::services::split_command;
use crate::value_objects::{AgentCommand, DisplayName, ProjectId};

const WORKTREE_LOCK_MESSAGE: &str =
    "an agent with its own worktree keeps its working folder and project";

/// A field of the definition that a change can name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DefinitionField {
    Name,
    Command,
    WorkingFolder,
    Project,
}

impl DefinitionField {
    /// The wire field name (`project_id` for the project). The action record
    /// names the project field `project`, so it must not reuse this.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Command => "command",
            Self::WorkingFolder => "working_folder",
            Self::Project => "project_id",
        }
    }

    /// The name the record and the notification use: `project` for the
    /// project field, the wire name for the others.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Project => "project",
            other => other.as_str(),
        }
    }

    /// True for the fields that a running agent keeps (FR-003). The name
    /// changes in any status.
    #[must_use]
    pub const fn is_locked_by_status(self) -> bool {
        !matches!(self, Self::Name)
    }
}

/// The rule a field broke.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DefinitionRule {
    Empty,
    TooLong,
    Taken,
    Unreadable,
    UnknownProject,
    Relative,
    NoFolderOrProject,
    Locked,
}

impl DefinitionRule {
    /// The wire name of the rule.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::TooLong => "too_long",
            Self::Taken => "taken",
            Self::Unreadable => "unreadable",
            Self::UnknownProject => "unknown_project",
            Self::Relative => "relative",
            Self::NoFolderOrProject => "no_folder_or_project",
            Self::Locked => "locked",
        }
    }
}

/// One field that a change cannot take, with the reason as text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldFailure {
    pub field: DefinitionField,
    pub rule: DefinitionRule,
    pub message: String,
}

impl FieldFailure {
    #[must_use]
    pub fn new(field: DefinitionField, rule: DefinitionRule, message: impl Into<String>) -> Self {
        Self {
            field,
            rule,
            message: message.into(),
        }
    }

    /// Another agent has the name, ignoring case. The store decides this.
    #[must_use]
    pub fn taken_name() -> Self {
        Self::new(
            DefinitionField::Name,
            DefinitionRule::Taken,
            "another agent already has this name",
        )
    }

    /// An archived agent has the name, ignoring case (0044 D13).
    #[must_use]
    pub fn name_taken_by_archived() -> Self {
        Self::new(
            DefinitionField::Name,
            DefinitionRule::Taken,
            "an archived agent already has this name; restore or delete it first",
        )
    }

    /// The project does not exist (anymore).
    #[must_use]
    pub fn unknown_project() -> Self {
        Self::new(
            DefinitionField::Project,
            DefinitionRule::UnknownProject,
            "the project does not exist",
        )
    }

    fn from_error(field: DefinitionField, rule: DefinitionRule, error: &AgentError) -> Self {
        Self::new(field, rule, error.to_string())
    }
}

/// The fields a save names. A field left out is not changed; a field equal to
/// the stored one is dropped before any check (FR-009).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DefinitionChange {
    pub name: Option<String>,
    pub command: Option<String>,
    /// An empty path clears the folder, so the agent uses its project.
    pub working_folder: Option<PathBuf>,
    /// `Some(None)` clears the project.
    pub project_id: Option<Option<ProjectId>>,
}

/// What the store did with a definition save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DefinitionOutcome {
    /// Written; the agent carries the new version.
    Kept(Box<Agent>),
    /// Another save or a start moved the version first.
    VersionMoved,
    /// The agent is in a status that keeps these fields.
    Locked(Vec<DefinitionField>),
    NotFound,
    /// Another agent has the name, ignoring case.
    Taken,
    /// The project was deleted between the check and the write.
    UnknownProject,
}

/// What a change does to one field whose cleared state is a value itself.
enum Edit<T> {
    Keep,
    Set(T),
}

impl Agent {
    /// The agent as the change would leave it, through the rules of a create
    /// and of the command. Every failing field is named, not only the first
    /// (FR-004). The status is not read here: the store checks it with the
    /// write, so a start cannot slip between the check and the save.
    ///
    /// # Errors
    /// One failure per field that breaks a rule or is locked by the agent's
    /// own worktree.
    pub fn redefine(&self, change: &DefinitionChange) -> Result<Self, Vec<FieldFailure>> {
        let mut next = self.clone();
        let mut failures = Vec::new();
        collect(self.changed_name(change), &mut failures, |name| {
            next.name = name;
        });
        collect(self.changed_command(change), &mut failures, |command| {
            next.command = command;
        });
        let folder = self.changed_folder(change);
        let project = self.changed_project(change);
        let folder_failed = folder.is_err();
        if self.worktree.is_some() {
            lock_for_worktree(&folder, &project, &mut failures);
        } else {
            match folder {
                Ok(Edit::Set(folder)) => next.working_folder = folder,
                Ok(Edit::Keep) => {}
                Err(failure) => failures.push(failure),
            }
            if let Edit::Set(project) = project {
                next.project_id = project;
            }
        }
        let left_without_place = next.working_folder.is_none() && next.project_id.is_none();
        if left_without_place && !folder_failed {
            failures.push(FieldFailure::from_error(
                DefinitionField::WorkingFolder,
                DefinitionRule::NoFolderOrProject,
                &AgentError::NoWorkingFolderOrProject,
            ));
        }
        if failures.is_empty() {
            Ok(next)
        } else {
            Err(failures)
        }
    }

    /// The fields in which `next` differs from this agent.
    #[must_use]
    pub fn changed_fields(&self, next: &Self) -> Vec<DefinitionField> {
        [
            (DefinitionField::Name, self.name != next.name),
            (DefinitionField::Command, self.command != next.command),
            (
                DefinitionField::WorkingFolder,
                self.working_folder != next.working_folder,
            ),
            (DefinitionField::Project, self.project_id != next.project_id),
        ]
        .into_iter()
        .filter_map(|(field, is_changed)| is_changed.then_some(field))
        .collect()
    }

    fn changed_name(&self, change: &DefinitionChange) -> Result<Option<DisplayName>, FieldFailure> {
        let Some(text) = &change.name else {
            return Ok(None);
        };
        let name = DisplayName::parse("name", text).map_err(|error| {
            let rule = match error {
                AgentError::TooLong { .. } => DefinitionRule::TooLong,
                _ => DefinitionRule::Empty,
            };
            FieldFailure::from_error(DefinitionField::Name, rule, &error)
        })?;
        Ok((name != self.name).then_some(name))
    }

    fn changed_command(
        &self,
        change: &DefinitionChange,
    ) -> Result<Option<AgentCommand>, FieldFailure> {
        let Some(text) = &change.command else {
            return Ok(None);
        };
        if text.trim() == self.command.as_str() {
            return Ok(None);
        }
        let command = AgentCommand::parse(text).map_err(|error| {
            FieldFailure::from_error(DefinitionField::Command, DefinitionRule::Empty, &error)
        })?;
        split_command(&command).map_err(|error| {
            FieldFailure::from_error(DefinitionField::Command, DefinitionRule::Unreadable, &error)
        })?;
        Ok(Some(command))
    }

    fn changed_folder(
        &self,
        change: &DefinitionChange,
    ) -> Result<Edit<Option<PathBuf>>, FieldFailure> {
        let Some(folder) = &change.working_folder else {
            return Ok(Edit::Keep);
        };
        let folder = (!folder.as_os_str().is_empty()).then(|| folder.clone());
        if folder == self.working_folder {
            return Ok(Edit::Keep);
        }
        if folder
            .as_deref()
            .is_some_and(|path| !Path::is_absolute(path))
        {
            return Err(FieldFailure::from_error(
                DefinitionField::WorkingFolder,
                DefinitionRule::Relative,
                &AgentError::RelativePath {
                    field: "working folder",
                },
            ));
        }
        Ok(Edit::Set(folder))
    }

    fn changed_project(&self, change: &DefinitionChange) -> Edit<Option<ProjectId>> {
        match change.project_id {
            Some(project) if project != self.project_id => Edit::Set(project),
            _ => Edit::Keep,
        }
    }
}

/// Applies a field that changed, or keeps its failure.
fn collect<T>(
    result: Result<Option<T>, FieldFailure>,
    failures: &mut Vec<FieldFailure>,
    apply: impl FnOnce(T),
) {
    match result {
        Ok(Some(value)) => apply(value),
        Ok(None) => {}
        Err(failure) => failures.push(failure),
    }
}

/// An agent with its own worktree changes neither folder nor project; a field
/// that would change is a `locked` failure, and one with a rule failure keeps
/// that failure.
fn lock_for_worktree(
    folder: &Result<Edit<Option<PathBuf>>, FieldFailure>,
    project: &Edit<Option<ProjectId>>,
    failures: &mut Vec<FieldFailure>,
) {
    let wanted = [
        (
            DefinitionField::WorkingFolder,
            matches!(folder, Ok(Edit::Set(_))),
        ),
        (DefinitionField::Project, matches!(project, Edit::Set(_))),
    ];
    if let Err(failure) = folder {
        failures.push(failure.clone());
    }
    for (field, is_changing) in wanted {
        if is_changing {
            failures.push(FieldFailure::new(
                field,
                DefinitionRule::Locked,
                WORKTREE_LOCK_MESSAGE,
            ));
        }
    }
}

#[cfg(test)]
#[path = "definition.tests.rs"]
mod tests;
