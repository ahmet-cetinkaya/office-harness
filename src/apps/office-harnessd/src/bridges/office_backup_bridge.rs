// SPDX-License-Identifier: AGPL-3.0-or-later

//! Reads the whole office for an export and writes a checked file into an
//! empty office, each under one hold of the connection lock (ADR 0001). The
//! import is one transaction: the second check that the office is empty, the
//! stores in the order of the data model, and the action record entries all
//! commit together or not at all (FR-006, plan D8, D12).

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use agent_infrastructure::persistence::backup_store as agent_store;
use audit_domain::{ActionEntry, ActionKind, ActionRecord, ActionResult};
use audit_infrastructure::persistence::ActionRepository;
use backup_application::{BackupError, OfficeRead, OfficeSnapshot, OfficeWriter, WriteOutcome};
use backup_domain::{Counts, OfficeDocument};
use board_infrastructure::persistence::backup_store as board_store;
use hierarchy_application::HoldService;
use hierarchy_infrastructure::persistence::backup_store as hierarchy_store;
use kernel::{Actor, AgentId, Timestamp};
use rusqlite::{Connection, Transaction, TransactionBehavior};
use schedule_infrastructure::persistence::backup_store as schedule_store;
use template_infrastructure::persistence::backup_store as template_store;

use super::backup_failpoints;
use super::backup_mapping::ExportRefs;
use super::backup_mapping::agents::{
    export_agents, export_projects, export_settings, export_tasks,
};
use super::backup_mapping::cards::export_cards;
use super::backup_mapping::hierarchy::export_hierarchy;
use super::backup_mapping::schedules::export_schedules;
use super::backup_mapping::templates::export_templates;
use super::office_backup_rules_bridge::{present_kinds, storage_error};
use super::office_import_plan::ImportPlan;

/// The result text of a refused import and the reason name that goes with
/// it; neither holds a value of the file (FR-008).
pub(super) const REFUSED_RESULT: &str = "refused";
const REASON_OFFICE_NOT_EMPTY: &str = "office_not_empty";

/// What an import changed, for the clients that show it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OfficeChange {
    Hierarchy,
    Holds,
    Schedules,
    Cards,
    Templates,
    /// One for each entry that the import wrote to the action record.
    ActionRecorded(ActionEntry),
    /// The whole office was replaced, so a client reloads every view.
    OfficeReplaced,
}

/// Tells the clients what changed, once the import is committed.
pub trait OfficeChangePublisher: Send + Sync {
    fn publish(&self, change: &OfficeChange);
}

/// Applies the idle time that an import set, as `settings.set` does; the
/// server's `IdleSetting` is one (T10 wires it).
pub trait IdleTimeSink: Send + Sync {
    fn apply(&self, minutes: u32);
}

pub struct OfficeBackupBridge {
    connection: Arc<Mutex<Connection>>,
    holds: Arc<HoldService>,
    idle_time: Arc<dyn IdleTimeSink>,
    publisher: Arc<dyn OfficeChangePublisher>,
}

/// What a committed import leaves for the step after the commit.
struct Committed {
    entries: Vec<ActionEntry>,
    outcome: WriteOutcome,
}

impl OfficeBackupBridge {
    #[must_use]
    pub fn new(
        connection: Arc<Mutex<Connection>>,
        holds: Arc<HoldService>,
        idle_time: Arc<dyn IdleTimeSink>,
        publisher: Arc<dyn OfficeChangePublisher>,
    ) -> Self {
        Self {
            connection,
            holds,
            idle_time,
            publisher,
        }
    }

    fn locked(&self) -> MutexGuard<'_, Connection> {
        // A panic in another call leaves SQLite consistent, so a poisoned
        // lock is safe to reuse.
        self.connection
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// One transaction from the second empty check to the commit. Any early
    /// return drops the transaction, which rolls it back.
    fn commit(&self, plan: &ImportPlan, now_ms: i64) -> Result<Committed, BackupError> {
        let mut connection = self.locked();
        backup_failpoints::arm_import_abort(&mut connection);
        let committed = write_in_transaction(&mut connection, plan, now_ms);
        backup_failpoints::disarm_import_abort(&mut connection);
        if committed.is_ok() {
            backup_failpoints::abort_after_commit();
        }
        committed
    }

    /// A refused import writes one entry on its own: the transaction is gone
    /// and the office is as it was.
    fn record_refusal(&self, now_ms: i64) -> Result<(), BackupError> {
        let entry = {
            let connection = self.locked();
            append(
                &connection,
                &import_record(
                    ActionResult::Failed(REFUSED_RESULT.to_owned()),
                    REASON_OFFICE_NOT_EMPTY.to_owned(),
                    now_ms,
                ),
            )?
        };
        self.publisher.publish(&OfficeChange::ActionRecorded(entry));
        Ok(())
    }

    /// The step after the commit, outside the connection guard: the hold
    /// service reads the holds again (it takes its own lock before the
    /// connection), the idle time of the file is applied, and each change is
    /// published once. It never fails: the import stands, and a hold read
    /// that fails is reported in the result (the holds apply at the next
    /// start).
    fn after_commit(&self, document: &OfficeDocument, committed: &Committed) -> bool {
        let holds_in_force = self.holds.reload().is_ok();
        if let Some(minutes) = idle_minutes(document) {
            self.idle_time.apply(minutes);
        }
        self.publish_changes(&committed.entries);
        holds_in_force
    }

    fn publish_changes(&self, entries: &[ActionEntry]) {
        let changes = [
            OfficeChange::Hierarchy,
            OfficeChange::Holds,
            OfficeChange::Schedules,
            OfficeChange::Cards,
            OfficeChange::Templates,
        ];
        for change in &changes {
            self.publisher.publish(change);
        }
        for entry in entries {
            self.publisher
                .publish(&OfficeChange::ActionRecorded(entry.clone()));
        }
        self.publisher.publish(&OfficeChange::OfficeReplaced);
    }
}

impl OfficeWriter for OfficeBackupBridge {
    fn write(&self, document: &OfficeDocument, now_ms: i64) -> Result<WriteOutcome, BackupError> {
        let plan = ImportPlan::of(document, now_ms)?;
        match self.commit(&plan, now_ms) {
            Ok(committed) => {
                let holds_in_force = self.after_commit(document, &committed);
                Ok(WriteOutcome {
                    holds_in_force,
                    ..committed.outcome
                })
            }
            Err(BackupError::OfficeNotEmpty(kinds)) => {
                self.record_refusal(now_ms)?;
                Err(BackupError::OfficeNotEmpty(kinds))
            }
            Err(other) => Err(other),
        }
    }
}

impl OfficeSnapshot for OfficeBackupBridge {
    /// Reads every store under one hold of the lock, so the file shows one
    /// moment (plan D4); the lock is released before the records are built.
    fn read(&self) -> Result<OfficeRead, BackupError> {
        let (agents, hierarchy, templates, schedules, cards) = {
            let connection = self.locked();
            let rows = (
                agent_store::read(&connection).map_err(storage_error)?,
                hierarchy_store::read(&connection).map_err(storage_error)?,
                template_store::read(&connection).map_err(storage_error)?,
                schedule_store::read(&connection).map_err(storage_error)?,
                board_store::read(&connection).map_err(storage_error)?,
            );
            backup_failpoints::pause_export_read();
            rows
        };
        let mut refs = ExportRefs::default();
        let projects = export_projects(&agents, &mut refs);
        let team_records = export_hierarchy(&hierarchy, &mut refs);
        let (tasks, task_sessions) = export_tasks(&agents, &refs);
        let mut document = OfficeDocument::empty();
        document.settings = export_settings(&agents).map_err(storage_error)?;
        document.projects = projects;
        document.agents = export_agents(&agents, &refs, &team_records.holds_by_agent);
        document.teams = team_records.teams;
        document.templates = export_templates(&templates);
        document.schedules = export_schedules(&schedules, &refs);
        document.cards = export_cards(&cards, &refs);
        document.tasks = tasks;
        document.task_sessions = task_sessions;
        document.refresh_counts();
        Ok(OfficeRead {
            document,
            environment_values_emptied: usize::try_from(
                templates.environment_values_emptied + agents.environment_values_emptied,
            )
            .unwrap_or(usize::MAX),
        })
    }
}

/// The import transaction itself, on a connection that the caller holds.
fn write_in_transaction(
    connection: &mut Connection,
    plan: &ImportPlan,
    now_ms: i64,
) -> Result<Committed, BackupError> {
    let transaction = connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(storage_error)?;
    let kinds = present_kinds(&transaction)?;
    if !kinds.is_empty() {
        return Err(BackupError::OfficeNotEmpty(kinds));
    }
    plan.write_into(&transaction)?;
    let outcome = WriteOutcome {
        counts: plan.counts(),
        schedule_off_reasons: plan.schedule_off_reasons(),
        archive_dropped_agents: plan.archive_dropped_agents().to_vec(),
        holds_in_force: true,
    };
    let entries = record_import(&transaction, plan, &outcome.counts, now_ms)?;
    transaction.commit().map_err(storage_error)?;
    Ok(Committed { entries, outcome })
}

/// The `import` entry and one `create` entry for each created agent, written
/// in the import transaction, so a crash never leaves an office without them
/// (OD-10).
fn record_import(
    transaction: &Transaction,
    plan: &ImportPlan,
    counts: &Counts,
    now_ms: i64,
) -> Result<Vec<ActionEntry>, BackupError> {
    let mut entries = vec![append(
        transaction,
        &import_record(ActionResult::Ok, counts_detail(counts), now_ms),
    )?];
    for agent_id in plan.created_agent_ids() {
        entries.push(append(transaction, &create_record(agent_id, now_ms))?);
    }
    Ok(entries)
}

pub(super) fn import_record(result: ActionResult, detail: String, now_ms: i64) -> ActionRecord {
    ActionRecord {
        actor: Actor::User,
        target_agent_id: None,
        action: ActionKind::Import,
        result,
        detail: Some(detail),
        actor_label: None,
        at: Timestamp::from_unix_millis(now_ms),
    }
}

fn create_record(agent_id: AgentId, now_ms: i64) -> ActionRecord {
    ActionRecord {
        actor: Actor::User,
        target_agent_id: Some(agent_id),
        action: ActionKind::Create,
        result: ActionResult::Ok,
        detail: None,
        actor_label: None,
        at: Timestamp::from_unix_millis(now_ms),
    }
}

fn append(connection: &Connection, record: &ActionRecord) -> Result<ActionEntry, BackupError> {
    ActionRepository::append_in(connection, record).map_err(storage_error)
}

/// The number of records of each kind, never a command or a value (FR-008).
pub(super) fn counts_detail(counts: &Counts) -> String {
    format!(
        "projects {}, agents {}, teams {}, templates {}, schedules {}, cards {}, tasks {}, task sessions {}",
        counts.projects,
        counts.agents,
        counts.teams,
        counts.templates,
        counts.schedules,
        counts.cards,
        counts.tasks,
        counts.task_sessions
    )
}

fn idle_minutes(document: &OfficeDocument) -> Option<u32> {
    document
        .settings
        .idle_sleep_minutes
        .as_deref()?
        .parse()
        .ok()
}

#[cfg(test)]
#[path = "office_backup_bridge.tests.rs"]
mod tests;
