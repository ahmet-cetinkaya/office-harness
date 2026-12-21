// SPDX-License-Identifier: AGPL-3.0-or-later

//! The store-first write rule of 0063/D3 seen from the handler: a refused
//! push, a take that cannot be kept, an office removal that fails, and a
//! person's action that cannot be saved.

use super::withdraw_by_person::queued;
use super::*;
use crate::common::ports::kept_entry_fake::{FAKE_STORE_FAILURE, FakeKeptStore, KeptCall};
use crate::common::ports::{KeptEntryStore, KeptLoad, KeptRowKey};

const NOT_KEPT_WORDS: &str = "storage failed: the office could not keep the entry";

fn removed_ids(harness: &Harness) -> Vec<EntryId> {
    harness
        .kept_store
        .calls()
        .into_iter()
        .filter_map(|call| match call {
            KeptCall::Remove(entry_id) => Some(entry_id),
            KeptCall::RemoveAll(entry_ids) => entry_ids.first().copied(),
            _ => None,
        })
        .collect()
}

#[test]
fn a_failed_insert_refuses_the_push_with_fixed_words_and_nothing_waits() {
    let family = family();
    let harness = named_harness(&family);
    harness.set_readiness(Readiness::Busy);
    harness.kept_store.fail_on("insert");

    let error = harness
        .handler
        .handle(family.lead, family.member, "please deploy")
        .expect_err("the store cannot keep it");

    assert_eq!(
        error,
        HierarchyApplicationError::Storage("the office could not keep the entry".to_owned())
    );
    assert!(!error.to_string().contains(FAKE_STORE_FAILURE));
    assert_eq!(harness.handler.waiting_count(family.member), 0);
    assert_eq!(harness.failures(), [NOT_KEPT_WORDS]);
    let messages = harness.kept_alerts.messages();
    assert_eq!(messages.len(), 1);
    assert!(messages[0].contains(FAKE_STORE_FAILURE), "{messages:?}");
}

#[test]
fn a_failed_insert_refuses_a_report_an_objective_and_an_end_notice() {
    let family = family();
    let harness = temp_harness(&family, true);
    harness.kept_store.fail_on("insert");

    let report = harness
        .handler
        .send_report(&parent_report(&family), &[])
        .expect_err("not kept");
    let objective = harness
        .handler
        .queue_objective(family.member, "build it", Actor::User)
        .expect_err("not kept");
    let notice_queued = harness
        .handler
        .push_end_notice(family.member, family.lead, "[temp ended]");

    let words =
        HierarchyApplicationError::Storage("the office could not keep the entry".to_owned());
    assert_eq!(report, words);
    assert_eq!(objective, words);
    assert!(!notice_queued);
    let emptied = harness.handler.waiting_targets();
    assert!(emptied.is_empty(), "{emptied:?}");
}

#[test]
fn a_failed_take_types_nothing_and_a_later_round_types_it_once() {
    let family = family();
    let harness = named_harness(&family);
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "please deploy");
    harness.set_readiness(Readiness::Ready);
    harness.kept_store.fail_on("mark_typing");

    harness.deliver_all();

    assert_eq!(harness.texts_written(), Vec::<String>::new());
    let entries = harness.handler.queue.entries(family.member);
    assert_eq!(entries.len(), 1);
    assert!(!entries[0].typing_begun);
    assert_eq!(harness.kept_alerts.messages().len(), 1);

    harness.kept_store.stop_failing("mark_typing");
    harness.deliver_all();
    assert_eq!(harness.texts_written(), ["please deploy"]);
    let emptied = harness.handler.queue.entries(family.member);
    assert!(emptied.is_empty(), "{emptied:?}");
}

/// 0074 D4: the outcome line of a confirmation request waits in the asker's
/// queue and is typed like a directive, with no sender rule.
#[test]
fn an_office_notice_is_queued_for_the_asker_and_typed_once() {
    let family = family();
    let harness = named_harness(&family);
    harness.set_readiness(Readiness::Ready);
    let line = "[office] request 7 archive_agent: accepted";

    let queued = harness.handler.push_office_notice(family.member, line);
    harness.deliver_all();

    assert!(queued);
    assert_eq!(harness.texts_written(), [line]);
    let emptied = harness.handler.queue.entries(family.member);
    assert!(emptied.is_empty(), "{emptied:?}");
}

/// 0088 D7: the startup report is typed like a directive, and wakes nobody.
#[test]
fn a_startup_report_is_queued_without_a_wake_and_typed_once() {
    let family = family();
    let harness = named_harness(&family);
    harness.set_readiness(Readiness::Ready);
    let line = "[office] startup report: the server started";

    let queued = harness.handler.push_startup_report(family.member, line);

    assert!(queued);
    let entries = harness.handler.queue.entries(family.member);
    assert_eq!(entries.len(), 1);
    assert!(!entries[0].wants_wake());
    harness.deliver_all();
    assert_eq!(harness.texts_written(), [line]);
}

/// Counts the journal at each `remove`, to show the row stays until the
/// outcome of the typing is recorded.
struct JournalWatchingStore {
    inner: Arc<FakeKeptStore>,
    journal: Arc<RecordingJournal>,
    attempts_at_remove: Mutex<Vec<usize>>,
}

impl KeptEntryStore for JournalWatchingStore {
    fn insert(&self, entry: &WaitingDirective) -> Result<(), String> {
        self.inner.insert(entry)
    }

    fn insert_at_head(&self, entry: &WaitingDirective) -> Result<(), String> {
        self.inner.insert_at_head(entry)
    }

    fn replace(&self, old: EntryId, new: &WaitingDirective) -> Result<(), String> {
        self.inner.replace(old, new)
    }

    fn mark_typing(&self, entry_id: EntryId, begun: bool) -> Result<(), String> {
        self.inner.mark_typing(entry_id, begun)
    }

    fn update_body(&self, entry: &WaitingDirective) -> Result<(), String> {
        self.inner.update_body(entry)
    }

    fn remove(&self, entry_id: EntryId) -> Result<(), String> {
        locked(&self.attempts_at_remove).push(self.journal.attempts().len());
        self.inner.remove(entry_id)
    }

    fn remove_all(&self, entry_ids: &[EntryId]) -> Result<(), String> {
        self.inner.remove_all(entry_ids)
    }

    fn remove_raw(&self, keys: &[KeptRowKey]) -> Result<(), String> {
        self.inner.remove_raw(keys)
    }

    fn save_counts(&self, counts: &[(EntryId, Duration)]) -> Result<(), String> {
        self.inner.save_counts(counts)
    }

    fn runs_again(&self, target: AgentId) -> Result<(), String> {
        self.inner.runs_again(target)
    }

    fn load(&self) -> Result<KeptLoad, String> {
        self.inner.load()
    }

    fn stamp_kept_since(&self, now: Timestamp) -> Result<(), String> {
        self.inner.stamp_kept_since(now)
    }

    fn clear(&self) -> Result<(), String> {
        self.inner.clear()
    }

    fn checkpoint_log(&self) -> Result<(), String> {
        self.inner.checkpoint_log()
    }
}

#[test]
fn the_row_of_a_typed_entry_goes_only_after_its_outcome_is_recorded() {
    let family = family();
    let mut harness = named_harness(&family);
    let watching = Arc::new(JournalWatchingStore {
        inner: harness.kept_store.clone(),
        journal: harness.journal.clone(),
        attempts_at_remove: Mutex::new(Vec::new()),
    });
    harness.handler = SendDirectiveHandler::new(DirectivePorts {
        store: harness.store.clone(),
        targets: harness.targets.clone(),
        writer: harness.writer.clone(),
        journal: harness.journal.clone(),
        receipt: harness.receipt.clone(),
        clock: harness.clock.clone(),
        kept_store: watching.clone(),
        kept_alerts: harness.kept_alerts.clone(),
        briefing_texts: None,
    });
    *locked(&harness.writer.delivery) = Delivery::Unsubmitted;
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "please deploy");
    harness.set_readiness(Readiness::Ready);

    harness.deliver_all();

    // The accept, then the unsubmitted failure, both before the removal.
    assert_eq!(*locked(&watching.attempts_at_remove), [2]);
    assert_eq!(harness.failures(), [UNSUBMITTED]);
}

#[test]
fn a_failed_remove_of_a_typed_entry_alerts_once_and_the_next_round_removes_it() {
    let family = family();
    let harness = named_harness(&family);
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "please deploy");
    harness.set_readiness(Readiness::Ready);
    harness.kept_store.fail_on("remove");

    harness.deliver_all();

    assert_eq!(harness.texts_written(), ["please deploy"]);
    let emptied = harness.handler.queue.entries(family.member);
    assert!(emptied.is_empty(), "{emptied:?}");
    assert_eq!(harness.kept_alerts.messages().len(), 1);

    harness.kept_store.stop_failing("remove");
    harness.handler.deliver_waiting();
    let calls = harness.kept_store.calls();
    assert!(
        matches!(calls.last(), Some(KeptCall::Remove(_))),
        "{calls:?}"
    );
    assert_eq!(harness.kept_alerts.messages().len(), 1);
}

#[test]
fn a_failed_remove_of_an_expired_entry_records_nothing_and_the_next_round_records_it_once() {
    let family = family();
    let mut harness = named_harness(&family);
    let outcomes = Arc::new(RecordingOutcomes::default());
    harness.handler = harness.handler.with_scheduled_outcomes(outcomes.clone());
    harness.set_readiness(Readiness::Busy);
    harness
        .handler
        .queue_scheduled(
            &ScheduledDirective {
                schedule: ScheduleId::from_u128(9),
                schedule_name: "Nightly".to_owned(),
                target: family.member,
                text: "slow".to_owned(),
                run_id: 5,
            },
            false,
        )
        .expect("accepted");
    harness.clock.advance(WAIT_LIMIT);
    harness.kept_store.fail_on("remove_all");

    for _ in 0..3 {
        harness.handler.deliver_waiting();
    }

    assert_eq!(harness.handler.waiting_count(family.member), 1);
    let emptied = harness.journal.scheduled();
    assert!(emptied.is_empty(), "{emptied:?}");
    let emptied = outcomes_of(&outcomes);
    assert!(emptied.is_empty(), "{emptied:?}");
    assert_eq!(harness.kept_alerts.messages().len(), 1);

    harness.kept_store.stop_failing("remove_all");
    harness.handler.deliver_waiting();
    harness.handler.deliver_waiting();

    assert_eq!(harness.handler.waiting_count(family.member), 0);
    assert_eq!(harness.journal.scheduled().len(), 1);
    assert_eq!(outcomes_of(&outcomes).len(), 1);
}

#[test]
fn a_failed_remove_on_a_gone_target_keeps_every_entry_until_the_next_round() {
    let family = family();
    let harness = named_harness(&family);
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "first");
    send(&harness, &family, "second");
    harness.set_readiness(Readiness::Gone);
    harness.kept_store.fail_on("remove_all");

    harness.handler.deliver_waiting();
    harness.handler.deliver_waiting();

    assert_eq!(harness.handler.waiting_count(family.member), 2);
    assert_eq!(harness.failures(), Vec::<String>::new());
    assert_eq!(harness.kept_alerts.messages().len(), 1);

    harness.kept_store.stop_failing("remove_all");
    harness.handler.deliver_waiting();
    assert_eq!(harness.handler.waiting_count(family.member), 0);
    assert_eq!(harness.failures().len(), 2);
}

#[test]
fn a_failed_remove_of_a_refused_head_keeps_it_and_the_next_round_records_it_once() {
    let family = family();
    let harness = named_harness(&family);
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "please deploy");
    for row in locked(&harness.store.rows).iter_mut() {
        if row.agent_id == family.member {
            row.parent_agent_id = Some(family.other_lead);
        }
    }
    harness.set_readiness(Readiness::Ready);
    harness.kept_store.fail_on("remove");

    harness.deliver_all();

    assert_eq!(harness.handler.waiting_count(family.member), 1);
    assert_eq!(harness.failures(), Vec::<String>::new());
    assert_eq!(harness.kept_alerts.messages().len(), 1);

    harness.kept_store.stop_failing("remove");
    harness.deliver_all();
    assert_eq!(harness.handler.waiting_count(family.member), 0);
    assert_eq!(harness.failures().len(), 1);
    assert_eq!(harness.texts_written(), Vec::<String>::new());
    assert!(removed_ids(&harness).len() >= 2);
}

#[test]
fn a_person_withdraw_that_cannot_be_saved_is_refused_not_kept_and_changes_nothing() {
    let family = family();
    let harness = named_harness(&family);
    let entries = queued(&harness, &family, &["one"]);
    harness.kept_store.fail_on("remove");

    let refused =
        harness
            .handler
            .withdraw_by_person(family.member, entries[0].entry_id, entries[0].version);

    assert_eq!(refused, Err(EntryRefusal::NotKept));
    assert_eq!(refused.expect_err("refused").code(), "not_kept");
    assert_eq!(harness.handler.queue.entries(family.member), entries);
    let emptied = harness.journal.by_person();
    assert!(emptied.is_empty(), "{emptied:?}");
}

#[test]
fn a_person_edit_that_cannot_be_saved_is_refused_not_kept_and_changes_nothing() {
    let family = family();
    let harness = named_harness(&family);
    let entries = queued(&harness, &family, &["one"]);
    harness.kept_store.fail_on("update_body");

    let refused = harness.handler.edit_by_person(
        family.member,
        entries[0].entry_id,
        entries[0].version,
        "new words",
    );

    assert_eq!(refused, Err(EntryRefusal::NotKept));
    assert_eq!(harness.handler.queue.entries(family.member), entries);
    let emptied = harness.journal.by_person();
    assert!(emptied.is_empty(), "{emptied:?}");
}

#[test]
fn a_server_stop_keeps_every_waiting_entry_and_its_row_and_refuses_later_pushes() {
    let family = family();
    let harness = named_harness(&family);
    let entries = queued(&harness, &family, &["one", "two"]);

    harness.handler.stop_for_server_end(Duration::ZERO);

    assert_eq!(harness.handler.queue.entries(family.member), entries);
    let emptied = harness.failures();
    assert!(emptied.is_empty(), "{emptied:?}");
    let emptied = removed_ids(&harness);
    assert!(emptied.is_empty(), "{emptied:?}");
    assert_eq!(
        harness.handler.send_report(&parent_report(&family), &[]),
        Err(HierarchyApplicationError::Refused(
            "the office server is stopping".to_owned()
        ))
    );
}
