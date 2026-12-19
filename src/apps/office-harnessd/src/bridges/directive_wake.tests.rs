// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{AgentId, ScheduleId};

use super::*;
use crate::bridges::WakeBook;

fn sender(is_report: bool) -> WakeActor {
    WakeActor::Sender {
        id: AgentId::from_u128(1),
        name: "Lead".to_owned(),
        is_report,
    }
}

#[test]
fn a_start_names_the_sender_of_a_directive_or_a_report() {
    assert_eq!(start_detail(&sender(false)), "a directive from Lead");
    assert_eq!(start_detail(&sender(true)), "a report from Lead");
}

#[test]
fn a_start_for_a_schedule_or_no_entry_has_its_own_words() {
    let schedule = WakeActor::Schedule(ScheduleId::from_u128(2));
    assert_eq!(start_detail(&schedule), "a scheduled directive");
    assert_eq!(start_detail(&WakeActor::Office), "a wake on directive");
    assert_eq!(start_detail(&WakeActor::Person), "a wake on directive");
}

#[test]
fn the_actor_of_the_start_is_the_one_the_queue_picked() {
    assert_eq!(
        start_actor(&sender(false)),
        Actor::Agent(AgentId::from_u128(1))
    );
    let schedule = ScheduleId::from_u128(2);
    assert_eq!(
        start_actor(&WakeActor::Schedule(schedule)),
        Actor::Schedule(schedule)
    );
    assert_eq!(start_actor(&WakeActor::Person), Actor::User);
    assert_eq!(start_actor(&WakeActor::Office), Actor::Office);
}

#[test]
fn only_a_wake_on_directive_has_a_person_join_to_record() {
    let directive = WakeCause::Directive {
        sender: AgentId::from_u128(1),
        sender_name: "Lead".to_owned(),
    };
    let report = WakeCause::Report {
        sender: AgentId::from_u128(1),
        sender_name: "Lead".to_owned(),
    };
    assert_eq!(
        join_detail(&directive).as_deref(),
        Some("joined the wake of a directive from Lead")
    );
    assert_eq!(
        join_detail(&report).as_deref(),
        Some("joined the wake of a report from Lead")
    );
    assert_eq!(join_detail(&WakeCause::Person), None);
    assert_eq!(join_detail(&WakeCause::Answer), None);
    assert_eq!(
        join_detail(&WakeCause::Schedule(ScheduleId::from_u128(2))),
        None
    );
}

#[test]
fn the_settle_scope_of_the_host_maps_to_the_scope_of_the_queue() {
    assert_eq!(
        queue_scope(SettleScope::DirectiveWake),
        QueueSettleScope::DirectiveWake
    );
    assert_eq!(
        queue_scope(SettleScope::HeldWake),
        QueueSettleScope::HeldWake
    );
}

mod refused_starts {
    use std::sync::atomic::AtomicBool;

    use super::*;
    use crate::bridges::{StoppingFlag, WakeBook};
    use crate::config::Config;

    const NOT_CONTINUABLE: &str = "the session never started";

    /// A refused start for one agent, with the ticket of a wake of a test book.
    async fn refused(code: ErrorCode, reason: &str) -> (RefusedWake, tempfile::TempDir) {
        let folder = tempfile::tempdir().expect("folder");
        let config = Config {
            data_folder: folder.path().join("office"),
        };
        let log = crate::bootstrap::open_log(&config).expect("log");
        let book = WakeBook::new(log, StoppingFlag::new(AtomicBool::new(false)));
        let Claim::Started(ticket) = book.claim(AgentId::from_u128(1), WakeCause::Person).await
        else {
            panic!("no wake was running");
        };
        let refused = RefusedWake {
            code,
            reason: reason.to_owned(),
            ticket,
        };
        (refused, folder)
    }

    #[tokio::test]
    async fn a_stopping_server_only_ends_the_wake() {
        let (refused, _folder) = refused(ErrorCode::Stopping, "the server is stopping").await;

        assert_eq!(refused_start(&refused, true, true), RefusedStart::Stopping);
        assert_eq!(refused_start(&refused, false, true), RefusedStart::Stopping);
    }

    #[tokio::test]
    async fn an_agent_that_is_no_longer_asleep_ends_the_wake_with_no_longer_asleep() {
        let (refused, _folder) =
            refused(ErrorCode::Conflict, "the agent is no longer asleep").await;

        assert_eq!(
            refused_start(&refused, false, true),
            RefusedStart::NoLongerAsleep
        );
    }

    #[tokio::test]
    async fn an_ending_temp_ends_the_wake_with_no_longer_asleep_although_it_is_asleep() {
        let (refused, _folder) = refused(ErrorCode::Conflict, ENDING_MESSAGE).await;

        assert_eq!(
            refused_start(&refused, true, true),
            RefusedStart::NoLongerAsleep
        );
        assert_eq!(
            refused_start(&refused, true, false),
            RefusedStart::NoLongerAsleep
        );
    }

    #[tokio::test]
    async fn a_conflict_of_the_continue_only_start_while_asleep_is_a_refused_continue() {
        let (refused, _folder) = refused(ErrorCode::Conflict, NOT_CONTINUABLE).await;

        assert_eq!(
            refused_start(&refused, true, true),
            RefusedStart::ContinueRefused
        );
    }

    #[tokio::test]
    async fn any_other_refusal_while_asleep_is_a_session_that_did_not_start() {
        let (refused_conflict, _folder) = refused(ErrorCode::Conflict, NOT_CONTINUABLE).await;
        assert_eq!(
            refused_start(&refused_conflict, true, false),
            RefusedStart::DidNotStart
        );
        for code in [ErrorCode::Internal, ErrorCode::NotFound, ErrorCode::Refused] {
            let (refused, _folder) = refused(code, "the launch failed").await;
            assert_eq!(
                refused_start(&refused, true, true),
                RefusedStart::DidNotStart,
                "{code:?}"
            );
        }
    }
}

async fn step_marks_of(cause: WakeCause, person_joins: bool) -> (WakeBook, StepMarks) {
    let folder = tempfile::tempdir().expect("folder");
    let config = crate::config::Config {
        data_folder: folder.path().join("office"),
    };
    let log = crate::bootstrap::open_log(&config).expect("log");
    let book = WakeBook::new(log, Arc::new(std::sync::atomic::AtomicBool::new(false)));
    let agent_id = AgentId::from_u128(3);
    let Claim::Started(ticket) = book.claim(agent_id, cause).await else {
        panic!("the first claim starts the wake");
    };
    if person_joins {
        book.claim_for_person(agent_id, WakeCause::Person).await;
    }
    (book, StepMarks::owning(ticket, SettleKind::BeginSettle))
}

fn directive_cause() -> WakeCause {
    WakeCause::Directive {
        sender: AgentId::from_u128(1),
        sender_name: "Lead".to_owned(),
    }
}

#[tokio::test]
async fn a_wake_on_directive_with_no_entry_left_finishes() {
    let (_book, mut marks) = step_marks_of(directive_cause(), false).await;

    marks.finish();

    assert!(marks.into_ticket().is_none(), "the wake ended");
}

#[tokio::test]
async fn a_wake_on_directive_that_the_person_joined_is_kept_when_no_entry_is_left() {
    let (_book, mut marks) = step_marks_of(directive_cause(), true).await;

    marks.finish();

    assert!(
        marks.into_ticket().is_some(),
        "the press asked for this wake, so it goes on"
    );
}

#[tokio::test]
async fn a_wake_that_began_as_the_persons_finishes_when_no_entry_is_left() {
    let (_book, mut marks) = step_marks_of(WakeCause::Person, false).await;

    marks.finish();

    assert!(
        marks.into_ticket().is_none(),
        "an answer wake with no answer ends"
    );
}
