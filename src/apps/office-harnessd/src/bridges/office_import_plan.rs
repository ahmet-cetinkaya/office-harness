// SPDX-License-Identifier: AGPL-3.0-or-later

//! The rows of one import, mapped from the records of a checked file before
//! any lock is taken, and written into the stores in the order of the data
//! model (ADR 0001): parents before children, so every foreign key holds.

use std::collections::HashMap;

use agent_infrastructure::persistence::backup_store as agent_store;
use backup_application::BackupError;
use backup_domain::{Counts, Link, OfficeDocument, Team};
use board_infrastructure::persistence::backup_store::{self as board_store, BoardBackupRows};
use hierarchy_domain::TeamId;
use hierarchy_infrastructure::persistence::HierarchyBackupRows;
use hierarchy_infrastructure::persistence::backup_store as hierarchy_store;
use kernel::{AgentId, ProjectId, TextRedactor, Timestamp, visible_text};
use memory_infrastructure::persistence::backup_store::{self as memory_store, MemoryBackupRow};
use rusqlite::Transaction;
use schedule_infrastructure::persistence::backup_store::{
    self as schedule_store, ScheduleBackupRows,
};
use template_infrastructure::persistence::backup_store::{
    self as template_store, TemplateBackupRows,
};

use super::backup_mapping::ImportIds;
use super::backup_mapping::agents::import_agents;
use super::backup_mapping::cards::import_cards;
use super::backup_mapping::hierarchy::import_hierarchy;
use super::backup_mapping::memory::import_memory;
use super::backup_mapping::schedules::import_schedules;
use super::backup_mapping::templates::import_templates;
use super::office_backup_rules_bridge::storage_error;

pub(super) struct ImportPlan {
    agents: agent_store::AgentBackupRows,
    hierarchy: HierarchyBackupRows,
    templates: TemplateBackupRows,
    schedules: ScheduleBackupRows,
    cards: BoardBackupRows,
    memory: Vec<MemoryBackupRow>,
    imported_at: i64,
}

impl ImportPlan {
    /// Gives every project, agent, and team its new id, then maps every
    /// record to the rows of its module. `redactor` replaces the values that
    /// this office keeps secret in the memory entries.
    pub(super) fn of(
        document: &OfficeDocument,
        imported_at: i64,
        redactor: &dyn TextRedactor,
    ) -> Result<Self, BackupError> {
        let ids = new_ids(document);
        let agent_names: HashMap<String, String> = document
            .agents
            .iter()
            .map(|agent| (agent.reference.clone(), agent.name.clone()))
            .collect();
        Ok(Self {
            agents: import_agents(
                &document.projects,
                &document.agents,
                &document.tasks,
                &document.task_sessions,
                &document.settings,
                &ids,
            )
            .map_err(storage_error)?,
            hierarchy: import_hierarchy(&document.teams, &document.agents, &ids),
            templates: import_templates(&document.templates, imported_at),
            schedules: import_schedules(&document.schedules, &ids, &agent_names),
            cards: import_cards(&document.cards, &ids),
            memory: import_memory(&document.memory_entries, &ids, redactor),
            imported_at,
        })
    }

    /// Writes every store in one go. The caller owns the transaction and
    /// rolls it back on the first error.
    pub(super) fn write_into(&self, transaction: &Transaction) -> Result<(), BackupError> {
        agent_store::write(transaction, &self.agents).map_err(storage_error)?;
        hierarchy_store::write(transaction, &self.hierarchy).map_err(storage_error)?;
        template_store::write(transaction, &self.templates).map_err(storage_error)?;
        board_store::write(transaction, &self.cards).map_err(storage_error)?;
        schedule_store::write(transaction, &self.schedules, self.imported_at)
            .map_err(storage_error)?;
        let imported_at = Timestamp::from_unix_millis(self.imported_at);
        memory_store::write(transaction, &self.memory, imported_at).map_err(storage_error)
    }

    /// The records that the write makes: a task session of an agent that the
    /// file does not carry is not among them (OD-5).
    pub(super) fn counts(&self) -> Counts {
        Counts {
            projects: self.agents.projects.len() as u64,
            agents: self.agents.agents.len() as u64,
            teams: self.hierarchy.teams.len() as u64,
            templates: self.templates.templates.len() as u64,
            schedules: self.schedules.schedules.len() as u64,
            cards: self.cards.cards.len() as u64,
            tasks: self.agents.tasks.len() as u64,
            task_sessions: self.agents.task_sessions.len() as u64,
            memory_entries: self.memory.len() as u64,
        }
    }

    /// The titles of the pinned memory entries, in visible form.
    pub(super) fn pinned_titles(&self) -> Vec<String> {
        self.memory
            .iter()
            .filter(|row| row.entry.pinned_at.is_some())
            .map(|row| visible_text(&row.entry.content.title))
            .collect()
    }

    /// The off reason of each schedule, in the order of the file.
    pub(super) fn schedule_off_reasons(&self) -> Vec<String> {
        self.schedules
            .schedules
            .iter()
            .map(|row| {
                row.off_reason
                    .map_or_else(String::new, |reason| reason.as_str().to_owned())
            })
            .collect()
    }

    /// The new id of each created agent, in the order of the file.
    pub(super) fn created_agent_ids(&self) -> Vec<AgentId> {
        self.agents
            .agents
            .iter()
            .filter_map(|agent| AgentId::from_uuid_text(&agent.id))
            .collect()
    }
}

fn new_ids(document: &OfficeDocument) -> ImportIds {
    ImportIds {
        projects: new_id_for(
            document.projects.iter().map(|project| &project.reference),
            || ProjectId::generate().as_uuid_text(),
        ),
        agents: new_id_for(document.agents.iter().map(|agent| &agent.reference), || {
            AgentId::generate().as_uuid_text()
        }),
        teams: new_id_for(
            document
                .teams
                .iter()
                .filter(|team| lead_has_place(document, team))
                .map(|team| &team.reference),
            || TeamId::generate().as_uuid_text(),
        ),
    }
}

/// A team whose lead has no place (its parent is not in the file) is not
/// written, and its members join no team: the same as an export leaves out a
/// team whose lead is a temp (plan D4). Without an id the team and its
/// members are left out of every mapping.
fn lead_has_place(document: &OfficeDocument, team: &Team) -> bool {
    document
        .agents
        .iter()
        .find(|agent| team.lead.as_deref() == Some(agent.reference.as_str()))
        .is_none_or(|lead| !matches!(lead.parent, Link::NotCarried(_)))
}

fn new_id_for<'a>(
    references: impl Iterator<Item = &'a String>,
    new_id: impl Fn() -> String,
) -> HashMap<String, String> {
    references
        .map(|reference| (reference.clone(), new_id()))
        .collect()
}

#[cfg(test)]
#[path = "office_import_plan.tests.rs"]
mod tests;
