// SPDX-License-Identifier: AGPL-3.0-or-later

//! Reads the whole office for an export and writes a checked file into an
//! empty office, each under one hold of the connection lock (ADR 0001). The
//! import is one transaction: the second check that the office is empty, the
//! stores in the order of the data model, and the action record entries all
//! commit together or not at all (FR-006, plan D8, D12).

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use agent_application::common::briefing_text_gate::BriefingTextGate;
use agent_infrastructure::persistence::backup_store as agent_store;
use audit_domain::{ActionEntry, ActionKind, ActionRecord, ActionResult};
use audit_infrastructure::persistence::ActionRepository;
use backup_application::{
    BackupError, MemorySummary, OfficeRead, OfficeSnapshot, OfficeWriter, WriteOutcome,
};
use backup_domain::{Counts, OfficeDocument};
use board_infrastructure::persistence::backup_store as board_store;
use hierarchy_application::HoldService;
use hierarchy_infrastructure::persistence::backup_store as hierarchy_store;
use kernel::{Actor, AgentId, Timestamp};
use memory_infrastructure::persistence::backup_store as memory_store;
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
use super::backup_mapping::memory::export_memory;
use super::backup_mapping::schedules::export_schedules;
use super::backup_mapping::templates::export_templates;
use super::office_backup_rules_bridge::{present_kinds, storage_error};
use super::office_import_plan::ImportPlan;

/// The result text of a refused import; it holds no value of the file
/// (FR-008).
pub(super) const REFUSED_RESULT: &str = "refused";
/// The most pinned titles that one entry of the action record names.
const MAX_RECORDED_TITLES: usize = 20;

/// What an import changed, for the clients that show it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OfficeChange {
    Hierarchy,
    Holds,
    Schedules,
    Cards,
    Templates,
    /// The `import` entry that the import wrote to the action record.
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
    /// Held while the memory is read or written, so that no text of it goes
    /// out or comes in with a value that the office keeps secret (0100/D4).
    texts: BriefingTextGate,
    idle_time: Arc<dyn IdleTimeSink>,
    publisher: Arc<dyn OfficeChangePublisher>,
}

/// What a committed import leaves for the step after the commit.
struct Committed {
    import_entry: ActionEntry,
    outcome: WriteOutcome,
}

impl OfficeBackupBridge {
    #[must_use]
    pub fn new(
        connection: Arc<Mutex<Connection>>,
        holds: Arc<HoldService>,
        texts: BriefingTextGate,
        idle_time: Arc<dyn IdleTimeSink>,
        publisher: Arc<dyn OfficeChangePublisher>,
    ) -> Self {
        Self {
            connection,
            holds,
            texts,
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
        self.publish_changes(&committed.import_entry);
        holds_in_force
    }

    /// Only the `import` entry is published: the `create` entries of a large
    /// import would overflow the event backlog of a window, and
    /// `office.replaced` makes every client reload the action list.
    fn publish_changes(&self, import_entry: &ActionEntry) {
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
        self.publisher
            .publish(&OfficeChange::ActionRecorded(import_entry.clone()));
        self.publisher.publish(&OfficeChange::OfficeReplaced);
    }
}

impl OfficeWriter for OfficeBackupBridge {
    fn write(&self, document: &OfficeDocument, now_ms: i64) -> Result<WriteOutcome, BackupError> {
        let committed = {
            let held = self.texts.hold();
            let plan = ImportPlan::of(document, now_ms, held.redactor())?;
            self.commit(&plan, now_ms)?
        };
        let holds_in_force = self.after_commit(document, &committed);
        Ok(WriteOutcome {
            holds_in_force,
            ..committed.outcome
        })
    }
}

impl OfficeSnapshot for OfficeBackupBridge {
    /// Reads every store under one hold of the lock, so the file shows one
    /// moment (plan D4); the lock is released before the records are built.
    fn read(&self) -> Result<OfficeRead, BackupError> {
        let held = self.texts.hold();
        let (agents, hierarchy, templates, schedules, cards, memory) = {
            let connection = self.locked();
            let rows = (
                agent_store::read(&connection).map_err(storage_error)?,
                hierarchy_store::read(&connection).map_err(storage_error)?,
                template_store::read(&connection).map_err(storage_error)?,
                schedule_store::read(&connection).map_err(storage_error)?,
                board_store::read(&connection).map_err(storage_error)?,
                memory_store::read(&connection).map_err(storage_error)?,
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
        document.memory_entries = export_memory(&memory, &refs, held.redactor());
        document.tasks = tasks;
        document.task_sessions = task_sessions;
        document.refresh_counts();
        document.refresh_version();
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
        pinned_titles: plan.pinned_titles(),
        holds_in_force: true,
    };
    let import_entry = record_import(&transaction, plan, &outcome, now_ms)?;
    transaction.commit().map_err(storage_error)?;
    Ok(Committed {
        import_entry,
        outcome,
    })
}

/// The `import` entry and one `create` entry for each created agent, written
/// in the import transaction, so a crash never leaves an office without them
/// (OD-10).
fn record_import(
    transaction: &Transaction,
    plan: &ImportPlan,
    outcome: &WriteOutcome,
    now_ms: i64,
) -> Result<ActionEntry, BackupError> {
    let memory = MemorySummary {
        pinned_titles: outcome.pinned_titles.clone(),
        left_out: None,
    };
    let detail = file_detail(&outcome.counts, &memory);
    let import_entry = append(
        transaction,
        &import_record(ActionResult::Ok, detail, now_ms),
    )?;
    for agent_id in plan.created_agent_ids() {
        append(transaction, &create_record(agent_id, now_ms))?;
    }
    Ok(import_entry)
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

/// The number of records of each kind and the titles of the pinned memory
/// entries, never a command or another value (FR-008, 0100/FR-008).
pub(super) fn file_detail(counts: &Counts, memory: &MemorySummary) -> String {
    let mut detail = counts_detail(counts);
    if memory.left_out.is_some() {
        detail.push_str("; the memory is left out because it is too large");
    }
    if !memory.pinned_titles.is_empty() {
        detail.push_str("; pinned: ");
        detail.push_str(&listed_titles(&memory.pinned_titles));
    }
    detail
}

/// The first titles and how many more there are.
fn listed_titles(titles: &[String]) -> String {
    let listed: Vec<String> = titles
        .iter()
        .take(MAX_RECORDED_TITLES)
        .map(|title| format!("\"{title}\""))
        .collect();
    let listed = listed.join(", ");
    match titles.len().saturating_sub(MAX_RECORDED_TITLES) {
        0 => listed,
        more => format!("{listed}, and {more} more"),
    }
}

fn counts_detail(counts: &Counts) -> String {
    format!(
        "projects {}, agents {}, teams {}, templates {}, schedules {}, cards {}, tasks {}, task sessions {}, memory entries {}",
        counts.projects,
        counts.agents,
        counts.teams,
        counts.templates,
        counts.schedules,
        counts.cards,
        counts.tasks,
        counts.task_sessions,
        counts.memory_entries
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
