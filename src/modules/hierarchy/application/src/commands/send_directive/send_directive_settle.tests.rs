// SPDX-License-Identifier: AGPL-3.0-or-later

//! The sweep before a wake and the settle step of a wake that did not
//! continue the session (0059/D7, D8): what leaves the queue, who records it,
//! and what the wake book is asked inside the same queue-lock step.

use std::sync::Barrier;
use std::thread;

use hierarchy_domain::HoldScope;

use super::answers::{RecordingAnswers, with_answers};
use super::hold_guard::guarded;
use super::wake_accept::{RecordingWakes, report_for_wake, set_receiving, with_wakes};
use super::withdraw_by_person::{RUN, with_outcomes};
use super::*;
use crate::common::ports::{Receiving, SettleScope, SweepEnd, WakeActor, WakeMarks};

const RACE_ROUNDS: usize = 200;
const NO_ENTRY_REASON: &str = "no entry waits for the wake";
const HOLD_REASON: &str = "the office is on hold";
const WAKE_REASON: &str = "the wake did not continue the session: the agent ended";
const WITHDRAWN_PREFIX: &str = "withdrawn before typing: ";

/// Records which marks the wake book was asked for; `settles` is what the
/// settle mark answers.
struct RecordingMarks {
    settles: bool,
    calls: Vec<&'static str>,
}

impl RecordingMarks {
    fn allowing() -> Self {
        Self {
            settles: true,
            calls: Vec::new(),
        }
    }

    fn refusing() -> Self {
        Self {
            settles: false,
            calls: Vec::new(),
        }
    }
}

impl WakeMarks for RecordingMarks {
    fn settle(&mut self) -> bool {
        self.calls.push("settle");
        self.settles
    }

    fn person_entry(&mut self) {
        self.calls.push("person_entry");
    }

    fn finish(&mut self) {
        self.calls.push("finish");
    }
}

fn ceo_of(family: &Family) -> AgentId {
    family.rows[0].agent_id
}

fn full_names(family: &Family) -> ToggledTargets {
    ToggledTargets::with_names(vec![
        (ceo_of(family), "Ceo"),
        (family.lead, "Lead"),
        (family.member, "Member"),
    ])
}

fn sleeping_family_harness(family: &Family) -> (Harness, Arc<RecordingWakes>) {
    with_wakes(harness_for(
        family,
        full_names(family),
        RecordingWriter::new(None),
    ))
}

fn send_from(harness: &Harness, sender: AgentId, target: AgentId, text: &str) {
    harness
        .handler
        .handle(sender, target, text)
        .expect("accepted");
}

fn queue_report(harness: &Harness, family: &Family) {
    harness
        .handler
        .send_report(&report_for_wake(family), &family.rows)
        .expect("accepted");
}

fn queue_scheduled_for(harness: &Harness, target: AgentId, joined: bool) {
    let directive = ScheduledDirective {
        schedule: ScheduleId::from_u128(9),
        schedule_name: "Nightly".to_owned(),
        target,
        text: "nightly check".to_owned(),
        run_id: RUN,
    };
    harness
        .handler
        .queue_scheduled(&directive, joined)
        .expect("accepted");
}

fn queue_answer_for(harness: &Harness, target: AgentId) {
    harness
        .handler
        .queue_answer(target, "use option B", AnswerEntry::for_test())
        .expect("accepted");
}

fn withdrawals(harness: &Harness) -> Vec<Journaled> {
    harness
        .journal
        .attempts()
        .into_iter()
        .filter(|attempt| {
            attempt
                .failure
                .as_deref()
                .is_some_and(|failure| failure.starts_with(WITHDRAWN_PREFIX))
        })
        .collect()
}

fn move_member_under_the_other_lead(harness: &Harness, family: &Family) {
    for row in locked(&harness.store.rows).iter_mut() {
        if row.agent_id == family.member {
            row.parent_agent_id = Some(family.other_lead);
        }
    }
}

fn sender_actor(id: AgentId, name: &str, is_report: bool) -> WakeActor {
    WakeActor::Sender {
        id,
        name: name.to_owned(),
        is_report,
    }
}

#[test]
fn the_sweep_withdraws_the_entry_of_a_held_sender_once_and_keeps_the_rest() {
    let family = family();
    let held = guarded(&family, full_names(&family));
    let service = held.service.clone();
    let (harness, _wakes) = with_wakes(held.harness);
    send_from(&harness, ceo_of(&family), family.lead, "from the top");
    queue_report(&harness, &family);
    service
        .set_hold(HoldScope::Agent(family.member))
        .expect("hold on the reporting member");
    let mut marks = RecordingMarks::allowing();

    let end = harness
        .handler
        .sweep_before_wake(family.lead, None, &mut marks);

    assert_eq!(
        end,
        SweepEnd::GoOn {
            actor: sender_actor(ceo_of(&family), "Ceo", false),
            person_joined: false,
        }
    );
    let withdrawn = withdrawals(&harness);
    assert_eq!(withdrawn.len(), 1);
    assert_eq!(withdrawn[0].sender, family.member);
    assert_eq!(harness.handler.waiting_count(family.lead), 1);
    assert_eq!(marks.calls, Vec::<&str>::new());
}

#[test]
fn the_sweep_withdraws_the_entry_of_a_sender_that_left_the_subtree_once_and_keeps_the_rest() {
    let family = family();
    let (harness, _wakes) = sleeping_family_harness(&family);
    send_from(&harness, family.lead, family.member, "from the lead");
    send_from(&harness, ceo_of(&family), family.member, "from the top");
    move_member_under_the_other_lead(&harness, &family);
    let mut marks = RecordingMarks::allowing();

    let end = harness
        .handler
        .sweep_before_wake(family.member, None, &mut marks);

    assert_eq!(
        end,
        SweepEnd::GoOn {
            actor: sender_actor(ceo_of(&family), "Ceo", false),
            person_joined: false,
        }
    );
    let withdrawn = withdrawals(&harness);
    assert_eq!(withdrawn.len(), 1);
    assert_eq!(withdrawn[0].sender, family.lead);
    assert_eq!(harness.handler.waiting_count(family.member), 1);
}

#[test]
fn the_wake_actor_is_a_directive_or_report_sender_first_then_a_schedule_then_the_person() {
    let family = family();
    let (harness, _wakes) = sleeping_family_harness(&family);
    assert_eq!(harness.handler.wake_actor(family.member), WakeActor::Person);

    queue_answer_for(&harness, family.member);
    assert_eq!(harness.handler.wake_actor(family.member), WakeActor::Person);

    queue_scheduled_for(&harness, family.member, true);
    assert_eq!(
        harness.handler.wake_actor(family.member),
        WakeActor::Schedule(ScheduleId::from_u128(9))
    );

    send_from(&harness, family.lead, family.member, "a directive");
    assert_eq!(
        harness.handler.wake_actor(family.member),
        sender_actor(family.lead, "Lead", false)
    );

    queue_report(&harness, &family);
    assert_eq!(
        harness.handler.wake_actor(family.lead),
        sender_actor(family.member, "Member", true)
    );
}

#[test]
fn a_sweep_that_finds_a_person_entry_makes_the_wake_the_persons_and_withdraws_nothing() {
    let family = family();
    for objective in [false, true] {
        let (harness, _wakes) = sleeping_family_harness(&family);
        send_from(&harness, family.lead, family.member, "a directive");
        if objective {
            harness
                .handler
                .queue_objective(family.member, "build it", Actor::User)
                .expect("queued");
        } else {
            queue_answer_for(&harness, family.member);
        }
        let mut marks = RecordingMarks::allowing();

        let end = harness.handler.sweep_before_wake(
            family.member,
            Some(HOLD_REASON.to_owned()),
            &mut marks,
        );

        assert_eq!(
            end,
            SweepEnd::GoOn {
                actor: sender_actor(family.lead, "Lead", false),
                person_joined: true,
            }
        );
        assert_eq!(marks.calls, ["person_entry"]);
        assert_eq!(harness.handler.waiting_count(family.member), 2);
        assert!(withdrawals(&harness).is_empty());
    }
}

#[test]
fn a_sweep_with_no_entry_settles_in_its_step_and_a_later_push_is_not_withdrawn() {
    let family = family();
    let (harness, _wakes) = sleeping_family_harness(&family);
    let mut marks = RecordingMarks::allowing();

    let end = harness
        .handler
        .sweep_before_wake(family.member, None, &mut marks);

    assert_eq!(
        end,
        SweepEnd::Settled {
            reason: NO_ENTRY_REASON.to_owned(),
            row_two_actor: WakeActor::Office,
        }
    );
    assert_eq!(marks.calls, ["settle"]);
    send_from(&harness, family.lead, family.member, "after the sweep");
    assert_eq!(harness.handler.waiting_count(family.member), 1);
    assert!(withdrawals(&harness).is_empty());
}

#[test]
fn a_sweep_under_a_hold_on_the_receiver_withdraws_every_entry_once_with_the_hold_reason() {
    let family = family();
    let (harness, _wakes) = sleeping_family_harness(&family);
    send_from(&harness, family.lead, family.member, "first");
    send_from(&harness, ceo_of(&family), family.member, "second");
    let mut marks = RecordingMarks::allowing();

    let end =
        harness
            .handler
            .sweep_before_wake(family.member, Some(HOLD_REASON.to_owned()), &mut marks);

    assert_eq!(
        end,
        SweepEnd::Settled {
            reason: HOLD_REASON.to_owned(),
            row_two_actor: sender_actor(family.lead, "Lead", false),
        }
    );
    assert_eq!(marks.calls, ["settle"]);
    assert_eq!(withdrawals(&harness).len(), 2);
    assert_eq!(harness.handler.waiting_count(family.member), 0);
}

#[test]
fn a_sweep_under_a_hold_settles_a_scheduled_entry_as_a_failed_wake() {
    let family = family();
    let (harness, outcomes) = with_outcomes(harness_for(
        &family,
        full_names(&family),
        RecordingWriter::new(None),
    ));
    let (harness, _wakes) = with_wakes(harness);
    queue_scheduled_for(&harness, family.member, true);
    let mut marks = RecordingMarks::allowing();

    harness
        .handler
        .sweep_before_wake(family.member, Some(HOLD_REASON.to_owned()), &mut marks);

    assert_eq!(
        outcomes_of(&outcomes),
        [(RUN, ScheduledOutcome::WakeFailed(HOLD_REASON.to_owned()))]
    );
}

#[test]
fn a_sweep_whose_settle_mark_is_denied_removes_nothing_and_goes_on_as_the_persons_wake() {
    let family = family();
    let (harness, _wakes) = sleeping_family_harness(&family);
    send_from(&harness, family.lead, family.member, "first");
    let mut marks = RecordingMarks::refusing();

    let end =
        harness
            .handler
            .sweep_before_wake(family.member, Some(HOLD_REASON.to_owned()), &mut marks);

    assert_eq!(
        end,
        SweepEnd::GoOn {
            actor: sender_actor(family.lead, "Lead", false),
            person_joined: true,
        }
    );
    assert_eq!(harness.handler.waiting_count(family.member), 1);
    assert!(withdrawals(&harness).is_empty());
}

#[test]
fn a_sweep_leaves_an_entry_whose_row_the_store_cannot_remove_and_does_not_count_it() {
    let family = family();
    let (harness, _wakes) = sleeping_family_harness(&family);
    send_from(&harness, family.lead, family.member, "from the lead");
    move_member_under_the_other_lead(&harness, &family);
    harness.kept_store.fail_on("remove");
    let mut marks = RecordingMarks::allowing();

    let end = harness
        .handler
        .sweep_before_wake(family.member, None, &mut marks);

    assert!(matches!(end, SweepEnd::Settled { .. }), "{end:?}");
    assert_eq!(harness.handler.waiting_count(family.member), 1);
    assert!(withdrawals(&harness).is_empty());

    harness.kept_store.stop_failing("remove");
    harness.deliver_all();
    assert_eq!(withdrawals(&harness).len(), 1);
}

#[test]
fn a_settle_leaves_an_entry_whose_row_the_store_cannot_remove_and_the_next_settle_withdraws_it_once()
 {
    let family = family();
    let (harness, _wakes) = sleeping_family_harness(&family);
    send_from(&harness, family.lead, family.member, "from the lead");
    harness.kept_store.fail_on("remove");
    let mut marks = RecordingMarks::allowing();

    let took = harness.handler.settle_wake(
        family.member,
        WAKE_REASON,
        SettleScope::HeldWake,
        &mut marks,
    );

    assert!(took);
    assert_eq!(harness.handler.waiting_count(family.member), 1);
    assert!(withdrawals(&harness).is_empty());

    harness.kept_store.stop_failing("remove");
    for _ in 0..2 {
        let _ = harness.handler.settle_wake(
            family.member,
            WAKE_REASON,
            SettleScope::HeldWake,
            &mut marks,
        );
    }
    assert_eq!(withdrawals(&harness).len(), 1);
    assert_eq!(harness.handler.waiting_count(family.member), 0);
}

#[test]
fn settling_records_each_entry_once_in_the_records_its_kind_names() {
    let family = family();
    let (harness, outcomes) = with_outcomes(harness_for(
        &family,
        full_names(&family),
        RecordingWriter::new(None),
    ));
    let (harness, answers) = with_answers(harness);
    let (harness, _wakes) = with_wakes(harness);
    send_from(&harness, family.lead, family.member, "a directive");
    queue_scheduled_for(&harness, family.member, true);
    queue_answer_for(&harness, family.member);
    queue_report(&harness, &family);
    let mut marks = RecordingMarks::allowing();

    let member_settled = harness.handler.settle_wake(
        family.member,
        WAKE_REASON,
        SettleScope::HeldWake,
        &mut marks,
    );
    let lead_settled =
        harness
            .handler
            .settle_wake(family.lead, WAKE_REASON, SettleScope::HeldWake, &mut marks);

    assert!(member_settled && lead_settled);
    let failure = format!("{WITHDRAWN_PREFIX}{WAKE_REASON}");
    assert_eq!(
        harness
            .journal
            .attempts()
            .into_iter()
            .filter_map(|attempt| attempt.failure.map(|failure| (attempt.sender, failure)))
            .collect::<Vec<_>>(),
        [
            (family.lead, failure.clone()),
            (family.member, failure.clone())
        ]
    );
    let scheduled = harness.journal.scheduled();
    assert_eq!(scheduled.len(), 1);
    assert_eq!(scheduled[0].3, failure);
    assert_eq!(
        outcomes_of(&outcomes),
        [(RUN, ScheduledOutcome::WakeFailed(WAKE_REASON.to_owned()))]
    );
    let answered = RecordingAnswers::withdrawn(&answers);
    assert_eq!(answered.len(), 1);
    assert_eq!(answered[0].1, WAKE_REASON);
    assert_eq!(harness.handler.waiting_count(family.member), 0);
    assert_eq!(harness.handler.waiting_count(family.lead), 0);
}

#[test]
fn a_settle_whose_mark_answers_false_removes_nothing_and_records_nothing() {
    let family = family();
    let (harness, _wakes) = sleeping_family_harness(&family);
    send_from(&harness, family.lead, family.member, "a directive");
    let mut marks = RecordingMarks::refusing();

    let settled = harness.handler.settle_wake(
        family.member,
        WAKE_REASON,
        SettleScope::DirectiveWake,
        &mut marks,
    );

    assert!(!settled);
    assert_eq!(marks.calls, ["settle"]);
    assert_eq!(harness.handler.waiting_count(family.member), 1);
    assert!(withdrawals(&harness).is_empty());
}

#[test]
fn a_directive_wake_step_keeps_a_person_entry_and_a_held_wake_step_withdraws_it() {
    let family = family();
    for objective in [false, true] {
        let (harness, _wakes) = sleeping_family_harness(&family);
        let (harness, answers) = with_answers(harness);
        send_from(&harness, family.lead, family.member, "a directive");
        if objective {
            harness
                .handler
                .queue_objective(family.member, "build it", Actor::User)
                .expect("queued");
        } else {
            queue_answer_for(&harness, family.member);
        }
        let mut directive_marks = RecordingMarks::allowing();

        let kept = harness.handler.settle_wake(
            family.member,
            WAKE_REASON,
            SettleScope::DirectiveWake,
            &mut directive_marks,
        );

        assert!(!kept);
        assert_eq!(directive_marks.calls, ["person_entry"]);
        assert_eq!(harness.handler.waiting_count(family.member), 2);

        let mut held_marks = RecordingMarks::allowing();
        let held = harness.handler.settle_wake(
            family.member,
            WAKE_REASON,
            SettleScope::HeldWake,
            &mut held_marks,
        );

        assert!(held);
        assert_eq!(held_marks.calls, ["settle"]);
        assert_eq!(harness.handler.waiting_count(family.member), 0);
        assert_eq!(
            RecordingAnswers::withdrawn(&answers).len(),
            usize::from(!objective)
        );
    }
}

#[test]
fn an_entry_pushed_after_the_settle_step_is_kept() {
    let family = family();
    let (harness, _wakes) = sleeping_family_harness(&family);
    send_from(&harness, family.lead, family.member, "before");
    let mut marks = RecordingMarks::allowing();
    harness.handler.settle_wake(
        family.member,
        WAKE_REASON,
        SettleScope::DirectiveWake,
        &mut marks,
    );

    send_from(&harness, family.lead, family.member, "after");

    assert_eq!(harness.handler.waiting_count(family.member), 1);
    assert_eq!(withdrawals(&harness).len(), 1);
}

#[test]
fn a_person_withdrawal_racing_the_sweep_or_the_settle_records_each_entry_once() {
    let family = family();
    for settles in [false, true] {
        for _ in 0..RACE_ROUNDS {
            let (harness, _wakes) = sleeping_family_harness(&family);
            send_from(&harness, family.lead, family.member, "one");
            move_member_under_the_other_lead(&harness, &family);
            let entry = harness.handler.queue.entries(family.member)[0].clone();
            let barrier = Barrier::new(2);

            thread::scope(|scope| {
                scope.spawn(|| {
                    barrier.wait();
                    let _ = harness.handler.withdraw_by_person(
                        family.member,
                        entry.entry_id,
                        entry.version,
                    );
                });
                barrier.wait();
                let mut marks = RecordingMarks::allowing();
                if settles {
                    harness.handler.settle_wake(
                        family.member,
                        WAKE_REASON,
                        SettleScope::HeldWake,
                        &mut marks,
                    );
                } else {
                    harness
                        .handler
                        .sweep_before_wake(family.member, None, &mut marks);
                }
            });

            let records = harness.journal.by_person().len() + withdrawals(&harness).len();
            assert_eq!(records, 1);
        }
    }
}

#[test]
fn a_wake_with_no_entry_left_finishes_inside_the_check_and_another_senders_entry_keeps_it() {
    let family = family();
    let (harness, _wakes) = sleeping_family_harness(&family);
    let mut empty = RecordingMarks::allowing();
    assert!(
        !harness
            .handler
            .finish_if_no_entries(family.member, &mut empty)
    );
    assert_eq!(empty.calls, ["finish"]);

    send_from(&harness, family.lead, family.member, "the claiming one");
    send_from(&harness, ceo_of(&family), family.member, "another sender");
    let claiming = harness.handler.queue.entries(family.member)[0].clone();
    harness
        .handler
        .withdraw_by_person(family.member, claiming.entry_id, claiming.version)
        .expect("withdrawn");
    let mut waiting = RecordingMarks::allowing();
    assert!(
        harness
            .handler
            .finish_if_no_entries(family.member, &mut waiting)
    );
    assert_eq!(waiting.calls, Vec::<&str>::new());
}

#[test]
fn an_end_notice_alone_does_not_keep_a_wake_going() {
    let family = family();
    let (harness, _wakes) = sleeping_family_harness(&family);
    let temp = AgentId::from_u128(100);
    assert!(
        harness
            .handler
            .push_end_notice(temp, family.lead, "[ended]")
    );
    let mut marks = RecordingMarks::allowing();

    let waits = harness
        .handler
        .finish_if_no_entries(family.lead, &mut marks);

    assert!(!waits);
    assert_eq!(marks.calls, ["finish"]);
    assert_eq!(harness.handler.waiting_count(family.lead), 1);
}

#[test]
fn a_report_to_an_asleep_parent_through_the_handler_waits_for_the_wake() {
    let family = family();
    let (harness, wakes) = sleeping_family_harness(&family);
    set_receiving(
        &harness,
        Receiving::Wakes {
            going_to_sleep: false,
        },
    );

    queue_report(&harness, &family);

    assert_eq!(wakes.calls().len(), 1);
    assert_eq!(harness.handler.waiting_count(family.lead), 1);
}
