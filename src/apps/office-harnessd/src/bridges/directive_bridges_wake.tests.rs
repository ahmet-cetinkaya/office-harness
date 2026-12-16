// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the target bridge answers for a receiver that is asleep, going to
//! sleep, or being woken (0059/FR-001, FR-003).

use std::sync::atomic::AtomicBool;

use agent_application::common::interfaces::SleepGate;
use hierarchy_application::common::ports::{Readiness, WakeStage as QueueWakeStage};

use super::tests::{OneAgent, agent_with_status, locked, target_bridge};
use super::*;
use crate::bridges::{Claim, IdleSleepGate, StoppingFlag, WakeCause};
use crate::config::Config;

const NO_SESSION_REASON: &str = "the agent's command does not support continuing a session";

/// Answers one reason for every receiver, or none.
struct Continues(Option<ContinueRefusal>);

impl ContinueCheck for Continues {
    fn can_continue_last(
        &self,
        _agent_id: AgentId,
        _going_to_sleep: bool,
    ) -> Result<(), ContinueRefusal> {
        self.0.clone().map_or(Ok(()), Err)
    }
}

/// Records whether the check was asked for a receiver that is going to sleep.
#[derive(Default)]
struct AskedWhileGoingToSleep(Mutex<Vec<bool>>);

impl ContinueCheck for AskedWhileGoingToSleep {
    fn can_continue_last(
        &self,
        _agent_id: AgentId,
        going_to_sleep: bool,
    ) -> Result<(), ContinueRefusal> {
        locked(&self.0).push(going_to_sleep);
        Ok(())
    }
}

fn bridge_of(status: AgentStatus) -> (DirectiveTargetBridge, AgentId) {
    let agent_id = AgentId::generate();
    let store = Arc::new(OneAgent(agent_with_status(agent_id, "Ana", status)));
    (target_bridge(store), agent_id)
}

fn book() -> (WakeBook, tempfile::TempDir) {
    let folder = tempfile::tempdir().expect("folder");
    let config = Config {
        data_folder: folder.path().join("office"),
    };
    let log = crate::bootstrap::open_log(&config).expect("log");
    let book = WakeBook::new(log, StoppingFlag::new(AtomicBool::new(false)));
    (book, folder)
}

#[test]
fn an_asleep_receiver_that_can_continue_takes_the_entry_after_a_wake() {
    let (bridge, agent_id) = bridge_of(AgentStatus::Asleep);
    let bridge = bridge.with_continuation(Arc::new(Continues(None)));

    assert_eq!(
        bridge.receiving(agent_id),
        Ok(Receiving::Wakes {
            going_to_sleep: false
        })
    );
}

#[test]
fn an_asleep_receiver_that_cannot_continue_is_refused_with_the_reason() {
    let (bridge, agent_id) = bridge_of(AgentStatus::Asleep);
    let bridge = bridge.with_continuation(Arc::new(Continues(Some(ContinueRefusal::Reason(
        NO_SESSION_REASON.to_owned(),
    )))));

    assert_eq!(
        bridge.receiving(agent_id),
        Ok(Receiving::CannotContinue {
            reason: NO_SESSION_REASON.to_owned()
        })
    );
}

#[test]
fn a_receiver_going_to_sleep_is_checked_as_going_to_sleep_although_its_status_reads_waiting() {
    let gate = IdleSleepGate::default();
    let (bridge, agent_id) = bridge_of(AgentStatus::WaitingForInput);
    let asked = Arc::new(AskedWhileGoingToSleep::default());
    let bridge = bridge
        .with_sleeping(gate.sleeping())
        .with_continuation(Arc::clone(&asked) as Arc<dyn ContinueCheck>);
    assert_eq!(bridge.receiving(agent_id), Ok(Receiving::Runs));

    gate.begin(agent_id);

    assert_eq!(
        bridge.receiving(agent_id),
        Ok(Receiving::Wakes {
            going_to_sleep: true
        })
    );
    assert_eq!(*locked(&asked.0), [true]);
}

#[test]
fn a_receiver_stored_asleep_while_its_sleep_mark_is_set_is_checked_as_going_to_sleep() {
    let gate = IdleSleepGate::default();
    let (bridge, agent_id) = bridge_of(AgentStatus::Asleep);
    let asked = Arc::new(AskedWhileGoingToSleep::default());
    let bridge = bridge
        .with_sleeping(gate.sleeping())
        .with_continuation(Arc::clone(&asked) as Arc<dyn ContinueCheck>);
    gate.begin(agent_id);

    assert_eq!(
        bridge.receiving(agent_id),
        Ok(Receiving::Wakes {
            going_to_sleep: true
        })
    );
    assert_eq!(*locked(&asked.0), [true]);
}

#[test]
fn a_check_that_cannot_read_the_store_is_a_storage_failure_not_a_refusal() {
    let (bridge, agent_id) = bridge_of(AgentStatus::Asleep);
    let bridge = bridge.with_continuation(Arc::new(Continues(Some(ContinueRefusal::Unreadable(
        "the store is down".to_owned(),
    )))));

    assert_eq!(
        bridge.receiving(agent_id),
        Err("the store is down".to_owned())
    );
}

#[test]
fn a_running_receiver_runs_and_asks_nothing() {
    let asked = Arc::new(AskedWhileGoingToSleep::default());
    for status in [
        AgentStatus::Starting,
        AgentStatus::Working,
        AgentStatus::WaitingForInput,
    ] {
        let (bridge, agent_id) = bridge_of(status);
        let bridge = bridge.with_continuation(Arc::clone(&asked) as Arc<dyn ContinueCheck>);
        assert_eq!(bridge.receiving(agent_id), Ok(Receiving::Runs), "{status}");
    }
    assert!(locked(&asked.0).is_empty());
}

#[test]
fn a_stopped_exited_failed_interrupted_or_missing_receiver_is_not_running() {
    for status in [
        AgentStatus::Stopped,
        AgentStatus::Exited,
        AgentStatus::Failed,
        AgentStatus::Interrupted,
    ] {
        let (bridge, agent_id) = bridge_of(status);
        let bridge = bridge.with_continuation(Arc::new(Continues(None)));
        assert_eq!(
            bridge.receiving(agent_id),
            Ok(Receiving::NotRunning),
            "{status}"
        );
    }
    let (bridge, _) = bridge_of(AgentStatus::Asleep);
    let bridge = bridge.with_continuation(Arc::new(Continues(None)));
    assert_eq!(
        bridge.receiving(AgentId::generate()),
        Ok(Receiving::NotRunning)
    );
}

#[test]
fn a_host_that_wakes_nothing_refuses_an_asleep_receiver_as_before() {
    let (bridge, agent_id) = bridge_of(AgentStatus::Asleep);

    assert_eq!(bridge.receiving(agent_id), Ok(Receiving::NotRunning));
}

#[test]
fn an_asleep_receiver_with_no_wake_keeps_its_entries_and_counts_on() {
    let (bridge, agent_id) = bridge_of(AgentStatus::Asleep);

    let cause = bridge.wait_cause(agent_id, false).expect("cause");

    assert_eq!(
        cause,
        WaitCause::NotRunning {
            status_word: "asleep".to_owned(),
            drains: false
        }
    );
    assert_eq!(cause.readiness(), Readiness::Busy);
    assert_eq!(bridge.counts_on(agent_id), Ok(true));
    assert_eq!(bridge.runs(agent_id), Ok(false));
}

#[test]
fn a_stopped_receiver_does_not_count_on() {
    let (bridge, agent_id) = bridge_of(AgentStatus::Stopped);

    assert_eq!(bridge.counts_on(agent_id), Ok(false));
}

#[tokio::test]
async fn a_wake_in_the_book_holds_the_queue_whatever_the_status_reads() {
    let (book, _folder) = book();
    for status in [
        AgentStatus::Asleep,
        AgentStatus::Exited,
        AgentStatus::Working,
    ] {
        let (bridge, agent_id) = bridge_of(status);
        let bridge = bridge.with_wake_book(book.clone());
        let claim = book.claim(agent_id, WakeCause::Person).await;
        let Claim::Started(ticket) = claim else {
            panic!("no wake was running");
        };

        let cause = bridge.wait_cause(agent_id, false).expect("cause");

        assert_eq!(
            cause,
            WaitCause::BeingWoken(QueueWakeStage::Waking),
            "{status}"
        );
        assert_eq!(cause.readiness(), Readiness::Busy);
        book.set_stage(&ticket, WakeStage::Checking);
        assert_eq!(
            bridge.wait_cause(agent_id, true),
            Ok(WaitCause::BeingWoken(QueueWakeStage::Checking))
        );
        ticket.finish(None);
        assert_ne!(
            bridge.wait_cause(agent_id, false).map(|cause| cause.code()),
            Ok("being_woken")
        );
    }
}

#[test]
fn a_receiver_going_to_sleep_is_being_woken_in_the_stage_going_to_sleep() {
    let gate = IdleSleepGate::default();
    let (bridge, agent_id) = bridge_of(AgentStatus::WaitingForInput);
    let bridge = bridge.with_sleeping(gate.sleeping());
    gate.begin(agent_id);

    let cause = bridge.wait_cause(agent_id, false).expect("cause");

    assert_eq!(cause, WaitCause::BeingWoken(QueueWakeStage::GoingToSleep));
    assert_eq!(cause.readiness(), Readiness::Busy);
}
