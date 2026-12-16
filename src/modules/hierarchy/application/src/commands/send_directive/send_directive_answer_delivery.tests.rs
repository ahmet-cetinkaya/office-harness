// SPDX-License-Identifier: AGPL-3.0-or-later

//! The delivery of an answer (0055/D6): the session guard, the wake guard,
//! and the one outcome of every way an answer ends.

use super::hold_guard::guarded;
use super::task_directives::{RecordingRegistry, named, opened_session};
use hierarchy_domain::HoldScope;

use super::*;
use crate::common::ports::kept_entry_fake::KeptCall;
use crate::common::ports::{
    AnswerOutcomes, AnswerSessions, OpenRequest, OpenedTaskSession, Opening, TaskSessionOpener,
};

const ANSWER_TEXT: &str = "use option B";
const CURRENT_KEY: &str = "session-1";
const OTHER_KEY: &str = "session-2";
const NOT_SHOWN: &str = "the text did not show at the input line";
const NEW_SESSION: &str = "the agent started a new session";
const KEPT_TOO_LONG: &str = "the target did not run again within 24 hours";
const HOURS_24: Duration = Duration::from_hours(24);

#[derive(Debug, Clone, PartialEq, Eq)]
enum Outcome {
    Submitted,
    Unsubmitted(String),
    Withdrawn(String),
    CutOff,
}

/// Keeps every outcome of an answer in call order, and whether the kept row
/// was still there at each one.
struct AnswerLog {
    outcomes: Mutex<Vec<Outcome>>,
    kept_store: Arc<FakeKeptStore>,
    removals_at_outcome: Mutex<Vec<usize>>,
}

impl AnswerLog {
    fn outcomes(&self) -> Vec<Outcome> {
        locked(&self.outcomes).clone()
    }

    fn note(&self, outcome: Outcome) {
        let removals = self
            .kept_store
            .calls()
            .iter()
            .filter(|call| matches!(call, KeptCall::Remove(_) | KeptCall::RemoveAll(_)))
            .count();
        locked(&self.removals_at_outcome).push(removals);
        locked(&self.outcomes).push(outcome);
    }
}

impl AnswerOutcomes for AnswerLog {
    fn submitted(&self, _entry: &WaitingDirective) {
        self.note(Outcome::Submitted);
    }

    fn unsubmitted(&self, _entry: &WaitingDirective, reason: &str) {
        self.note(Outcome::Unsubmitted(reason.to_owned()));
    }

    fn withdrawn(&self, _entry: &WaitingDirective, reason: &str) {
        self.note(Outcome::Withdrawn(reason.to_owned()));
    }

    fn cut_off(&self, _entry: &WaitingDirective) {
        self.note(Outcome::CutOff);
    }
}

/// The key of every agent, which a test changes by hand.
struct FixedKey(Mutex<Option<String>>);

impl AnswerSessions for FixedKey {
    fn current_key(&self, _agent_id: AgentId) -> Option<String> {
        locked(&self.0).clone()
    }
}

struct Fixture {
    harness: Harness,
    family: Family,
    log: Arc<AnswerLog>,
    key: Arc<FixedKey>,
}

impl Fixture {
    fn new() -> Self {
        let family = family();
        let harness = named_harness(&family);
        Self::around(family, harness)
    }

    fn around(family: Family, mut harness: Harness) -> Self {
        let log = Arc::new(AnswerLog {
            outcomes: Mutex::default(),
            kept_store: harness.kept_store.clone(),
            removals_at_outcome: Mutex::default(),
        });
        let key = Arc::new(FixedKey(Mutex::new(Some(CURRENT_KEY.to_owned()))));
        harness.handler = harness
            .handler
            .with_answer_outcomes(log.clone())
            .with_answer_sessions(key.clone());
        Self {
            harness,
            family,
            log,
            key,
        }
    }

    fn answer(&self) -> WaitingDirective {
        self.queue_answer(AnswerEntry::for_test())
    }

    fn queue_answer(&self, entry: AnswerEntry) -> WaitingDirective {
        self.harness
            .handler
            .queue_answer(self.family.member, ANSWER_TEXT, entry)
            .expect("accepted")
            .entry
    }

    fn answer_awaiting_wake(&self) -> WaitingDirective {
        self.queue_answer(AnswerEntry {
            awaiting_wake: true,
            ..AnswerEntry::for_test()
        })
    }

    fn deliver(&self) {
        self.harness.clock.advance(SETTLE_AFTER_TYPING);
        self.harness.handler.deliver_waiting();
    }

    fn set_key(&self, key: Option<&str>) {
        *locked(&self.key.0) = key.map(str::to_owned);
    }

    fn waiting(&self) -> usize {
        self.harness.handler.waiting_count(self.family.member)
    }

    fn assert_no_outcome(&self) {
        let outcomes = self.log.outcomes();
        assert!(outcomes.is_empty(), "{outcomes:?}");
    }

    fn assert_no_directive_record(&self) {
        let attempts = self.harness.journal.attempts();
        assert!(attempts.is_empty(), "{:?}", attempts.len());
        let kept = self.harness.journal.kept();
        assert!(kept.is_empty(), "{kept:?}");
        let received = self.harness.receipt.received();
        assert!(received.is_empty(), "{:?}", received.len());
    }
}

#[test]
fn an_answer_to_a_ready_agent_is_typed_once_and_reported_submitted_without_a_receipt() {
    let fixture = Fixture::new();
    fixture.answer();

    fixture.deliver();
    fixture.deliver();

    assert_eq!(fixture.harness.texts_written(), [ANSWER_TEXT]);
    assert_eq!(fixture.log.outcomes(), [Outcome::Submitted]);
    fixture.assert_no_directive_record();
    assert_eq!(fixture.waiting(), 0);
}

#[test]
fn an_answer_whose_text_does_not_show_is_reported_unsubmitted_with_the_reason() {
    let fixture = Fixture::new();
    *locked(&fixture.harness.writer.delivery) = Delivery::Unsubmitted;
    fixture.answer();

    fixture.deliver();

    assert_eq!(
        fixture.log.outcomes(),
        [Outcome::Unsubmitted(NOT_SHOWN.to_owned())]
    );
    fixture.assert_no_directive_record();
}

#[test]
fn an_answer_types_nothing_while_the_agent_is_busy_and_types_after_the_condition_ends() {
    let fixture = Fixture::new();
    fixture.harness.set_readiness(Readiness::Busy);
    fixture.answer();

    fixture.deliver();
    assert!(fixture.harness.writer.lines().is_empty());
    fixture.assert_no_outcome();

    fixture.harness.set_readiness(Readiness::Ready);
    fixture.deliver();

    assert_eq!(fixture.log.outcomes(), [Outcome::Submitted]);
}

#[test]
fn an_answer_whose_text_cannot_be_written_is_withdrawn_with_the_failure() {
    let fixture = Fixture::new();
    *locked(&fixture.harness.writer.failing) = Some(fixture.family.member);
    fixture.answer();

    fixture.deliver();

    assert_eq!(
        fixture.log.outcomes(),
        [Outcome::Withdrawn(
            "the text could not be typed: the session pipe is closed".to_owned()
        )]
    );
    fixture.assert_no_directive_record();
}

#[test]
fn an_answer_of_another_session_at_the_head_is_withdrawn_and_nothing_is_typed() {
    let fixture = Fixture::new();
    fixture.answer();
    fixture.set_key(Some(OTHER_KEY));

    fixture.deliver();
    fixture.deliver();

    assert!(fixture.harness.writer.lines().is_empty());
    assert_eq!(
        fixture.log.outcomes(),
        [Outcome::Withdrawn(NEW_SESSION.to_owned())]
    );
    assert_eq!(fixture.waiting(), 0);
    fixture.assert_no_directive_record();
}

#[test]
fn an_answer_to_an_agent_that_has_no_session_key_yet_is_withdrawn() {
    let fixture = Fixture::new();
    fixture.harness.set_readiness(Readiness::Busy);
    fixture.answer();
    fixture.set_key(None);

    fixture.deliver();

    assert_eq!(
        fixture.log.outcomes(),
        [Outcome::Withdrawn(NEW_SESSION.to_owned())]
    );
}

#[test]
fn a_session_change_withdraws_the_answer_behind_a_directive_and_leaves_the_directive() {
    let fixture = Fixture::new();
    fixture.harness.set_readiness(Readiness::Busy);
    send(&fixture.harness, &fixture.family, "first");
    fixture.answer();
    fixture.set_key(Some(OTHER_KEY));

    fixture
        .harness
        .handler
        .session_changed(fixture.family.member);
    fixture
        .harness
        .handler
        .session_changed(fixture.family.member);

    assert_eq!(
        fixture.log.outcomes(),
        [Outcome::Withdrawn(NEW_SESSION.to_owned())]
    );
    assert_eq!(fixture.waiting(), 1);
}

#[test]
fn a_session_change_to_the_answers_own_session_withdraws_nothing() {
    let fixture = Fixture::new();
    fixture.harness.set_readiness(Readiness::Busy);
    fixture.answer();

    fixture
        .harness
        .handler
        .session_changed(fixture.family.member);

    fixture.assert_no_outcome();
    assert_eq!(fixture.waiting(), 1);
}

#[test]
fn a_session_change_leaves_an_answer_that_is_being_typed() {
    let fixture = Fixture::new();
    let entry = fixture.answer();
    assert!(fixture.harness.handler.queue.take_head(&entry));
    fixture.set_key(Some(OTHER_KEY));

    fixture
        .harness
        .handler
        .session_changed(fixture.family.member);

    fixture.assert_no_outcome();
}

#[test]
fn an_answer_that_waits_ten_minutes_is_withdrawn_with_the_limit_reason() {
    let fixture = Fixture::new();
    fixture.harness.set_readiness(Readiness::Busy);
    fixture.answer();

    fixture.harness.clock.advance(WAIT_LIMIT);
    fixture.harness.handler.deliver_waiting();

    assert_eq!(
        fixture.log.outcomes(),
        [Outcome::Withdrawn("not typed within 10 minutes".to_owned())]
    );
    fixture.assert_no_directive_record();
}

#[test]
fn an_answer_to_an_agent_that_exited_is_withdrawn_with_the_exit_reason() {
    let fixture = Fixture::new();
    fixture.harness.set_readiness(Readiness::Gone);
    fixture.answer();

    fixture.deliver();

    assert_eq!(
        fixture.log.outcomes(),
        [Outcome::Withdrawn("Member is no longer running".to_owned())]
    );
    fixture.assert_no_directive_record();
}

#[test]
fn a_server_stop_keeps_the_answer_and_reports_nothing() {
    let fixture = Fixture::new();
    fixture.harness.set_readiness(Readiness::Busy);
    fixture.answer();

    fixture
        .harness
        .handler
        .stop_for_server_end(Duration::from_secs(1));
    fixture.deliver();

    fixture.assert_no_outcome();
    assert!(fixture.harness.writer.lines().is_empty());
    assert_eq!(fixture.waiting(), 1);
}

#[test]
fn an_answer_that_waits_for_the_wake_is_not_typed_until_the_wait_ends() {
    let fixture = Fixture::new();
    let entry = fixture.answer_awaiting_wake();

    fixture.deliver();
    assert!(fixture.harness.writer.lines().is_empty());
    assert_eq!(fixture.waiting(), 1);

    assert!(
        fixture
            .harness
            .handler
            .end_wake_wait(fixture.family.member, entry.entry_id)
    );
    fixture.deliver();

    assert_eq!(fixture.log.outcomes(), [Outcome::Submitted]);
}

#[test]
fn withdrawing_a_waiting_answer_removes_it_once_and_leaves_any_other_entry() {
    let fixture = Fixture::new();
    fixture.harness.set_readiness(Readiness::Busy);
    send(&fixture.harness, &fixture.family, "first");
    let answer = fixture.answer_awaiting_wake();
    let handler = &fixture.harness.handler;
    let member = fixture.family.member;
    let directive = handler
        .queue
        .waiting_of(member)
        .into_iter()
        .find(|entry| entry.origin.answer().is_none())
        .expect("the directive waits");

    assert!(!handler.withdraw_waiting_answer(member, directive.entry_id, NEW_SESSION));
    assert_eq!(fixture.waiting(), 2);

    assert!(handler.withdraw_waiting_answer(member, answer.entry_id, NEW_SESSION));
    assert!(!handler.withdraw_waiting_answer(member, answer.entry_id, NEW_SESSION));

    assert_eq!(
        fixture.log.outcomes(),
        [Outcome::Withdrawn(NEW_SESSION.to_owned())]
    );
    assert_eq!(fixture.waiting(), 1);
}

#[test]
fn the_drain_of_a_gone_agent_keeps_the_answer_that_waits_for_the_wake() {
    let fixture = Fixture::new();
    fixture.harness.set_readiness(Readiness::Busy);
    send(&fixture.harness, &fixture.family, "first");
    let entry = fixture.answer_awaiting_wake();

    fixture.harness.set_readiness(Readiness::Gone);
    fixture.deliver();

    assert_eq!(fixture.waiting(), 1);
    fixture.assert_no_outcome();
    assert_eq!(fixture.harness.failures().len(), 1);
    let removed_answer = fixture
        .harness
        .kept_store
        .calls()
        .iter()
        .any(|call| match call {
            KeptCall::Remove(id) => *id == entry.entry_id,
            KeptCall::RemoveAll(ids) => ids.contains(&entry.entry_id),
            _ => false,
        });
    assert!(!removed_answer);
}

#[test]
fn an_answer_that_waits_for_the_wake_still_ends_at_the_ten_minute_limit() {
    let fixture = Fixture::new();
    fixture.answer_awaiting_wake();

    fixture.harness.clock.advance(WAIT_LIMIT);
    fixture.harness.handler.deliver_waiting();

    assert_eq!(
        fixture.log.outcomes(),
        [Outcome::Withdrawn("not typed within 10 minutes".to_owned())]
    );
}

#[test]
fn the_outcome_of_a_typed_answer_comes_before_its_row_is_removed() {
    let fixture = Fixture::new();
    fixture.answer();

    fixture.deliver();

    assert_eq!(fixture.log.outcomes(), [Outcome::Submitted]);
    assert_eq!(*locked(&fixture.log.removals_at_outcome), [0]);
    let removals = fixture
        .harness
        .kept_store
        .calls()
        .iter()
        .filter(|call| matches!(call, KeptCall::Remove(_)))
        .count();
    assert_eq!(removals, 1);
}

fn keep_answer(fixture: &Fixture) -> WaitingDirective {
    let entry = WaitingDirective::for_test(
        Sender::Person,
        fixture.family.member,
        ANSWER_TEXT,
        Timestamp::from_unix_millis(0),
        Origin::Answer(AnswerEntry::for_test()),
    );
    let row = KeptRow {
        entry: entry.clone(),
        typing_begun: false,
        counted: Duration::ZERO,
        kept_since: None,
    };
    fixture
        .harness
        .handler
        .restore(vec![row], fixture.harness.clock.wall_now(), &[]);
    entry
}

fn keep_the_target(fixture: &Fixture) {
    *locked(&fixture.harness.targets.keeps) = Ok(true);
    fixture.harness.set_readiness(Readiness::Gone);
}

#[test]
fn a_kept_answer_withdrawn_after_24_hours_is_reported_once_and_writes_no_kept_record() {
    let fixture = Fixture::new();
    keep_the_target(&fixture);
    keep_answer(&fixture);

    fixture.harness.clock.advance(HOURS_24);
    fixture.harness.handler.deliver_waiting();
    fixture.harness.handler.deliver_waiting();

    assert_eq!(
        fixture.log.outcomes(),
        [Outcome::Withdrawn(KEPT_TOO_LONG.to_owned())]
    );
    fixture.assert_no_directive_record();
}

#[test]
fn a_kept_answer_of_a_deleted_target_is_reported_once_and_writes_no_kept_record() {
    let fixture = Fixture::new();
    keep_answer(&fixture);
    fixture.harness.set_readiness(Readiness::Gone);
    fixture
        .harness
        .targets
        .deleted
        .store(true, AtomicOrdering::SeqCst);

    fixture.harness.handler.deliver_waiting();

    assert_eq!(
        fixture.log.outcomes(),
        [Outcome::Withdrawn("the target was deleted".to_owned())]
    );
    fixture.assert_no_directive_record();
}

#[test]
fn a_hold_withdraws_a_kept_directive_in_the_recheck_that_keeps_the_answer() {
    let family = family();
    let held = guarded(
        &family,
        ToggledTargets::with_names(vec![(family.lead, "Lead"), (family.member, "Member")]),
    );
    held.service.set_hold(HoldScope::Office).expect("hold");
    held.service
        .set_hold(HoldScope::Agent(family.member))
        .expect("hold");
    let fixture = Fixture::around(family, held.harness);
    keep_the_target(&fixture);
    let directive = WaitingDirective::for_test(
        Sender::Agent(fixture.family.lead),
        fixture.family.member,
        "deploy",
        Timestamp::from_unix_millis(0),
        Origin::Directive,
    );
    fixture.harness.handler.restore(
        vec![KeptRow {
            entry: directive,
            typing_begun: false,
            counted: Duration::ZERO,
            kept_since: None,
        }],
        fixture.harness.clock.wall_now(),
        &[],
    );
    keep_answer(&fixture);

    fixture.harness.handler.deliver_waiting();

    assert_eq!(fixture.waiting(), 1);
    let withdrawn: Vec<_> = fixture
        .harness
        .journal
        .kept()
        .into_iter()
        .map(|(entry, change)| (entry.text, change))
        .collect();
    assert_eq!(
        withdrawn,
        [(
            "deploy".to_owned(),
            KeptChange::Withdrawn("the office is on hold".to_owned())
        )]
    );
    fixture.assert_no_outcome();
}

#[test]
fn a_start_withdrawal_of_an_answer_goes_to_the_outcome_port_without_a_kept_record() {
    let fixture = Fixture::new();
    let entry = fixture.answer();

    fixture
        .harness
        .handler
        .withdraw_at_start(&entry, "a reason");

    assert_eq!(
        fixture.log.outcomes(),
        [Outcome::Withdrawn("a reason".to_owned())]
    );
    fixture.assert_no_directive_record();
}

#[test]
fn a_cut_off_answer_goes_to_the_outcome_port_without_a_kept_or_directive_record() {
    let fixture = Fixture::new();
    let entry = fixture.answer();

    fixture.harness.handler.cut_off_at_start(&entry);

    assert_eq!(fixture.log.outcomes(), [Outcome::CutOff]);
    fixture.assert_no_directive_record();
}

#[test]
fn the_task_line_keeps_the_last_submitted_directive_after_an_answer() {
    let fixture = Fixture::new();
    send(&fixture.harness, &fixture.family, "deploy");
    fixture.answer();

    fixture.deliver();
    fixture.deliver();

    let received: Vec<_> = fixture
        .harness
        .receipt
        .received()
        .into_iter()
        .map(|line| line.text)
        .collect();
    assert_eq!(received, ["deploy"]);
    assert_eq!(fixture.log.outcomes(), [Outcome::Submitted]);
}

const NEW_KEY: &str = "s2";
const TASK_TEXT: &str = "fix the login form";

/// Opens a task session the way a start that begins a new conversation does:
/// the agent's key is cleared, then replaced, and the host hook runs the
/// session change after each, with no queue lock held.
struct NewSessionOpener {
    family: Family,
    key: Arc<FixedKey>,
    handler: Mutex<Option<Arc<SendDirectiveHandler>>>,
}

impl NewSessionOpener {
    fn change_key(&self, key: Option<&str>) {
        *locked(&self.key.0) = key.map(str::to_owned);
        let handler = locked(&self.handler).clone();
        handler
            .expect("the handler is set")
            .session_changed(self.family.member);
    }
}

impl TaskSessionOpener for NewSessionOpener {
    fn open(&self, _request: &OpenRequest<'_>) -> Opening {
        self.change_key(None);
        self.change_key(Some(NEW_KEY));
        Opening::Opened(opened_session(&self.family, ""))
    }

    fn holds(&self, _target: AgentId, _opened: &OpenedTaskSession) -> Result<bool, String> {
        Ok(true)
    }

    fn before_submit(&self, _target: AgentId, _opened: &OpenedTaskSession) {}

    fn submitted(&self, _target: AgentId, _opened: &OpenedTaskSession, _task_text: &str) {}

    fn abandoned(&self, _target: AgentId, _opened: &OpenedTaskSession) {}
}

#[test]
fn a_task_directive_that_opens_a_new_session_withdraws_the_answer_behind_it_and_still_proceeds() {
    let Fixture {
        harness,
        family,
        log,
        key,
    } = Fixture::new();
    let opener = Arc::new(NewSessionOpener {
        family: family.clone(),
        key,
        handler: Mutex::new(None),
    });
    let handler = Arc::new(
        harness
            .handler
            .with_task_registry(Arc::new(RecordingRegistry::default()))
            .with_task_opener(opener.clone()),
    );
    *locked(&opener.handler) = Some(handler.clone());
    handler
        .handle_task(family.lead, family.member, TASK_TEXT, &named("fix login"))
        .expect("queued");
    handler
        .queue_answer(family.member, ANSWER_TEXT, AnswerEntry::for_test())
        .expect("accepted");

    for _ in 0..3 {
        harness.clock.advance(SETTLE_AFTER_TYPING);
        handler.deliver_waiting();
    }

    assert_eq!(log.outcomes(), [Outcome::Withdrawn(NEW_SESSION.to_owned())]);
    let typed: Vec<_> = harness
        .writer
        .lines()
        .into_iter()
        .map(|line| line.text)
        .collect();
    assert_eq!(typed, [TASK_TEXT]);
    assert_eq!(handler.waiting_count(family.member), 0);
}

#[test]
fn an_asleep_target_drains_the_report_behind_a_waking_answer_and_keeps_the_answer() {
    let fixture = Fixture::new();
    fixture.answer_awaiting_wake();
    let report = WaitingDirective::for_test(
        Sender::Agent(fixture.family.lead),
        fixture.family.member,
        "status",
        Timestamp::from_unix_millis(0),
        Origin::Directive,
    );
    assert!(matches!(
        fixture.harness.handler.queue.push(report),
        DirectivePush::Added { .. }
    ));
    fixture.harness.set_readiness(Readiness::Gone);
    *locked(&fixture.harness.targets.asleep) = Some(fixture.family.member);

    fixture.deliver();

    assert_eq!(fixture.waiting(), 1);
    assert_eq!(fixture.harness.failures().len(), 1);
    fixture.assert_no_outcome();
}

#[test]
fn a_deleted_target_withdraws_a_waking_answer_at_the_front_once_with_the_deleted_reason() {
    let fixture = Fixture::new();
    fixture.answer_awaiting_wake();
    fixture.harness.set_readiness(Readiness::Gone);
    fixture
        .harness
        .targets
        .deleted
        .store(true, AtomicOrdering::SeqCst);

    fixture.deliver();
    fixture.deliver();

    assert_eq!(
        fixture.log.outcomes(),
        [Outcome::Withdrawn("the target was deleted".to_owned())]
    );
    assert_eq!(fixture.waiting(), 0);
    assert!(fixture.harness.writer.lines().is_empty());
}

#[test]
fn a_target_that_stopped_after_its_start_failed_withdraws_the_answer_once_and_types_nothing() {
    let fixture = Fixture::new();
    fixture.answer();
    *locked(&fixture.harness.targets.stopped) = Some(fixture.family.member);
    fixture.harness.set_readiness(Readiness::Gone);

    fixture.deliver();
    fixture.deliver();

    assert_eq!(
        fixture.log.outcomes(),
        [Outcome::Withdrawn("Member is no longer running".to_owned())]
    );
    assert!(fixture.harness.writer.lines().is_empty());
}
