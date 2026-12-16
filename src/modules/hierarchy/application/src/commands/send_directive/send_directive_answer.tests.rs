// SPDX-License-Identifier: AGPL-3.0-or-later

//! The answer entry in the queue (0055/D5): where it sits, what counts it,
//! what stops it, and what the person's withdraw and edit do to it.

use hierarchy_domain::{HoldScope, ReportKind};

use super::hold_guard::guarded;
use super::*;
use crate::common::ports::AnswerOutcomes;

const ANSWER_TEXT: &str = "use option B";

/// Keeps every outcome of an answer, in call order.
#[derive(Default)]
pub(super) struct RecordingAnswers {
    withdrawn: Mutex<Vec<(WaitingDirective, String)>>,
}

impl RecordingAnswers {
    pub(super) fn withdrawn(&self) -> Vec<(WaitingDirective, String)> {
        locked(&self.withdrawn).clone()
    }
}

impl AnswerOutcomes for RecordingAnswers {
    fn submitted(&self, _entry: &WaitingDirective) {}

    fn unsubmitted(&self, _entry: &WaitingDirective, _reason: &str) {}

    fn withdrawn(&self, entry: &WaitingDirective, reason: &str) {
        locked(&self.withdrawn).push((entry.clone(), reason.to_owned()));
    }

    fn cut_off(&self, _entry: &WaitingDirective) {}
}

pub(super) fn with_answers(mut harness: Harness) -> (Harness, Arc<RecordingAnswers>) {
    let answers = Arc::new(RecordingAnswers::default());
    harness.handler = harness.handler.with_answer_outcomes(answers.clone());
    (harness, answers)
}

fn answer_to(harness: &Harness, target: AgentId, text: &str) -> QueuedAnswer {
    harness
        .handler
        .queue_answer(target, text, AnswerEntry::for_test())
        .expect("accepted")
}

#[test]
fn an_answer_is_accepted_at_place_21_behind_a_full_queue_and_a_directive_is_refused() {
    let family = family();
    let harness = ready_harness(&family);
    harness.set_readiness(Readiness::Busy);
    for number in 0..QUEUE_LIMIT {
        send(&harness, &family, &format!("task {number}"));
    }

    let queued = answer_to(&harness, family.member, ANSWER_TEXT);

    assert_eq!(queued.position, QUEUE_LIMIT + 1);
    assert_eq!(
        harness.handler.waiting_count(family.member),
        QUEUE_LIMIT + 1
    );
    let error = harness
        .handler
        .handle(family.lead, family.member, "one more")
        .expect_err("the queue is full");
    let reason = format!("the queue of Member is full: {QUEUE_LIMIT} directives wait");
    assert_eq!(error, HierarchyApplicationError::Refused(reason));
}

#[test]
fn an_answer_in_the_queue_leaves_the_room_of_a_scheduled_directive_alone() {
    let family = family();
    let harness = ready_harness(&family);
    harness.set_readiness(Readiness::Busy);
    for number in 0..QUEUE_LIMIT - 1 {
        send(&harness, &family, &format!("task {number}"));
    }
    answer_to(&harness, family.member, ANSWER_TEXT);

    let scheduled = ScheduledDirective {
        schedule: ScheduleId::from_u128(9),
        schedule_name: "Nightly".to_owned(),
        target: family.member,
        text: "nightly check".to_owned(),
        run_id: 5,
    };

    assert_eq!(
        harness.handler.queue_scheduled(&scheduled, false),
        Ok(ScheduledQueue::Outcome(DirectiveOutcome::Waiting {
            position: QUEUE_LIMIT + 1
        }))
    );
}

#[test]
fn a_second_answer_to_one_target_is_refused_with_the_contract_reason() {
    let family = family();
    let harness = ready_harness(&family);
    harness.set_readiness(Readiness::Busy);
    answer_to(&harness, family.member, ANSWER_TEXT);

    let error = harness
        .handler
        .queue_answer(family.member, "again", AnswerEntry::for_test())
        .expect_err("one answer waits");

    assert_eq!(
        error,
        HierarchyApplicationError::Refused(
            "an answer waits for this agent; edit or withdraw it in the waiting list".to_owned()
        )
    );
}

#[test]
fn a_hold_on_the_office_or_the_agent_refuses_no_answer_and_the_recheck_keeps_it() {
    let family = family();
    let guarded = guarded(&family, ToggledTargets::all_running());
    let harness = &guarded.harness;
    guarded.service.set_hold(HoldScope::Office).expect("hold");
    guarded
        .service
        .set_hold(HoldScope::Agent(family.member))
        .expect("hold");
    harness.set_readiness(Readiness::Busy);

    let queued = answer_to(harness, family.member, ANSWER_TEXT);

    assert!(matches!(
        harness.handler.recheck(&queued.entry),
        Recheck::Allowed
    ));
    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();
    assert_eq!(harness.texts_written(), [ANSWER_TEXT]);
    let left = harness.handler.queue.entries(family.member);
    assert!(left.is_empty(), "{left:?}");
}

#[test]
fn thirty_answers_in_a_minute_to_ten_agents_take_no_rate_slot_and_set_no_hold() {
    let family = family();
    let guarded = guarded(&family, ToggledTargets::all_running());
    let harness = &guarded.harness;
    harness.set_readiness(Readiness::Ready);
    let agents: Vec<AgentId> = (100..110).map(AgentId::from_u128).collect();

    for _ in 0..3 {
        for agent in &agents {
            answer_to(harness, *agent, ANSWER_TEXT);
        }
        harness.deliver_all();
    }

    assert_eq!(harness.texts_written().len(), 30);
    let holds = guarded.service.list();
    assert!(holds.office.is_none(), "{holds:?}");
    assert!(holds.agents.is_empty(), "{holds:?}");
}

#[test]
fn the_waiting_list_shows_the_kind_the_person_the_quoted_report_and_an_editable_entry() {
    let family = family();
    let harness = named_harness(&family);
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "first");
    answer_to(&harness, family.member, ANSWER_TEXT);

    let list = harness.handler.waiting_list(family.member).expect("list");

    let shown = &list.entries[1];
    assert_eq!(shown.kind, EntryKind::Answer);
    assert_eq!(shown.kind.word(), "answer");
    assert_eq!(shown.sender, DisplaySender::Person);
    assert_eq!(shown.report_kind, Some(ReportKind::Question));
    assert_eq!(
        shown.quoted_at,
        Some(Timestamp::from_unix_millis(1_700_000_000_000))
    );
    assert_eq!(shown.text, ANSWER_TEXT);
    assert!(shown.is_editable);
    assert_eq!(list.entries[0].quoted_at, None);
}

#[test]
fn an_edit_keeps_every_answer_attribute_the_accept_time_and_the_place() {
    let family = family();
    let harness = named_harness(&family);
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "first");
    let queued = answer_to(&harness, family.member, ANSWER_TEXT);

    let version = harness
        .handler
        .edit_by_person(family.member, queued.entry.entry_id, 1, "use option C")
        .expect("edited");

    assert_eq!(version, 2);
    let entries = harness.handler.queue.entries(family.member);
    let edited = &entries[1];
    assert_eq!(edited.text, "use option C");
    assert_eq!(edited.origin, queued.entry.origin);
    assert_eq!(edited.accepted_wall, queued.entry.accepted_wall);
    assert_eq!(edited.entry_id, queued.entry.entry_id);
    let changes = harness.journal.by_person();
    assert_eq!(changes.len(), 1);
    assert_eq!(
        changes[0].1,
        PersonChange::Edited {
            old: ANSWER_TEXT.to_owned(),
            new: "use option C".to_owned()
        }
    );
    assert!(changes[0].0.origin.answer().is_some());
}

#[test]
fn an_edit_follows_the_text_rule() {
    let family = family();
    let harness = named_harness(&family);
    harness.set_readiness(Readiness::Busy);
    let queued = answer_to(&harness, family.member, ANSWER_TEXT);

    for text in ["", "a\nb"] {
        let refused = harness
            .handler
            .edit_by_person(family.member, queued.entry.entry_id, 1, text);
        assert!(
            matches!(refused, Err(EntryRefusal::Invalid { .. })),
            "{text:?}"
        );
    }

    assert_eq!(harness.handler.queue.entries(family.member), [queued.entry]);
    let person_changes = harness.journal.by_person();
    assert!(person_changes.is_empty(), "{person_changes:?}");
}

#[test]
fn an_answer_that_is_being_typed_is_refused_an_edit() {
    let family = family();
    let harness = named_harness(&family);
    harness.set_readiness(Readiness::Ready);
    let queued = answer_to(&harness, family.member, ANSWER_TEXT);
    harness.clock.advance(SETTLE_AFTER_TYPING);
    let claimed = claimed_head(&harness, family.member);
    assert!(harness.handler.queue.take_head(&claimed));

    let refused =
        harness
            .handler
            .edit_by_person(family.member, queued.entry.entry_id, 1, "use option C");

    assert_eq!(refused, Err(EntryRefusal::TypingBegun));
    let person_changes = harness.journal.by_person();
    assert!(person_changes.is_empty(), "{person_changes:?}");
}

#[test]
fn a_withdrawal_reports_the_answer_once_and_writes_no_entry_record() {
    let family = family();
    let (harness, answers) = with_answers(named_harness(&family));
    harness.set_readiness(Readiness::Busy);
    let queued = answer_to(&harness, family.member, ANSWER_TEXT);

    harness
        .handler
        .withdraw_by_person(family.member, queued.entry.entry_id, 1)
        .expect("withdrawn");

    assert_eq!(
        answers.withdrawn(),
        [(queued.entry, "withdrawn by the person".to_owned())]
    );
    let person_changes = harness.journal.by_person();
    assert!(person_changes.is_empty(), "{person_changes:?}");
    let left = harness.handler.queue.entries(family.member);
    assert!(left.is_empty(), "{left:?}");
}

#[test]
fn taking_back_a_waiting_answer_deletes_its_row_first_and_removes_it() {
    let family = family();
    let harness = named_harness(&family);
    harness.set_readiness(Readiness::Busy);
    let queued = answer_to(&harness, family.member, ANSWER_TEXT);

    let taken_back = harness
        .handler
        .take_back_answer(family.member, queued.entry.entry_id);

    assert_eq!(taken_back, Ok(()));
    assert_eq!(harness.handler.queue.entries(family.member).len(), 0);
    let calls = harness.kept_store.calls();
    assert_eq!(
        calls.last(),
        Some(&KeptCall::Remove(queued.entry.entry_id)),
        "{calls:?}"
    );
}

#[test]
fn taking_back_an_answer_that_is_being_typed_finds_nothing_and_leaves_it_to_typing() {
    let family = family();
    let harness = named_harness(&family);
    harness.set_readiness(Readiness::Ready);
    let queued = answer_to(&harness, family.member, ANSWER_TEXT);
    harness.clock.advance(SETTLE_AFTER_TYPING);
    let claimed = claimed_head(&harness, family.member);
    assert!(harness.handler.queue.take_head(&claimed));

    let taken_back = harness
        .handler
        .take_back_answer(family.member, queued.entry.entry_id);

    assert_eq!(taken_back, Err(TakeBackMiss::NotWaiting));
    assert_eq!(harness.handler.queue.entries(family.member).len(), 1);
}

#[test]
fn taking_back_an_answer_whose_row_will_not_go_keeps_it_waiting() {
    let family = family();
    let harness = named_harness(&family);
    harness.set_readiness(Readiness::Busy);
    let queued = answer_to(&harness, family.member, ANSWER_TEXT);
    harness.kept_store.fail_on("remove");

    let taken_back = harness
        .handler
        .take_back_answer(family.member, queued.entry.entry_id);

    assert_eq!(taken_back, Err(TakeBackMiss::RowKept));
    assert_eq!(harness.handler.waiting_count(family.member), 1);
}
