// SPDX-License-Identifier: AGPL-3.0-or-later

//! The briefing update entry of 0068/D8: one waits at most, it carries the
//! briefing built last, an update equal to the given, typed or withdrawn
//! briefing or with a failed build leaves quietly, only the person's
//! withdraw of it is recorded, and the rules of the queue hold for it.

use std::sync::atomic::Ordering;

use super::*;
use crate::common::ports::{BriefingText, StartBriefing, StartHolds, UnreadableBriefing};

const FIRST: &str = "You are Member, member in this office.";
const SECOND: &str = "You are Member, team lead in this office.";

const PINNED: &str = "\nPinned: ";

/// The text before the pinned titles, which give no update.
fn compared(text: &str) -> &str {
    text.split_once(PINNED).map_or(text, |(before, _)| before)
}

/// What the fake answers to type.
#[derive(Default, Clone)]
enum Typed {
    #[default]
    Current,
    Note(String),
    Nothing,
}

/// The briefing of the agent as the agent module would answer it.
#[derive(Default)]
struct FakeBriefingTexts {
    current: Mutex<Option<String>>,
    given: Mutex<Option<String>>,
    recorded: Mutex<Vec<String>>,
    recorded_starts: Mutex<Vec<Option<StartBriefing>>>,
    failures: Mutex<Vec<String>>,
    asked_holds: Mutex<Vec<StartHolds>>,
    typed: Mutex<Typed>,
    refuses_updates: AtomicBool,
    given_unreadable: AtomicBool,
}

impl FakeBriefingTexts {
    fn with_current(text: &str) -> Arc<Self> {
        let texts = Arc::new(Self::default());
        texts.set_current(Some(text));
        texts
    }

    fn set_current(&self, text: Option<&str>) {
        *locked(&self.current) = text.map(str::to_owned);
    }

    fn set_given(&self, text: &str) {
        *locked(&self.given) = Some(text.to_owned());
    }
}

impl BriefingTexts for FakeBriefingTexts {
    fn takes_updates(&self, _agent_id: AgentId) -> bool {
        !self.refuses_updates.load(Ordering::SeqCst)
    }

    fn current(&self, _agent_id: AgentId, holds: StartHolds) -> Option<BriefingText> {
        locked(&self.asked_holds).push(holds);
        let typed = locked(&self.typed).clone();
        locked(&self.current).clone().map(|text| BriefingText {
            typed: match &typed {
                Typed::Current => Some(text.clone()),
                Typed::Note(note) => Some(note.clone()),
                Typed::Nothing => None,
            },
            is_note: !matches!(typed, Typed::Current),
            compared_text: compared(&text).to_owned(),
            text,
            cut_parts: Vec::new(),
            parts: Vec::new(),
        })
    }

    fn is_given(
        &self,
        _agent_id: AgentId,
        briefing: &BriefingText,
    ) -> Result<bool, UnreadableBriefing> {
        if self.given_unreadable.load(Ordering::SeqCst) {
            return Err(UnreadableBriefing);
        }
        Ok(locked(&self.given)
            .as_deref()
            .is_some_and(|given| compared(given) == briefing.compared_text))
    }

    fn record_given(
        &self,
        _agent_id: AgentId,
        briefing: BriefingText,
        start: Option<&StartBriefing>,
    ) {
        locked(&self.recorded).push(briefing.text);
        locked(&self.recorded_starts).push(start.cloned());
    }

    fn record_failure(&self, _agent_id: AgentId, reason: String) {
        locked(&self.failures).push(reason);
    }
}

fn briefing_harness(family: &Family, texts: &Arc<FakeBriefingTexts>) -> Harness {
    harness_with_briefing(
        family,
        ToggledTargets::with_names(vec![(family.lead, "Lead"), (family.member, "Member")]),
        RecordingWriter::new(None),
        Some(Arc::clone(texts) as Arc<dyn BriefingTexts>),
    )
}

/// Pushes the briefing the agent module builds now, as the watch does; no
/// build, no push.
fn push_current(harness: &Harness, family: &Family, texts: &FakeBriefingTexts) -> bool {
    let current = locked(&texts.current).clone();
    current.is_some_and(|text| {
        harness
            .handler
            .push_briefing_update(family.member, &text, compared(&text))
    })
}

fn batch_start() -> StartBriefing {
    StartBriefing {
        reason: Some("the stub is a batch file".to_owned()),
        holds: StartHolds::Nothing,
    }
}

fn waiting_update(harness: &Harness, family: &Family) -> WaitingDirective {
    harness
        .handler
        .queue
        .waiting_of(family.member)
        .into_iter()
        .find(|entry| entry.origin.is_briefing_update())
        .expect("a briefing update waits")
}

#[test]
fn an_update_is_not_editable_and_the_office_passes_the_recheck() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    let harness = briefing_harness(&family, &texts);
    harness.set_readiness(Readiness::Busy);

    assert!(push_current(&harness, &family, &texts));

    let update = waiting_update(&harness, &family);
    assert_eq!(update.text, FIRST);
    assert!(!update.is_editable());
    assert!(matches!(
        harness.handler.recheck_against(&update, &family.rows),
        Recheck::Allowed
    ));
}

#[test]
fn at_most_one_update_waits() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    let harness = briefing_harness(&family, &texts);
    harness.set_readiness(Readiness::Busy);

    assert!(push_current(&harness, &family, &texts));
    texts.set_current(Some(SECOND));

    assert!(!push_current(&harness, &family, &texts));
    assert_eq!(harness.handler.waiting_count(family.member), 1);
}

#[test]
fn a_failed_build_queues_nothing() {
    let family = family();
    let texts = Arc::new(FakeBriefingTexts::default());
    let harness = briefing_harness(&family, &texts);

    assert!(!push_current(&harness, &family, &texts));
    assert_eq!(harness.handler.waiting_count(family.member), 0);
}

#[test]
fn the_briefing_built_last_is_typed_kept_as_given_and_leaves_the_task_line() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    let harness = briefing_harness(&family, &texts);
    harness.set_readiness(Readiness::Busy);
    assert!(push_current(&harness, &family, &texts));
    texts.set_current(Some(SECOND));

    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();

    assert_eq!(harness.texts_written(), vec![SECOND.to_owned()]);
    assert_eq!(locked(&texts.recorded).clone(), vec![SECOND.to_owned()]);
    assert_eq!(harness.receipt.received().len(), 0);
    assert_eq!(harness.journal.attempts().len(), 0);
}

#[test]
fn an_update_equal_to_the_given_briefing_leaves_untyped_and_unrecorded() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    let harness = briefing_harness(&family, &texts);
    harness.set_readiness(Readiness::Busy);
    assert!(push_current(&harness, &family, &texts));
    texts.set_given(FIRST);

    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();

    assert_eq!(harness.texts_written(), Vec::<String>::new());
    assert_eq!(harness.handler.waiting_count(family.member), 0);
    assert_eq!(harness.journal.by_person().len(), 0);
    assert_eq!(harness.journal.kept().len(), 0);
    assert_eq!(locked(&texts.recorded).len(), 0);
}

#[test]
fn a_failed_build_at_delivery_says_why_and_types_nothing() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    let harness = briefing_harness(&family, &texts);
    harness.set_readiness(Readiness::Busy);
    assert!(push_current(&harness, &family, &texts));
    texts.set_current(None);

    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();

    assert_eq!(harness.texts_written(), Vec::<String>::new());
    assert_eq!(
        locked(&texts.failures).clone(),
        vec![BRIEFING_BUILD_FAILED.to_owned()]
    );
    assert_eq!(harness.handler.waiting_count(family.member), 0);
}

#[test]
fn a_withdrawn_update_stays_out_until_the_briefing_changes() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    let harness = briefing_harness(&family, &texts);
    harness.set_readiness(Readiness::Busy);
    assert!(push_current(&harness, &family, &texts));
    let update = waiting_update(&harness, &family);

    harness
        .handler
        .withdraw_by_person(family.member, update.entry_id, update.version)
        .expect("withdrawn");

    let withdrawn = harness.journal.by_person();
    assert_eq!(withdrawn.len(), 1);
    assert_eq!(withdrawn[0].1, PersonChange::Withdrawn);
    assert!(!push_current(&harness, &family, &texts));
    texts.set_current(Some(SECOND));
    assert!(push_current(&harness, &family, &texts));
}

#[test]
fn the_typed_briefing_queues_no_second_update_even_when_its_record_failed() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    let harness = briefing_harness(&family, &texts);
    assert!(push_current(&harness, &family, &texts));
    harness.deliver_all();
    assert_eq!(harness.texts_written(), vec![FIRST.to_owned()]);

    // The fake keeps no given row, as when its write failed.
    assert!(!push_current(&harness, &family, &texts));
    texts.set_current(Some(SECOND));
    assert!(push_current(&harness, &family, &texts));
}

#[test]
fn an_agent_that_takes_no_update_gets_nothing_typed() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    let harness = briefing_harness(&family, &texts);
    assert!(push_current(&harness, &family, &texts));
    texts.refuses_updates.store(true, Ordering::SeqCst);

    harness.deliver_all();

    assert_eq!(harness.texts_written(), Vec::<String>::new());
    assert_eq!(harness.handler.waiting_count(family.member), 0);
    assert_eq!(harness.journal.attempts().len(), 0);
}

#[test]
fn an_unreadable_given_briefing_keeps_the_update_for_the_next_round() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    let harness = briefing_harness(&family, &texts);
    assert!(push_current(&harness, &family, &texts));
    texts.given_unreadable.store(true, Ordering::SeqCst);

    harness.deliver_all();

    assert_eq!(harness.texts_written(), Vec::<String>::new());
    assert_eq!(harness.handler.waiting_count(family.member), 1);
}

#[test]
fn an_update_for_an_archived_agent_is_refused_without_a_record() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    let harness = briefing_harness(&family, &texts);
    harness.set_readiness(Readiness::Busy);
    assert!(push_current(&harness, &family, &texts));
    let update = waiting_update(&harness, &family);
    locked(&harness.targets.archived).push(family.member);

    assert!(matches!(
        harness.handler.recheck_against(&update, &family.rows),
        Recheck::Refused(_)
    ));
    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();

    assert_eq!(harness.texts_written(), Vec::<String>::new());
    assert_eq!(harness.failures(), Vec::<String>::new());
}

#[test]
fn a_kept_update_cut_off_at_start_has_no_record() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    let harness = briefing_harness(&family, &texts);
    harness.set_readiness(Readiness::Busy);
    assert!(push_current(&harness, &family, &texts));

    harness
        .handler
        .cut_off_at_start(&waiting_update(&harness, &family));

    assert_eq!(harness.journal.kept().len(), 0);
}

#[test]
fn the_update_of_a_start_goes_first_and_replaces_a_waiting_one() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    let harness = briefing_harness(&family, &texts);
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "the task");
    assert!(push_current(&harness, &family, &texts));
    texts.set_current(Some(SECOND));

    assert!(
        harness
            .handler
            .push_briefing_update_first(family.member, batch_start())
    );

    let waiting = harness.handler.queue.waiting_of(family.member);
    let texts_in_order: Vec<&str> = waiting.iter().map(|entry| entry.text.as_str()).collect();
    assert_eq!(texts_in_order, vec![SECOND, "the task"]);
}

#[test]
fn a_new_session_forgets_the_withdrawn_briefing() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    let harness = briefing_harness(&family, &texts);
    harness.set_readiness(Readiness::Busy);
    assert!(push_current(&harness, &family, &texts));
    let update = waiting_update(&harness, &family);
    harness
        .handler
        .withdraw_by_person(family.member, update.entry_id, update.version)
        .expect("withdrawn");

    harness
        .handler
        .briefing_session_started(family.member, StartHolds::Nothing);
    assert!(
        harness
            .handler
            .push_briefing_update_first(family.member, batch_start())
    );
    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();

    assert_eq!(harness.texts_written(), vec![FIRST.to_owned()]);
}

#[test]
fn a_full_queue_keeps_the_update_of_a_start_out() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    let harness = briefing_harness(&family, &texts);
    harness.set_readiness(Readiness::Busy);
    for number in 0..QUEUE_LIMIT {
        send(&harness, &family, &format!("step {number}"));
    }

    assert!(
        !harness
            .handler
            .push_briefing_update_first(family.member, batch_start())
    );
    assert_eq!(harness.handler.waiting_count(family.member), QUEUE_LIMIT);
}

#[test]
fn a_full_queue_holds_the_update_until_there_is_room() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    let harness = briefing_harness(&family, &texts);
    harness.set_readiness(Readiness::Busy);
    for number in 0..QUEUE_LIMIT {
        harness
            .handler
            .handle(family.lead, family.member, &format!("step {number}"))
            .expect("queued");
    }

    assert!(!push_current(&harness, &family, &texts));

    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();
    assert!(push_current(&harness, &family, &texts));
}

#[test]
fn a_claim_that_moved_during_the_build_is_not_refreshed() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    let harness = briefing_harness(&family, &texts);
    harness.set_readiness(Readiness::Busy);
    assert!(push_current(&harness, &family, &texts));
    let claimed = waiting_update(&harness, &family);

    let refreshed = harness
        .handler
        .queue
        .refresh_office_text(&claimed, SECOND)
        .expect("the claim is current");

    assert_eq!(refreshed.version, claimed.version + 1);
    assert_eq!(
        harness.handler.queue.refresh_office_text(&claimed, FIRST),
        None
    );
    assert_eq!(waiting_update(&harness, &family).text, SECOND);
}

#[test]
fn a_withdraw_refuses_the_briefing_of_now_not_the_older_listed_text() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    let harness = briefing_harness(&family, &texts);
    harness.set_readiness(Readiness::Busy);
    assert!(push_current(&harness, &family, &texts));
    texts.set_current(Some(SECOND));
    let update = waiting_update(&harness, &family);

    harness
        .handler
        .withdraw_by_person(family.member, update.entry_id, update.version)
        .expect("withdrawn");

    assert!(!push_current(&harness, &family, &texts));
}

/// The queued text holds what the comparison leaves out, so the text alone
/// would not keep the update out.
#[test]
fn a_withdraw_while_no_briefing_can_be_built_keeps_the_update_out() {
    let family = family();
    let with_pin = format!("{FIRST}{PINNED}Port");
    let texts = FakeBriefingTexts::with_current(&with_pin);
    let harness = briefing_harness(&family, &texts);
    harness.set_readiness(Readiness::Busy);
    assert!(push_current(&harness, &family, &texts));
    let update = waiting_update(&harness, &family);
    texts.set_current(None);

    harness
        .handler
        .withdraw_by_person(family.member, update.entry_id, update.version)
        .expect("withdrawn");

    texts.set_current(Some(&with_pin));
    assert!(!push_current(&harness, &family, &texts));
}

#[test]
fn the_update_of_a_start_waits_behind_an_entry_whose_typing_began() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    let harness = briefing_harness(&family, &texts);
    harness.set_readiness(Readiness::Busy);
    send(&harness, &family, "the task");
    let task = harness.handler.queue.waiting_of(family.member)[0].clone();
    assert!(
        harness
            .handler
            .queue
            .begin_steps(family.member, task.entry_id, task.version)
    );

    assert!(
        harness
            .handler
            .push_briefing_update_first(family.member, batch_start())
    );

    let waiting = harness.handler.queue.waiting_of(family.member);
    let texts_in_order: Vec<&str> = waiting.iter().map(|entry| entry.text.as_str()).collect();
    assert_eq!(texts_in_order, vec!["the task", FIRST]);
}

#[test]
fn the_briefing_of_a_start_is_typed_even_when_it_equals_the_given_one() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    texts.set_given(FIRST);
    let harness = briefing_harness(&family, &texts);
    harness
        .handler
        .briefing_session_started(family.member, StartHolds::Nothing);
    assert!(
        harness
            .handler
            .push_briefing_update_first(family.member, batch_start())
    );

    harness.deliver_all();

    assert_eq!(harness.texts_written(), vec![FIRST.to_owned()]);
    assert_eq!(
        locked(&texts.recorded_starts).clone(),
        vec![Some(batch_start())]
    );
}

#[test]
fn a_later_update_after_a_withdrawn_start_is_recorded_as_an_update() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    let harness = briefing_harness(&family, &texts);
    harness.set_readiness(Readiness::Busy);
    assert!(
        harness
            .handler
            .push_briefing_update_first(family.member, batch_start())
    );
    let start = waiting_update(&harness, &family);
    harness
        .handler
        .withdraw_by_person(family.member, start.entry_id, start.version)
        .expect("withdrawn");
    texts.set_current(Some(SECOND));
    assert!(push_current(&harness, &family, &texts));

    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();

    assert_eq!(harness.texts_written(), vec![SECOND.to_owned()]);
    assert_eq!(locked(&texts.recorded_starts).clone(), vec![None]);
}

#[test]
fn the_update_of_a_start_kept_out_by_a_full_queue_goes_in_when_there_is_room() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    let harness = briefing_harness(&family, &texts);
    harness.set_readiness(Readiness::Busy);
    for number in 0..QUEUE_LIMIT {
        send(&harness, &family, &format!("step {number}"));
    }
    assert!(
        !harness
            .handler
            .push_briefing_update_first(family.member, batch_start())
    );
    assert!(!harness.handler.push_unqueued_start(family.member));

    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();
    assert!(harness.handler.push_unqueued_start(family.member));
    assert!(!harness.handler.push_unqueued_start(family.member));
    harness.deliver_all();

    assert_eq!(
        locked(&texts.recorded_starts).clone(),
        vec![Some(batch_start())]
    );
}

#[test]
fn the_update_of_a_start_whose_build_failed_at_delivery_goes_in_again() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    let harness = briefing_harness(&family, &texts);
    harness.set_readiness(Readiness::Busy);
    assert!(
        harness
            .handler
            .push_briefing_update_first(family.member, batch_start())
    );
    texts.set_current(None);
    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();
    assert!(!harness.handler.push_unqueued_start(family.member));

    texts.set_current(Some(FIRST));
    assert!(harness.handler.push_unqueued_start(family.member));
    harness.deliver_all();

    assert_eq!(harness.texts_written(), vec![FIRST.to_owned()]);
}

#[test]
fn a_withdrawn_or_superseded_start_is_not_queued_again() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    let harness = briefing_harness(&family, &texts);
    harness.set_readiness(Readiness::Busy);
    assert!(
        harness
            .handler
            .push_briefing_update_first(family.member, batch_start())
    );
    let start = waiting_update(&harness, &family);
    harness
        .handler
        .withdraw_by_person(family.member, start.entry_id, start.version)
        .expect("withdrawn");
    assert!(!harness.handler.push_unqueued_start(family.member));

    texts.set_current(None);
    assert!(
        !harness
            .handler
            .push_briefing_update_first(family.member, batch_start())
    );
    harness
        .handler
        .briefing_session_started(family.member, StartHolds::Nothing);
    texts.set_current(Some(FIRST));
    assert!(!harness.handler.push_unqueued_start(family.member));
}

#[test]
fn an_update_that_does_not_show_says_why_and_is_not_typed_again_until_it_changes() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    let harness = briefing_harness(&family, &texts);
    *locked(&harness.writer.delivery) = Delivery::Unsubmitted;
    assert!(push_current(&harness, &family, &texts));

    harness.deliver_all();

    assert_eq!(harness.texts_written(), vec![FIRST.to_owned()]);
    assert_eq!(locked(&texts.recorded).clone(), Vec::<String>::new());
    assert_eq!(
        locked(&texts.failures).clone(),
        vec![BRIEFING_NOT_SHOWN.to_owned()]
    );
    assert!(!push_current(&harness, &family, &texts));
    texts.set_current(Some(SECOND));
    assert!(push_current(&harness, &family, &texts));
}

#[test]
fn a_briefing_whose_typing_broke_before_the_text_is_typed_again() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    let harness = briefing_harness(&family, &texts);
    *locked(&harness.writer.breaks) = true;
    assert!(push_current(&harness, &family, &texts));
    harness.deliver_all();
    assert_eq!(harness.texts_written(), Vec::<String>::new());

    assert!(push_current(&harness, &family, &texts));
    harness.deliver_all();

    assert_eq!(harness.texts_written(), [FIRST]);
}

/// 0110: a briefing that a person interrupted waits until it changes; one that
/// finds a person at the line stays in the queue.
#[test]
fn an_interrupted_briefing_says_why_and_one_at_a_used_line_waits() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    let harness = briefing_harness(&family, &texts);
    *locked(&harness.writer.line_in_use) = true;
    assert!(push_current(&harness, &family, &texts));
    harness.deliver_all();
    assert_eq!(harness.texts_written(), Vec::<String>::new());
    assert!(harness.handler.has_briefing_update_waiting(family.member));

    *locked(&harness.writer.line_in_use) = false;
    *locked(&harness.writer.delivery) = Delivery::Interrupted;
    harness.deliver_all();

    assert_eq!(harness.texts_written(), vec![FIRST.to_owned()]);
    assert_eq!(
        locked(&texts.failures).clone(),
        vec![BRIEFING_INTERRUPTED.to_owned()]
    );
    assert!(!push_current(&harness, &family, &texts));
}

#[test]
fn no_update_goes_in_for_an_agent_asleep_or_going_to_sleep() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    let harness = briefing_harness(&family, &texts);
    harness.set_readiness(Readiness::Busy);
    for number in 0..QUEUE_LIMIT {
        send(&harness, &family, &format!("step {number}"));
    }
    assert!(
        !harness
            .handler
            .push_briefing_update_first(family.member, batch_start())
    );
    *locked(&harness.targets.asleep) = Some(family.member);

    assert!(!push_current(&harness, &family, &texts));
    assert!(!harness.handler.push_unqueued_start(family.member));
    assert!(!harness.handler.has_briefing_update_waiting(family.member));

    *locked(&harness.targets.asleep) = None;
    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();
    assert!(harness.handler.push_unqueued_start(family.member));
}

#[test]
fn a_change_note_is_typed_and_the_whole_briefing_is_kept_as_given() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(SECOND);
    let harness = briefing_harness(&family, &texts);
    texts.set_given(FIRST);
    *locked(&texts.typed) = Typed::Note("Your role changed.".to_owned());

    assert!(push_current(&harness, &family, &texts));
    harness.deliver_all();

    assert_eq!(
        harness.texts_written(),
        vec!["Your role changed.".to_owned()]
    );
    assert_eq!(locked(&texts.recorded).clone(), vec![SECOND.to_owned()]);
    assert!(!push_current(&harness, &family, &texts));
}

#[test]
fn a_start_whose_session_holds_the_briefing_types_nothing_and_is_not_queued_again() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    let harness = briefing_harness(&family, &texts);
    *locked(&texts.typed) = Typed::Nothing;
    assert!(
        harness
            .handler
            .push_briefing_update_first(family.member, batch_start())
    );

    harness.deliver_all();

    assert_eq!(harness.texts_written(), Vec::<String>::new());
    assert_eq!(locked(&texts.recorded).len(), 0);
    assert!(!harness.handler.push_unqueued_start(family.member));
}

/// What the session of the member holds when its next update is built.
fn holds_at_next_update(
    harness: &Harness,
    family: &Family,
    texts: &FakeBriefingTexts,
) -> StartHolds {
    texts.set_current(Some(SECOND));
    assert!(push_current(harness, family, texts));
    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();
    *locked(&texts.asked_holds).last().expect("a build")
}

/// The row of an earlier session says nothing about this one, so its next
/// update may not be a note of what changed since that row.
#[test]
fn a_session_whose_start_text_was_withdrawn_still_holds_what_its_start_found() {
    for holds in [StartHolds::Nothing, StartHolds::Other] {
        let family = family();
        let texts = FakeBriefingTexts::with_current(FIRST);
        let harness = briefing_harness(&family, &texts);
        harness.set_readiness(Readiness::Busy);
        harness
            .handler
            .briefing_session_started(family.member, holds);
        let start = StartBriefing {
            holds,
            ..batch_start()
        };
        assert!(
            harness
                .handler
                .push_briefing_update_first(family.member, start)
        );
        let waiting = waiting_update(&harness, &family);
        harness
            .handler
            .withdraw_by_person(family.member, waiting.entry_id, waiting.version)
            .expect("withdrawn");

        assert_eq!(holds_at_next_update(&harness, &family, &texts), holds);
    }
}

#[test]
fn a_session_holds_the_given_briefing_only_after_a_submitted_text() {
    let outcomes = [
        (true, Delivery::Submitted, StartHolds::Nothing),
        (false, Delivery::Unsubmitted, StartHolds::Nothing),
        (false, Delivery::Submitted, StartHolds::Given),
    ];
    for (fails, delivery, expected) in outcomes {
        let family = family();
        let texts = FakeBriefingTexts::with_current(FIRST);
        let harness = briefing_harness(&family, &texts);
        *locked(&harness.writer.failing) = fails.then_some(family.member);
        *locked(&harness.writer.delivery) = delivery;
        harness
            .handler
            .briefing_session_started(family.member, StartHolds::Nothing);
        harness
            .handler
            .push_briefing_update_first(family.member, batch_start());
        harness.deliver_all();

        assert_eq!(holds_at_next_update(&harness, &family, &texts), expected);
    }
}

#[test]
fn a_new_session_that_holds_the_given_briefing_forgets_what_the_last_one_held() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    let harness = briefing_harness(&family, &texts);
    for holds in [StartHolds::Nothing, StartHolds::Given] {
        harness
            .handler
            .briefing_session_started(family.member, holds);
    }

    assert_eq!(
        holds_at_next_update(&harness, &family, &texts),
        StartHolds::Given
    );
}

#[test]
fn a_session_whose_briefing_could_not_be_built_gets_it_when_a_build_works() {
    let family = family();
    let texts = Arc::new(FakeBriefingTexts::default());
    // The row of an earlier session, with the same text.
    texts.set_given(FIRST);
    let harness = briefing_harness(&family, &texts);
    harness
        .handler
        .briefing_session_started(family.member, StartHolds::Nothing);
    assert!(
        !harness
            .handler
            .push_briefing_update_first(family.member, batch_start())
    );
    texts.set_current(Some(FIRST));

    assert!(harness.handler.push_unqueued_start(family.member));
    harness.deliver_all();

    assert_eq!(harness.texts_written(), vec![FIRST.to_owned()]);
    assert_eq!(
        locked(&texts.asked_holds).last(),
        Some(&StartHolds::Nothing)
    );
}

/// The row of an earlier session with the same text says nothing about a
/// session that never got it.
#[test]
fn a_start_text_whose_typing_failed_is_typed_again_although_an_earlier_session_got_it() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    texts.set_given(FIRST);
    let harness = briefing_harness(&family, &texts);
    harness
        .handler
        .briefing_session_started(family.member, StartHolds::Nothing);
    *locked(&harness.writer.failing) = Some(family.member);
    harness
        .handler
        .push_briefing_update_first(family.member, batch_start());
    harness.deliver_all();
    assert!(!harness.handler.holds_given_briefing(family.member));
    *locked(&harness.writer.failing) = None;

    assert!(push_current(&harness, &family, &texts));
    harness.deliver_all();

    assert_eq!(locked(&texts.recorded).clone(), vec![FIRST.to_owned()]);
    assert!(harness.handler.holds_given_briefing(family.member));
}

/// 0100/FR-009.
#[test]
fn a_change_of_the_pins_after_the_typed_briefing_gives_no_update() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(FIRST);
    let harness = briefing_harness(&family, &texts);
    assert!(push_current(&harness, &family, &texts));
    harness.deliver_all();

    texts.set_current(Some(&format!("{FIRST}{PINNED}Port")));

    assert!(!push_current(&harness, &family, &texts));
    assert_eq!(harness.texts_written(), vec![FIRST.to_owned()]);
}

#[test]
fn an_update_that_differs_from_the_given_briefing_only_in_its_pins_leaves_untyped() {
    let family = family();
    let texts = FakeBriefingTexts::with_current(SECOND);
    let harness = briefing_harness(&family, &texts);
    harness.set_readiness(Readiness::Busy);
    assert!(push_current(&harness, &family, &texts));
    texts.set_given(FIRST);
    texts.set_current(Some(&format!("{FIRST}{PINNED}Port")));

    harness.set_readiness(Readiness::Ready);
    harness.deliver_all();

    assert_eq!(harness.texts_written(), Vec::<String>::new());
    assert_eq!(harness.handler.waiting_count(family.member), 0);
}
