// SPDX-License-Identifier: AGPL-3.0-or-later

//! An entry for a receiver that is asleep or going to sleep (0059/FR-001 to
//! FR-003): what is accepted, what is refused, when the wake is asked, and
//! what waits while the receiver is woken.

use std::sync::OnceLock;
use std::sync::mpsc;
use std::thread;

use hierarchy_domain::{HoldScope, RateLimits};

use super::hold_guard::{guarded, guarded_with};
use super::task_directives::{named, send_task, with_registry};
use super::withdraw_by_person::RUN;
use super::*;
use crate::common::ports::{EntryWakeCause, ReceiverWakes, Receiving, WakeStage};

const CONTINUE_REASON: &str = "the agent's command does not support continuing a session";
const WAKE_PROBE_WAIT: Duration = Duration::from_secs(2);
const ASLEEP_STATUS_WORD: &str = "asleep";

/// Keeps every wake that the handler asked for, in call order.
#[derive(Default)]
pub(super) struct RecordingWakes {
    calls: Mutex<Vec<(AgentId, EntryWakeCause)>>,
}

impl RecordingWakes {
    pub(super) fn calls(&self) -> Vec<(AgentId, EntryWakeCause)> {
        locked(&self.calls).clone()
    }
}

impl ReceiverWakes for RecordingWakes {
    fn wake_for(&self, receiver: AgentId, cause: EntryWakeCause) {
        locked(&self.calls).push((receiver, cause));
    }
}

/// Reads the queue from another thread while `wake_for` runs, so a wake that
/// is asked inside the queue lock shows as an unanswered read.
#[derive(Default)]
struct ProbingWakes {
    handler: OnceLock<Arc<SendDirectiveHandler>>,
    waiting: Mutex<Vec<Option<usize>>>,
}

impl ReceiverWakes for ProbingWakes {
    fn wake_for(&self, receiver: AgentId, _cause: EntryWakeCause) {
        let handler = Arc::clone(self.handler.get().expect("the probe knows the handler"));
        let (answer_to, answer) = mpsc::channel();
        thread::spawn(move || {
            let _ = answer_to.send(handler.waiting_count(receiver));
        });
        locked(&self.waiting).push(answer.recv_timeout(WAKE_PROBE_WAIT).ok());
    }
}

pub(super) fn set_receiving(harness: &Harness, receiving: Receiving) {
    *locked(&harness.targets.receiving) = Some(receiving);
}

pub(super) fn set_cause(harness: &Harness, cause: WaitCause) {
    *locked(&harness.targets.cause) = Some(cause);
}

/// The cause of an asleep target that no wake covers.
fn asleep_without_wake() -> WaitCause {
    WaitCause::NotRunning {
        status_word: ASLEEP_STATUS_WORD.to_owned(),
        drains: false,
    }
}

/// A harness whose receivers are asleep and can continue their session, with
/// the wakes it asks for recorded.
pub(super) fn sleeping_harness(family: &Family) -> (Harness, Arc<RecordingWakes>) {
    with_wakes(named_harness(family))
}

pub(super) fn with_wakes(mut harness: Harness) -> (Harness, Arc<RecordingWakes>) {
    let wakes = Arc::new(RecordingWakes::default());
    harness.handler = harness.handler.with_receiver_wakes(wakes.clone());
    set_receiving(
        &harness,
        Receiving::Wakes {
            going_to_sleep: false,
        },
    );
    (harness, wakes)
}

pub(super) fn report_for_wake(family: &Family) -> ParentReport {
    ParentReport {
        arrival: Arrival::AfterWake,
        ..parent_report(family)
    }
}

fn waiting_ids(harness: &Harness, target: AgentId) -> Vec<EntryId> {
    harness
        .handler
        .queue
        .entries(target)
        .iter()
        .map(|entry| entry.entry_id)
        .collect()
}

fn scheduled_for(family: &Family) -> ScheduledDirective {
    ScheduledDirective {
        schedule: ScheduleId::from_u128(9),
        schedule_name: "Nightly".to_owned(),
        target: family.member,
        text: "nightly check".to_owned(),
        run_id: RUN,
    }
}

#[test]
fn the_wake_is_asked_once_after_the_queue_lock_is_released() {
    let family = family();
    let mut harness = named_harness(&family);
    let probe = Arc::new(ProbingWakes::default());
    harness.handler = harness.handler.with_receiver_wakes(probe.clone());
    set_receiving(
        &harness,
        Receiving::Wakes {
            going_to_sleep: false,
        },
    );
    let handler = Arc::new(harness.handler);
    assert!(probe.handler.set(Arc::clone(&handler)).is_ok());

    let outcome = handler.handle(family.lead, family.member, "please deploy");

    assert_eq!(
        outcome,
        Ok(DirectiveOutcome::WaitingForWake { position: 1 })
    );
    assert_eq!(*locked(&probe.waiting), [Some(1)]);
}

#[test]
fn an_asleep_target_takes_a_directive_a_task_directive_and_a_report_and_types_nothing() {
    let family = family();
    let (harness, _registry) = with_registry(named_harness(&family));
    let (harness, wakes) = with_wakes(harness);

    let directive = harness
        .handler
        .handle(family.lead, family.member, "please deploy");
    let task = send_task(&harness, &family, &named("fix login")).expect("accepted");
    let report = harness
        .handler
        .send_report(&report_for_wake(&family), &family.rows);

    assert_eq!(
        directive,
        Ok(DirectiveOutcome::WaitingForWake { position: 1 })
    );
    assert_eq!(
        task.outcome,
        DirectiveOutcome::WaitingForWake { position: 2 }
    );
    assert_eq!(report, Ok(DirectiveOutcome::WaitingForWake { position: 1 }));
    let member_ids = waiting_ids(&harness, family.member);
    let lead_ids = waiting_ids(&harness, family.lead);
    assert_eq!(
        wakes.calls(),
        [
            (
                family.member,
                EntryWakeCause::Directive {
                    sender: family.lead,
                    entry: member_ids[0],
                }
            ),
            (
                family.member,
                EntryWakeCause::Directive {
                    sender: family.lead,
                    entry: member_ids[1],
                }
            ),
            (
                family.lead,
                EntryWakeCause::Report {
                    sender: family.member,
                    entry: lead_ids[0],
                }
            ),
        ]
    );
    assert!(harness.writer.lines().is_empty());
}

#[test]
fn a_going_to_sleep_target_with_a_clear_screen_is_not_typed_into() {
    let family = family();
    let (harness, wakes) = sleeping_harness(&family);
    set_receiving(
        &harness,
        Receiving::Wakes {
            going_to_sleep: true,
        },
    );
    harness.set_readiness(Readiness::Ready);

    let outcome = harness
        .handler
        .handle(family.lead, family.member, "please deploy");

    assert_eq!(
        outcome,
        Ok(DirectiveOutcome::WaitingForWake { position: 1 })
    );
    assert!(harness.writer.lines().is_empty());
    assert_eq!(harness.handler.waiting_count(family.member), 1);
    assert_eq!(wakes.calls().len(), 1);
}

#[test]
fn a_push_that_finds_the_target_asleep_afterwards_asks_the_wake() {
    let family = family();
    let (harness, wakes) = with_wakes(named_harness(&family));
    set_receiving(&harness, Receiving::Runs);
    harness.set_readiness(Readiness::Busy);
    *locked(&harness.targets.asleep) = Some(family.member);

    let outcome = harness
        .handler
        .handle(family.lead, family.member, "please deploy");

    assert_eq!(
        outcome,
        Ok(DirectiveOutcome::WaitingForWake { position: 1 })
    );
    let ids = waiting_ids(&harness, family.member);
    assert_eq!(
        wakes.calls(),
        [(
            family.member,
            EntryWakeCause::Directive {
                sender: family.lead,
                entry: ids[0],
            }
        )]
    );
}

#[test]
fn a_target_that_runs_waits_with_no_wake() {
    let family = family();
    let (harness, wakes) = with_wakes(named_harness(&family));
    set_receiving(&harness, Receiving::Runs);
    harness.set_readiness(Readiness::Busy);

    let outcome = harness
        .handler
        .handle(family.lead, family.member, "please deploy");

    assert_eq!(outcome, Ok(DirectiveOutcome::Waiting { position: 1 }));
    assert_eq!(wakes.calls(), Vec::new());
}

#[test]
fn a_scheduled_directive_with_a_claim_on_the_wake_is_pushed_untyped_and_asks_no_wake() {
    let family = family();
    let (harness, wakes) = sleeping_harness(&family);
    harness.set_readiness(Readiness::Ready);

    let queued = harness
        .handler
        .queue_scheduled(&scheduled_for(&family), true);

    assert_eq!(
        queued,
        Ok(ScheduledQueue::Outcome(DirectiveOutcome::WaitingForWake {
            position: 1
        }))
    );
    assert_eq!(harness.handler.waiting_count(family.member), 1);
    assert!(harness.writer.lines().is_empty());
    assert_eq!(wakes.calls(), Vec::new());
}

#[test]
fn a_scheduled_directive_with_no_claim_on_the_wake_pushes_nothing() {
    let family = family();
    let (harness, wakes) = sleeping_harness(&family);

    let queued = harness
        .handler
        .queue_scheduled(&scheduled_for(&family), false);

    assert_eq!(queued, Ok(ScheduledQueue::Asleep));
    assert_eq!(harness.handler.waiting_count(family.member), 0);
    assert_eq!(wakes.calls(), Vec::new());
    assert_eq!(harness.journal.scheduled(), Vec::new());
}

#[test]
fn a_scheduled_push_that_finds_the_target_asleep_afterwards_waits_for_the_wake() {
    let family = family();
    let (harness, wakes) = sleeping_harness(&family);
    set_receiving(&harness, Receiving::Runs);
    harness.set_readiness(Readiness::Busy);
    *locked(&harness.targets.asleep) = Some(family.member);

    let queued = harness
        .handler
        .queue_scheduled(&scheduled_for(&family), false);

    assert_eq!(
        queued,
        Ok(ScheduledQueue::Outcome(DirectiveOutcome::WaitingForWake {
            position: 1
        }))
    );
    assert_eq!(wakes.calls(), Vec::new());
}

#[test]
fn a_receiver_whose_session_cannot_be_continued_refuses_and_records_the_refusal() {
    let family = family();
    let (harness, wakes) = sleeping_harness(&family);
    set_receiving(
        &harness,
        Receiving::CannotContinue {
            reason: CONTINUE_REASON.to_owned(),
        },
    );

    let directive = harness
        .handler
        .handle(family.lead, family.member, "please deploy");
    let scheduled = harness
        .handler
        .queue_scheduled(&scheduled_for(&family), false);

    let refusal = || {
        HierarchyApplicationError::Invalid(HierarchyError::AsleepCannotContinue {
            name: "Member".to_owned(),
            reason: CONTINUE_REASON.to_owned(),
        })
    };
    assert_eq!(directive, Err(refusal()));
    assert_eq!(scheduled, Err(refusal()));
    assert_eq!(
        harness.failures(),
        [format!(
            "invalid: the agent is asleep and its session cannot be continued: Member ({CONTINUE_REASON})"
        )]
    );
    assert_eq!(harness.handler.waiting_count(family.member), 0);
    assert_eq!(wakes.calls(), Vec::new());
}

#[test]
fn a_scheduled_run_that_joined_the_wake_of_a_receiver_that_cannot_continue_goes_into_its_queue() {
    let family = family();
    let (harness, wakes) = sleeping_harness(&family);
    set_receiving(
        &harness,
        Receiving::CannotContinue {
            reason: CONTINUE_REASON.to_owned(),
        },
    );

    let queued = harness
        .handler
        .queue_scheduled(&scheduled_for(&family), true);

    assert_eq!(
        queued,
        Ok(ScheduledQueue::Outcome(DirectiveOutcome::WaitingForWake {
            position: 1
        }))
    );
    assert_eq!(harness.handler.waiting_count(family.member), 1);
    assert_eq!(wakes.calls(), Vec::new());
}

#[test]
fn a_receiver_that_is_not_running_is_refused_as_not_running_with_no_wake() {
    let family = family();
    let (harness, wakes) = sleeping_harness(&family);
    set_receiving(&harness, Receiving::NotRunning);

    let directive = harness
        .handler
        .handle(family.lead, family.member, "please deploy");
    let scheduled = harness
        .handler
        .queue_scheduled(&scheduled_for(&family), true);

    let refusal = || {
        HierarchyApplicationError::Invalid(HierarchyError::NotRunning {
            name: "Member".to_owned(),
        })
    };
    assert_eq!(directive, Err(refusal()));
    assert_eq!(scheduled, Err(refusal()));
    assert_eq!(harness.handler.waiting_count(family.member), 0);
    assert_eq!(wakes.calls(), Vec::new());
}

/// A target whose store cannot be read.
struct Unreadable;
impl DirectiveTarget for Unreadable {
    fn is_running(&self, _agent_id: AgentId) -> Result<bool, String> {
        Err("the store is down".to_owned())
    }
    fn is_asleep(&self, _agent_id: AgentId) -> bool {
        false
    }
    fn receiving(&self, _agent_id: AgentId) -> Result<Receiving, String> {
        Err("the store is down".to_owned())
    }
    fn name_of(&self, _agent_id: AgentId) -> Option<String> {
        None
    }
    fn wait_cause(&self, _agent_id: AgentId, _for_task: bool) -> Result<WaitCause, String> {
        Err("the store is down".to_owned())
    }
}

#[test]
fn a_receiving_that_cannot_be_read_is_a_storage_failure() {
    let family = family();
    let error = arrival_at(&Unreadable, family.member).expect_err("unreadable");

    assert_eq!(
        error,
        HierarchyApplicationError::Storage("the store is down".to_owned())
    );
}

#[test]
fn a_full_queue_a_broken_text_a_hold_and_a_rate_limit_refuse_before_any_wake() {
    let family = family();
    let limits = RateLimits {
        directive: 1,
        directive_target: 1,
        ..RateLimits::default()
    };
    let limited = guarded_with(&family, ToggledTargets::all_running(), limits);
    let (limited_harness, limited_wakes) = with_wakes(limited.harness);
    limited_harness
        .handler
        .handle(family.lead, family.member, "first")
        .expect("the one slot");
    let rate_limited = limited_harness
        .handler
        .handle(family.lead, family.member, "second");
    assert!(matches!(
        rate_limited,
        Err(HierarchyApplicationError::Refused(_))
    ));
    assert_eq!(limited_wakes.calls().len(), 1);

    let held = guarded(&family, ToggledTargets::all_running());
    held.service.set_hold(HoldScope::Office).expect("hold");
    let (held_harness, held_wakes) = with_wakes(held.harness);
    let refused = held_harness
        .handler
        .handle(family.lead, family.member, "held");
    let broken = held_harness
        .handler
        .handle(family.lead, family.member, "  ");
    assert!(matches!(
        refused,
        Err(HierarchyApplicationError::Refused(_))
    ));
    assert!(matches!(
        broken,
        Err(HierarchyApplicationError::Invalid(
            HierarchyError::Empty { .. }
        ))
    ));
    assert_eq!(held_wakes.calls(), Vec::new());

    let (full_harness, full_wakes) = sleeping_harness(&family);
    for number in 0..QUEUE_LIMIT {
        full_harness
            .handler
            .handle(family.lead, family.member, &format!("task {number}"))
            .expect("room");
    }
    let full = full_harness
        .handler
        .handle(family.lead, family.member, "one more");
    assert!(matches!(full, Err(HierarchyApplicationError::Refused(_))));
    assert_eq!(full_wakes.calls().len(), QUEUE_LIMIT);
}

#[test]
fn while_the_agent_is_being_woken_nothing_is_claimed_whatever_the_stored_status() {
    let family = family();
    for stage in [
        WakeStage::GoingToSleep,
        WakeStage::Waking,
        WakeStage::Checking,
    ] {
        let (harness, _wakes) = sleeping_harness(&family);
        harness
            .handler
            .handle(family.lead, family.member, "please deploy")
            .expect("accepted");
        set_cause(&harness, WaitCause::BeingWoken(stage));
        // The stored status may already read exited: the cause still comes
        // first, so the queue is neither typed nor drained.
        harness.set_readiness(Readiness::Gone);

        harness.deliver_all();

        assert!(harness.writer.lines().is_empty());
        assert_eq!(harness.handler.waiting_count(family.member), 1);
        assert_eq!(harness.failures(), Vec::<String>::new());
    }
}

#[test]
fn an_asleep_target_with_no_wake_keeps_its_entries_until_ten_minutes_after_the_accept() {
    let family = family();
    let (harness, _wakes) = sleeping_harness(&family);
    harness
        .handler
        .handle(family.lead, family.member, "please deploy")
        .expect("accepted");
    set_cause(&harness, asleep_without_wake());
    *locked(&harness.targets.asleep) = Some(family.member);

    harness
        .clock
        .advance(WAIT_LIMIT.saturating_sub(Duration::from_secs(1)));
    harness.handler.deliver_waiting();
    assert_eq!(harness.handler.waiting_count(family.member), 1);
    assert_eq!(harness.failures(), Vec::<String>::new());

    harness.clock.advance(Duration::from_secs(1));
    harness.handler.deliver_waiting();
    assert_eq!(harness.handler.waiting_count(family.member), 0);
    assert_eq!(
        harness.failures(),
        ["withdrawn before typing: not typed within 10 minutes"]
    );
}

#[test]
fn the_wait_reasons_of_the_head_follow_the_wake_and_come_back_after_it() {
    let family = family();
    let (harness, _wakes) = sleeping_harness(&family);
    harness
        .handler
        .handle(family.lead, family.member, "please deploy")
        .expect("accepted");
    harness.set_readiness(Readiness::Busy);
    let head_reason = |harness: &Harness| {
        harness
            .handler
            .waiting_list(family.member)
            .expect("list")
            .entries[0]
            .reason
            .clone()
    };

    set_cause(&harness, WaitCause::BeingWoken(WakeStage::Checking));
    assert_eq!(
        head_reason(&harness),
        ListedReason::Cause(WaitCause::BeingWoken(WakeStage::Checking))
    );

    *locked(&harness.targets.cause) = None;
    assert_eq!(
        head_reason(&harness),
        ListedReason::Cause(WaitCause::WorkingOnTurn)
    );
}

#[test]
fn a_kept_entry_of_an_asleep_target_counts_on_while_a_stopped_target_stays_paused() {
    let family = family();
    for (is_asleep, count_runs) in [(true, true), (false, false)] {
        let (harness, _wakes) = sleeping_harness(&family);
        harness.set_readiness(Readiness::Busy);
        *locked(&harness.targets.runs) = Some(false);
        if is_asleep {
            *locked(&harness.targets.asleep) = Some(family.member);
        }
        let entry = WaitingDirective::for_test(
            Sender::Agent(family.lead),
            family.member,
            "kept",
            Timestamp::from_unix_millis(0),
            Origin::Directive,
        );
        harness.handler.restore(
            vec![KeptRow {
                entry,
                typing_begun: false,
                counted: Duration::ZERO,
                kept_since: None,
            }],
            harness.clock.wall_now(),
            &[],
        );

        harness.handler.deliver_waiting();

        let counting = harness.handler.queue.entries(family.member)[0]
            .count_from
            .is_some();
        assert_eq!(counting, count_runs);
    }
}

#[test]
fn an_answer_waits_for_the_wake_while_one_runs_or_the_agent_is_asleep_and_a_directive_never_does() {
    let family = family();
    let (harness, _wakes) = sleeping_harness(&family);
    harness
        .handler
        .handle(family.lead, family.member, "please deploy")
        .expect("accepted");
    harness
        .handler
        .queue_answer(family.member, "use option B", AnswerEntry::for_test())
        .expect("answer accepted");
    harness.set_readiness(Readiness::Busy);
    let waits_for_wake = |harness: &Harness| -> Vec<bool> {
        harness
            .handler
            .waiting_list(family.member)
            .expect("list")
            .entries
            .iter()
            .map(|entry| entry.waits_for_wake)
            .collect()
    };

    set_cause(&harness, WaitCause::BeingWoken(WakeStage::Waking));
    assert_eq!(waits_for_wake(&harness), [false, true]);

    set_cause(&harness, WaitCause::WorkingOnTurn);
    assert_eq!(waits_for_wake(&harness), [false, false]);

    // Asleep, and no wake claimed yet: the answer still waits for one.
    *locked(&harness.targets.asleep) = Some(family.member);
    assert_eq!(waits_for_wake(&harness), [false, true]);
}
