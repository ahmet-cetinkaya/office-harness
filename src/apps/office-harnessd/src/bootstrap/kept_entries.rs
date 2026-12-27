// SPDX-License-Identifier: AGPL-3.0-or-later

//! The start step of the kept waiting entries (0063/D9). It runs after the
//! schedule bridge is connected and before the schedule runner or any
//! delivery starts: it settles the entries that were cut off, lost, or
//! refused, keeps the runs of the others `waiting`, writes the records of the
//! restart, and puts the kept entries back into their queues last.

use std::collections::{HashMap, HashSet};

use agent_application::common::action_journal::ActionJournal;
use agent_application::common::actor_scope::ActorScope;
use agent_application::common::interfaces::{Clock, TaskStore};
use agent_application::common::models::AgentAction;
use agent_domain::entities::{DeliveryEnd, TaskDelivery};
use hierarchy_application::commands::send_directive::{Origin, QUEUE_LIMIT, WaitingDirective};
use hierarchy_application::common::ports::{KeptRow, KeptRowKey, LostRow};
use hierarchy_domain::EntryId;
use kernel::{Actor, AgentId, Timestamp};
use schedule_application::common::models::RunId;
use schedule_application::services::RunBook;

use super::kept_answers::{ASLEEP_AT_START_REASON, KeptAnswers, SettledAnswers};
use super::{ServerLog, Services};
use crate::bridges::{KeptEntryJournal, RunAdoption, ScheduleBridge, SystemClock};
use crate::server::EventHub;

const REVIEW_ENDED: &str = "the server stopped, which ended the review";

/// Reads the kept entries and settles the restart for them (0063/D9, steps
/// 1 to 10). A step that fails is logged and reported; the start goes on,
/// because the server has to come up whatever the table holds.
pub fn restore_kept_entries(
    services: &Services,
    bridge: &ScheduleBridge,
    events: &EventHub,
    log: &ServerLog,
) {
    let _actor = ActorScope::enter(Actor::Office);
    let restore = Restore {
        services,
        bridge,
        log,
        book: RunBook::new(services.schedule.store.clone()),
        answers: KeptAnswers::new(services),
        office_journal: KeptEntryJournal::new(
            services.agent.record_action.clone(),
            events.clone(),
            services.storage_alerts.clone(),
        ),
    };
    restore.run();
}

/// What step 1 read: the rows that read, the rows that do not, and whether
/// the table could not be read at all.
struct Table {
    rows: Vec<KeptRow>,
    unreadable: Vec<LostRow>,
    is_unreadable: bool,
}

/// An entry that the start counts as lost, with what settles it.
struct LostEntry {
    /// How the removal names the row.
    key: KeptRowKey,
    target: Option<AgentId>,
    run_id: Option<i64>,
    delivery_id: Option<String>,
}

impl LostEntry {
    fn of_row(row: &KeptRow) -> Self {
        Self {
            key: KeptRowKey::EntryId(row.entry.entry_id.as_uuid_text()),
            target: Some(row.entry.target),
            run_id: run_of(&row.entry),
            delivery_id: delivery_of(&row.entry),
        }
    }

    fn of_unreadable(row: &LostRow) -> Self {
        Self {
            key: KeptRowKey::RowId(row.rowid),
            target: row.target,
            run_id: row.run_id,
            delivery_id: row.delivery_id.clone(),
        }
    }
}

/// What the steps 4 to 7 decided, for the removal of step 7. Nothing in it is
/// written until the removal succeeded (0063/D3): a failed removal leaves the
/// rows for the next start, which then finds each entry once.
#[derive(Default)]
struct Tally {
    /// The rows to remove.
    removals: Vec<KeptRowKey>,
    cut_off: Vec<WaitingDirective>,
    withdrawn: Vec<(WaitingDirective, String)>,
    lost: Vec<LostEntry>,
    /// Filled when the lost entries settle, after the removal.
    lost_by_target: HashMap<Option<AgentId>, usize>,
    lost_schedules: Vec<String>,
    /// The answers that steps 5 to 6a settled (0055/D8).
    answers: SettledAnswers,
}

impl Tally {
    /// Notes each lost entry for the removal of its row and for its
    /// settlement after it.
    fn lose(&mut self, entries: Vec<LostEntry>) {
        for entry in entries {
            self.removals.push(entry.key.clone());
            self.lost.push(entry);
        }
    }

    /// The task deliveries of the entries that wait for a removal.
    fn delivery_ids(&self) -> impl Iterator<Item = String> + '_ {
        let of_cut_off = self.cut_off.iter().filter_map(delivery_of);
        let of_withdrawn = self
            .withdrawn
            .iter()
            .filter_map(|(entry, _)| delivery_of(entry));
        let of_lost = self
            .lost
            .iter()
            .filter_map(|entry| entry.delivery_id.clone());
        of_cut_off.chain(of_withdrawn).chain(of_lost)
    }
}

struct Restore<'a> {
    services: &'a Services,
    bridge: &'a ScheduleBridge,
    log: &'a ServerLog,
    book: RunBook,
    /// Reads the items that witness what became of the answers (0055/D8).
    answers: KeptAnswers<'a>,
    /// Writes the lost entries that no agent's record can hold.
    office_journal: KeptEntryJournal,
}

impl Restore<'_> {
    fn run(&self) {
        let table = self.read_table();
        let adoptions = self.adopt_runs(&table);
        self.fail_runs_without_entry(&adoptions);
        let mut tally = Tally::default();
        let rows = self.lose_unreadable(&table.unreadable, table.rows, &adoptions, &mut tally);
        if table.is_unreadable {
            self.lose_waiting_runs(&adoptions, &mut tally);
        }
        let rows = self.cut_off_typed(rows, &adoptions, &mut tally);
        let rows = self.withdraw_refused(rows, &mut tally);
        let rows = self.withdraw_stale_answers(rows, &mut tally);
        let rows = self.lose_beyond_the_cap(rows, &mut tally);
        let mut kept_delivery_ids: HashSet<String> = rows
            .iter()
            .filter_map(|row| delivery_of(&row.entry))
            .collect();
        if self.remove_rows(&tally) {
            self.settle_removed(&mut tally, &adoptions);
        } else {
            // The next start settles these deliveries with their rows.
            kept_delivery_ids.extend(tally.delivery_ids());
        }
        self.answers.reconcile(&rows, &tally.answers);
        cut_off_open_deliveries(
            &*self.services.agent.tasks,
            &self.services.agent.journal,
            self.log,
            &kept_delivery_ids,
        );
        let now = SystemClock.now();
        self.stamp_kept_since(now);
        self.record_counts(&rows, &tally);
        self.notify_lost(table.is_unreadable, &tally);
        self.put_back(rows, &adoptions, now);
    }

    /// Step 1. A table that cannot be read gives one office record with an
    /// unknown count and is cleared; the one notification follows in step 9,
    /// after the runs settled and gave their names.
    fn read_table(&self) -> Table {
        let store = &self.services.hierarchy.kept_store;
        match store.load() {
            Ok(load) => Table {
                rows: load.readable,
                unreadable: load.unreadable,
                is_unreadable: false,
            },
            Err(message) => {
                self.log.error(&format!(
                    "the kept waiting entries could not be read: {message}"
                ));
                self.office_journal.lost_in_office(None);
                if let Err(message) = self.services.hierarchy.send_directive.clear_kept_rows() {
                    // A later start that can read the table restores the rows
                    // that have no run and no task delivery (0063/OD-14).
                    self.alert(&format!(
                        "the kept waiting entries could not be read or cleared, and a later \
                         start may restore them: {message}"
                    ));
                }
                Table {
                    rows: Vec::new(),
                    unreadable: Vec::new(),
                    is_unreadable: true,
                }
            }
        }
    }

    /// Step 2: every run that a row names is adopted by the schedule bridge,
    /// and after a failed table read every `waiting` run is, with no target.
    fn adopt_runs(&self, table: &Table) -> HashMap<RunId, RunAdoption> {
        let mut named: Vec<(RunId, Option<AgentId>)> = Vec::new();
        for row in &table.rows {
            if let Some(run) = run_of(&row.entry) {
                named.push((RunId(run), Some(row.entry.target)));
            }
        }
        for row in &table.unreadable {
            if let Some(run) = row.run_id {
                named.push((RunId(run), row.target));
            }
        }
        if table.is_unreadable {
            named.extend(self.waiting_runs().into_iter().map(|run| (run, None)));
        }
        let mut adoptions = HashMap::new();
        for (run, target) in named {
            adoptions
                .entry(run)
                .or_insert_with(|| self.bridge.adopt_waiting(run, target));
        }
        adoptions
    }

    /// The runs that wait, for a start whose table could not be read. When
    /// they cannot be listed, none is adopted and step 3 fails them all.
    fn waiting_runs(&self) -> Vec<RunId> {
        self.book.waiting_run_ids().unwrap_or_else(|error| {
            self.alert(&format!(
                "the waiting schedule runs were not listed: {error}"
            ));
            Vec::new()
        })
    }

    /// Step 3: every open run and every `waiting` run that no kept entry
    /// holds fails as at any start, and the adopted runs stay `waiting`.
    fn fail_runs_without_entry(&self, adoptions: &HashMap<RunId, RunAdoption>) {
        let adopted: Vec<RunId> = adoptions
            .iter()
            .filter(|(_, adoption)| **adoption == RunAdoption::Adopted)
            .map(|(run, _)| *run)
            .collect();
        match self.book.fail_open_runs_except(&adopted) {
            Ok(0) => {}
            Ok(failed) => self
                .log
                .info(&format!("schedule runs failed at start: {failed}")),
            Err(error) => self
                .log
                .error(&format!("the open schedule runs were not failed: {error}")),
        }
    }

    /// Step 4: the rows that cannot be read, and the untyped rows whose run
    /// an earlier start ended or whose task delivery is no longer open, are
    /// lost. Gives the rows that stay.
    fn lose_unreadable(
        &self,
        unreadable: &[LostRow],
        rows: Vec<KeptRow>,
        adoptions: &HashMap<RunId, RunAdoption>,
        tally: &mut Tally,
    ) -> Vec<KeptRow> {
        let (lost_rows, kept): (Vec<_>, Vec<_>) = rows
            .into_iter()
            .partition(|row| !row.typing_begun && self.is_settled_elsewhere(&row.entry, adoptions));
        let lost: Vec<LostEntry> = unreadable
            .iter()
            .map(LostEntry::of_unreadable)
            .chain(lost_rows.iter().map(LostEntry::of_row))
            .collect();
        tally.lose(lost);
        kept
    }

    /// After a failed table read each adopted run settles as lost. The office
    /// record of step 1 holds them in its unknown number, so they add to no
    /// count.
    fn lose_waiting_runs(&self, adoptions: &HashMap<RunId, RunAdoption>, tally: &mut Tally) {
        for (run, adoption) in adoptions {
            if *adoption == RunAdoption::Adopted {
                self.settle_lost_run(*run, tally);
            }
        }
    }

    /// Settles the run and the task delivery of each lost entry and counts it.
    fn settle_lost(
        &self,
        entry: &LostEntry,
        adoptions: &HashMap<RunId, RunAdoption>,
        tally: &mut Tally,
    ) {
        let run = entry.run_id.map(RunId);
        if let Some(run) = run.filter(|run| adoptions.get(run) == Some(&RunAdoption::Adopted)) {
            self.settle_lost_run(run, tally);
        }
        if let Some(delivery_id) = &entry.delivery_id {
            self.services.hierarchy.task_registry.withdrawn(delivery_id);
        }
        *tally.lost_by_target.entry(entry.target).or_default() += 1;
    }

    /// Writes what the removed rows leave behind: the cut-off and withdrawal
    /// records, the settled runs and deliveries, and the lost counts.
    fn settle_removed(&self, tally: &mut Tally, adoptions: &HashMap<RunId, RunAdoption>) {
        let handler = &self.services.hierarchy.send_directive;
        for entry in std::mem::take(&mut tally.cut_off) {
            handler.cut_off_at_start(&entry);
        }
        for (entry, reason) in std::mem::take(&mut tally.withdrawn) {
            handler.withdraw_at_start(&entry, &reason);
        }
        for entry in std::mem::take(&mut tally.lost) {
            self.settle_lost(&entry, adoptions, tally);
        }
    }

    fn settle_lost_run(&self, run: RunId, tally: &mut Tally) {
        if let Some(name) = self.bridge.settle_lost_at_start(run) {
            tally.lost_schedules.push(name);
        }
    }

    /// Whether the run of the entry ended before this start, or its task
    /// delivery is no longer open: the entry was handled already, so it is
    /// not typed again.
    fn is_settled_elsewhere(
        &self,
        entry: &WaitingDirective,
        adoptions: &HashMap<RunId, RunAdoption>,
    ) -> bool {
        let run_ended = run_of(entry)
            .is_some_and(|run| adoptions.get(&RunId(run)) == Some(&RunAdoption::Ended));
        let delivery_closed = delivery_of(entry).is_some_and(|delivery_id| {
            self.services.hierarchy.task_registry.is_open(&delivery_id) == Ok(false)
        });
        run_ended || delivery_closed
    }

    /// Whether a references message has an outcome in the record already:
    /// the stop came between that record and the removal of its row (0091/D12).
    fn is_reference_settled(&self, entry: &WaitingDirective) -> bool {
        entry.origin.is_references() && self.services.hierarchy.reference_outcomes.is_settled(entry)
    }

    /// Step 5: a row whose typing had begun was cut off, and is never typed
    /// again. One whose run or delivery ended already was typed and settled
    /// before the stop: its row only goes. Gives the untyped rows.
    fn cut_off_typed(
        &self,
        rows: Vec<KeptRow>,
        adoptions: &HashMap<RunId, RunAdoption>,
        tally: &mut Tally,
    ) -> Vec<KeptRow> {
        let (typed, untyped): (Vec<_>, Vec<_>) = rows.into_iter().partition(|row| row.typing_begun);
        for row in typed {
            tally
                .removals
                .push(KeptRowKey::EntryId(row.entry.entry_id.as_uuid_text()));
            tally.answers.note(&row.entry);
            let is_recorded = self.is_settled_elsewhere(&row.entry, adoptions)
                || self.answers.outcome_recorded(&row.entry)
                || self.is_reference_settled(&row.entry);
            if !is_recorded {
                tally.cut_off.push(row.entry);
            }
        }
        untyped
    }

    /// Step 6: the entries that the tree or a hold no longer allows, and the
    /// requests of reviews, are withdrawn with their reason.
    fn withdraw_refused(&self, rows: Vec<KeptRow>, tally: &mut Tally) -> Vec<KeptRow> {
        let entries: Vec<WaitingDirective> = rows.iter().map(|row| row.entry.clone()).collect();
        let mut refused = self
            .services
            .hierarchy
            .send_directive
            .refused_at_start(&entries);
        refused.retain(|(entry, _)| !self.asks_for_review(entry));
        let of_reviews = entries.iter().filter(|entry| self.asks_for_review(entry));
        refused.extend(of_reviews.map(|entry| (entry.clone(), REVIEW_ENDED.to_owned())));
        let withdrawn: HashSet<EntryId> = refused.iter().map(|(entry, _)| entry.entry_id).collect();
        tally.removals.extend(
            withdrawn
                .iter()
                .map(|entry_id| KeptRowKey::EntryId(entry_id.as_uuid_text())),
        );
        for (entry, _) in &refused {
            tally.answers.note(entry);
        }
        tally.withdrawn.extend(refused);
        rows.into_iter()
            .filter(|row| !withdrawn.contains(&row.entry.entry_id))
            .collect()
    }

    /// A stop of the server ended the review of a weekly run (0101/D8).
    fn asks_for_review(&self, entry: &WaitingDirective) -> bool {
        run_of(entry).is_some_and(|run| self.bridge.is_review_run(RunId(run)))
    }

    /// Step 6a (0055/D8): the answer rows that a stale item or an asleep
    /// agent keeps out of the queue. A stale row goes with no record; the
    /// answer of an asleep agent is withdrawn, so no delivery round drains it
    /// with the asleep reason.
    fn withdraw_stale_answers(&self, rows: Vec<KeptRow>, tally: &mut Tally) -> Vec<KeptRow> {
        let sweep = self.answers.sweep(rows);
        for entry in sweep.stale.iter().chain(&sweep.asleep) {
            tally
                .removals
                .push(KeptRowKey::EntryId(entry.entry_id.as_uuid_text()));
            tally.answers.note(entry);
        }
        tally.withdrawn.extend(
            sweep
                .asleep
                .into_iter()
                .map(|entry| (entry, ASLEEP_AT_START_REASON.to_owned())),
        );
        sweep.kept
    }

    /// Step 7: per target, the rows beyond the first `QUEUE_LIMIT` are lost.
    /// An answer is outside the count, and a second one of a target is lost,
    /// because the queue never holds two (0055/D5). The answer that stays is
    /// the one that the item of the target waits for, else the first loaded.
    fn lose_beyond_the_cap(&self, rows: Vec<KeptRow>, tally: &mut Tally) -> Vec<KeptRow> {
        let answers: Vec<&WaitingDirective> = rows
            .iter()
            .map(|row| &row.entry)
            .filter(|entry| entry.origin.answer().is_some())
            .collect();
        let mut answer_kept: HashMap<AgentId, EntryId> = HashMap::new();
        let awaited = answers
            .iter()
            .filter(|entry| self.answers.is_awaited(entry));
        for entry in awaited.chain(answers.iter()) {
            answer_kept.entry(entry.target).or_insert(entry.entry_id);
        }
        let mut seen: HashMap<AgentId, usize> = HashMap::new();
        let (within, beyond): (Vec<_>, Vec<_>) = rows.into_iter().partition(|row| {
            if row.entry.origin.answer().is_some() {
                return answer_kept.get(&row.entry.target) == Some(&row.entry.entry_id);
            }
            let place = seen.entry(row.entry.target).or_default();
            *place += 1;
            *place <= QUEUE_LIMIT
        });
        let lost: Vec<LostEntry> = beyond.iter().map(LostEntry::of_row).collect();
        tally.lose(lost);
        within
    }

    /// Removes the rows that steps 4 to 7 took out, in one transaction. Says
    /// whether they are gone; when not, an alert is raised and nothing of
    /// them is settled.
    fn remove_rows(&self, tally: &Tally) -> bool {
        if tally.removals.is_empty() {
            return true;
        }
        let removed = self
            .services
            .hierarchy
            .send_directive
            .remove_kept_rows(&tally.removals);
        if let Err(message) = &removed {
            self.alert(&format!(
                "the settled waiting entries were not removed from the table: {message}"
            ));
        }
        removed.is_ok()
    }

    /// Step 9, the first part: the entries that stay get the start time as
    /// their first start since the target ran.
    fn stamp_kept_since(&self, now: Timestamp) {
        if let Err(message) = self.services.hierarchy.kept_store.stamp_kept_since(now) {
            self.alert(&format!(
                "the start of the kept waiting entries was not stamped: {message}"
            ));
        }
    }

    /// Step 9, the second part: one `EntriesKept` per target with entries
    /// left, and one `EntriesLost` per target with lost entries, in the office
    /// record for an unknown target.
    fn record_counts(&self, rows: &[KeptRow], tally: &Tally) {
        let mut kept: HashMap<AgentId, usize> = HashMap::new();
        for row in rows {
            *kept.entry(row.entry.target).or_default() += 1;
        }
        for (target, count) in kept {
            self.record(target, AgentAction::EntriesKept { count });
        }
        for (target, count) in &tally.lost_by_target {
            match target {
                Some(target) => self.record(*target, AgentAction::EntriesLost { count: *count }),
                None => self.office_journal.lost_in_office(Some(*count)),
            }
        }
    }

    fn record(&self, target: AgentId, action: AgentAction) {
        if let Err(error) = self.services.agent.journal.record(target, action, None) {
            self.alert(&format!("the action record failed: {error}"));
        }
    }

    /// Step 9, the last part: at most one notification for the start.
    fn notify_lost(&self, is_table_unreadable: bool, tally: &Tally) {
        let lost_total: usize = tally.lost_by_target.values().sum();
        if !is_table_unreadable && lost_total == 0 {
            return;
        }
        let count = (!is_table_unreadable).then_some(lost_total);
        self.services
            .notification_bridge
            .entries_lost(count, &tally.lost_schedules);
    }

    /// Step 10: the entries that stay go back into their queues, last, so no
    /// delivery sees one before its records are written.
    fn put_back(
        &self,
        rows: Vec<KeptRow>,
        adoptions: &HashMap<RunId, RunAdoption>,
        now: Timestamp,
    ) {
        let orphan_runs: Vec<i64> = rows
            .iter()
            .filter_map(|row| run_of(&row.entry))
            .filter(|run| adoptions.get(&RunId(*run)) == Some(&RunAdoption::Missing))
            .collect();
        self.services
            .hierarchy
            .send_directive
            .restore(rows, now, &orphan_runs);
    }

    fn alert(&self, message: &str) {
        self.services.storage_alerts.report_disk_failure(message);
    }
}

/// The run of the schedule module that a scheduled entry belongs to.
fn run_of(entry: &WaitingDirective) -> Option<i64> {
    match entry.origin {
        Origin::Scheduled { run_id, .. } => Some(run_id),
        _ => None,
    }
}

/// The task delivery that a task directive belongs to.
fn delivery_of(entry: &WaitingDirective) -> Option<String> {
    entry.origin.task().map(|task| task.delivery_id.clone())
}

/// Ends the task deliveries that a crash left open, except those of the
/// kept task directives, and records the cut-off in the sender's and the
/// target's action records (0052 D13, FR-010). A failure goes to the log and
/// the server starts anyway.
fn cut_off_open_deliveries(
    tasks: &dyn TaskStore,
    journal: &ActionJournal,
    log: &ServerLog,
    kept_delivery_ids: &HashSet<String>,
) {
    let open = match tasks.open_deliveries() {
        Ok(open) => open,
        Err(error) => {
            log.error(&format!("could not read the open task deliveries: {error}"));
            return;
        }
    };
    let cut_off = open
        .iter()
        .filter(|delivery| !kept_delivery_ids.contains(&delivery.id.to_string()))
        .filter(|delivery| cut_off_delivery(tasks, journal, delivery, log))
        .count();
    log.info(&format!("task deliveries cut off at start: {cut_off}"));
}

/// True when the row ended with `cut_off` and both records say so.
fn cut_off_delivery(
    tasks: &dyn TaskStore,
    journal: &ActionJournal,
    delivery: &TaskDelivery,
    log: &ServerLog,
) -> bool {
    match tasks.end_delivery(delivery.id, DeliveryEnd::CutOff, SystemClock.now()) {
        Ok(true) => {}
        Ok(false) => return false,
        Err(error) => {
            log.error(&format!(
                "could not end the task delivery of {}: {error}",
                delivery.task_id
            ));
            return false;
        }
    }
    let _actor = ActorScope::enter(Actor::Agent(delivery.sender_id));
    let detail = format!("task {}", delivery.task_id);
    for agent_id in [delivery.sender_id, delivery.target_id] {
        if let Err(error) =
            journal.record_detailed(agent_id, AgentAction::TaskCutOff, None, Some(&detail))
        {
            log.error(&format!(
                "could not record the cut-off of task {}: {error}",
                delivery.task_id
            ));
        }
    }
    true
}
