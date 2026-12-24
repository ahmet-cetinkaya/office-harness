// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use kernel::{AgentId, Timestamp};
use notification_domain::{AnswerState, AttentionEvent, AttentionKind, ItemReport, NotificationId};

use super::*;
use crate::common::errors::NotificationApplicationError;
use crate::test_support::{MemoryNeedsYou, NoNames};

fn service() -> NeedsYouService {
    NeedsYouService::new(Arc::new(MemoryNeedsYou::default()), Arc::new(NoNames))
}

fn event(kind: AttentionKind, at: i64) -> AttentionEvent {
    AttentionEvent {
        kind,
        detail: None,
        at: Timestamp::from_unix_millis(at),
    }
}

#[test]
fn a_dismissed_agent_starts_a_new_item_at_the_new_time() {
    let needs_you = service();
    let agent = AgentId::generate();
    needs_you
        .record(agent, event(AttentionKind::Bell, 10), None, None)
        .expect("record");
    needs_you.dismiss(agent, None).expect("dismiss");

    let item = needs_you
        .record(agent, event(AttentionKind::Bell, 90), None, None)
        .expect("record again");

    assert_eq!(item.first_event_at, Timestamp::from_unix_millis(90));
}

#[test]
fn dismissing_an_agent_without_an_item_is_not_found() {
    let outcome = service().dismiss(AgentId::generate(), None);

    assert!(matches!(
        outcome,
        Err(NotificationApplicationError::NotFound(_))
    ));
}

#[test]
fn reading_the_origin_notification_clears_the_item() {
    let needs_you = service();
    let origin = NotificationId::generate();
    needs_you
        .record(
            AgentId::generate(),
            event(AttentionKind::Exited, 10),
            Some(origin),
            None,
        )
        .expect("record");

    let cleared = needs_you.clear_on_read(origin).expect("clear");

    assert!(cleared);
    assert_eq!(needs_you.list().expect("list"), []);
}

#[test]
fn a_hold_release_clears_an_auto_hold_or_resume_hold_item_only() {
    let needs_you = service();
    let held = AgentId::generate();
    let resume_held = AgentId::generate();
    let waiting = AgentId::generate();
    needs_you
        .record(held, event(AttentionKind::AutoHold, 10), None, None)
        .expect("record");
    needs_you
        .record(
            resume_held,
            event(AttentionKind::ResumeHold, 15),
            None,
            None,
        )
        .expect("record");
    needs_you
        .record(
            waiting,
            event(AttentionKind::WaitingForInput, 20),
            None,
            None,
        )
        .expect("record");

    let held_cleared = needs_you
        .clear(held, NeedsYouClearReason::HoldReleased)
        .expect("clear");
    let resume_held_cleared = needs_you
        .clear(resume_held, NeedsYouClearReason::HoldReleased)
        .expect("clear");
    let waiting_cleared = needs_you
        .clear(waiting, NeedsYouClearReason::HoldReleased)
        .expect("clear");

    assert!(held_cleared);
    assert!(resume_held_cleared);
    assert!(!waiting_cleared);
}

#[test]
fn a_status_change_clears_the_item() {
    let needs_you = service();
    let agent = AgentId::generate();
    needs_you
        .record(agent, event(AttentionKind::Failed, 10), None, None)
        .expect("record");

    let cleared = needs_you
        .clear(agent, NeedsYouClearReason::Stopped)
        .expect("clear");

    assert!(cleared);
}

#[test]
fn forgetting_missing_agents_keeps_the_existing_ones() {
    let needs_you = service();
    let kept = AgentId::generate();
    let deleted = AgentId::generate();
    for agent in [kept, deleted] {
        needs_you
            .record(agent, event(AttentionKind::Bell, 10), None, None)
            .expect("record");
    }

    let removed = needs_you.forget_missing(&[kept]).expect("forget");

    let agents: Vec<AgentId> = needs_you
        .list()
        .expect("list")
        .iter()
        .map(|item| item.agent_id)
        .collect();
    assert!(removed);
    assert_eq!(agents, [kept]);
}

fn report(at: i64) -> ItemReport {
    report_of_kind("question", at)
}

fn report_of_kind(kind: &str, at: i64) -> ItemReport {
    ItemReport::new(
        kind.to_owned(),
        "which branch?".to_owned(),
        Timestamp::from_unix_millis(at),
    )
}

#[test]
fn a_report_survives_a_resume_and_a_hold_release_but_not_a_stop() {
    let needs_you = service();
    let agent = AgentId::generate();
    needs_you
        .record(agent, event(AttentionKind::AutoHold, 5), None, None)
        .expect("held");
    let held_report = report(10);
    needs_you
        .record_report(agent, held_report.clone(), None, None)
        .expect("report");
    needs_you
        .record(agent, event(AttentionKind::ResumeHold, 20), None, None)
        .expect("resume hold");

    let resumed = needs_you
        .clear(agent, NeedsYouClearReason::Resumed)
        .expect("resumed");
    let released = needs_you
        .clear(agent, NeedsYouClearReason::HoldReleased)
        .expect("released");
    let kept = needs_you.list().expect("list");
    let stopped = needs_you
        .clear(agent, NeedsYouClearReason::Stopped)
        .expect("stopped");

    assert!(!resumed);
    assert!(!released);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].report, Some(held_report));
    assert_eq!(kept[0].first_event_at, Timestamp::from_unix_millis(5));
    assert!(stopped);
}

#[test]
fn an_item_without_a_report_still_leaves_on_a_resume() {
    let needs_you = service();
    let agent = AgentId::generate();
    needs_you
        .record(agent, event(AttentionKind::WaitingForInput, 10), None, None)
        .expect("record");

    let cleared = needs_you
        .clear(agent, NeedsYouClearReason::Resumed)
        .expect("clear");

    assert!(cleared);
}

#[test]
fn opening_the_terminal_or_dismissing_clears_a_report_that_asks_nothing() {
    let needs_you = service();
    let opened = AgentId::generate();
    let dismissed = AgentId::generate();
    for agent in [opened, dismissed] {
        needs_you
            .record_report(agent, report_of_kind("blocked", 10), None, None)
            .expect("report");
    }

    let cleared = needs_you
        .clear(opened, NeedsYouClearReason::TerminalOpened)
        .expect("opened");
    let left = needs_you.dismiss(dismissed, None).expect("dismiss");

    assert!(cleared);
    assert_eq!(left, Vec::<notification_domain::NeedsYouItem>::new());
}

#[test]
fn a_new_event_and_a_new_report_each_record_the_current_session() {
    let needs_you = service();
    let agent = AgentId::generate();
    let session = Some("root-1".to_owned());

    let waited = needs_you
        .record(agent, event(AttentionKind::Bell, 10), None, session.clone())
        .expect("record");
    let reported = needs_you
        .record_report(agent, report(20), None, session.clone())
        .expect("report");

    assert_eq!(waited.latest_session, session);
    assert_eq!(reported.latest_session, session);
    assert_eq!(reported.answer_session(), session.as_deref());
    assert_ne!(waited.latest_id, reported.latest_id);
    let stored = needs_you.list().expect("list");
    assert_eq!(stored, vec![reported]);
}

// What became of an answer (0055 D9).

const ENTRY: &str = "entry-1";

/// An item of a wait with no report, whose answer `ENTRY` waits.
fn waiting_answer_without_report(needs_you: &NeedsYouService, agent: AgentId) {
    let item = needs_you
        .record(agent, event(AttentionKind::WaitingForInput, 10), None, None)
        .expect("record");
    needs_you
        .keep_waiting_answer(item, ENTRY.to_owned(), None)
        .expect("keep");
}

fn answer_state_of(needs_you: &NeedsYouService, agent: AgentId) -> Option<AnswerState> {
    needs_you
        .item_of(agent)
        .expect("item")
        .and_then(|item| item.answer.map(|answer| answer.state))
}

#[test]
fn a_submitted_answer_removes_the_item_it_was_sent_from() {
    let needs_you = service();
    let agent = AgentId::generate();
    waiting_answer_without_report(&needs_you, agent);

    let changed = needs_you
        .settle_answer(agent, ENTRY, AnswerOutcome::Submitted)
        .expect("settle");

    assert!(changed);
    assert_eq!(needs_you.item_of(agent).expect("item"), None);
}

#[test]
fn a_submitted_answer_keeps_the_item_of_a_report_that_came_after_it() {
    let needs_you = service();
    let agent = AgentId::generate();
    waiting_answer_without_report(&needs_you, agent);
    needs_you
        .record_report(agent, report(20), None, None)
        .expect("later report");

    let changed = needs_you
        .settle_answer(agent, ENTRY, AnswerOutcome::Submitted)
        .expect("settle");

    assert!(changed);
    assert_eq!(
        answer_state_of(&needs_you, agent),
        Some(AnswerState::Settled)
    );
    let stopped = needs_you
        .clear(agent, NeedsYouClearReason::Stopped)
        .expect("stopped");
    assert!(stopped);
}

#[test]
fn a_settled_answer_leaves_an_item_of_a_newer_question_until_the_agent_stops() {
    let outcomes = [
        (NeedsYouClearReason::Resumed, false),
        (NeedsYouClearReason::TerminalOpened, false),
        (NeedsYouClearReason::Stopped, true),
    ];

    for (reason, is_cleared) in outcomes {
        let needs_you = service();
        let agent = AgentId::generate();
        waiting_answer_without_report(&needs_you, agent);
        needs_you
            .record_report(agent, report(20), None, None)
            .expect("later report");
        needs_you
            .settle_answer(agent, ENTRY, AnswerOutcome::Submitted)
            .expect("settle");

        let cleared = needs_you.clear(agent, reason).expect("clear");

        assert_eq!(cleared, is_cleared, "{reason:?}");
    }
}

/// Records the holds that a hold release clears, after the answer was kept.
fn hold_the_agent(needs_you: &NeedsYouService, agent: AgentId) {
    for kind in [AttentionKind::AutoHold, AttentionKind::ResumeHold] {
        needs_you
            .record(agent, event(kind, 30), None, None)
            .expect("hold");
        let released = needs_you
            .clear(agent, NeedsYouClearReason::HoldReleased)
            .expect("released");
        assert!(!released, "{kind:?}");
    }
}

#[test]
fn a_hold_release_keeps_an_item_whose_answer_waits() {
    let needs_you = service();
    let agent = AgentId::generate();
    waiting_answer_without_report(&needs_you, agent);

    hold_the_agent(&needs_you, agent);

    assert_eq!(answer_state_of(&needs_you, agent), Some(AnswerState::Waits));
}

#[test]
fn a_hold_release_keeps_an_item_that_shows_answer_not_delivered() {
    let needs_you = service();
    let agent = AgentId::generate();
    waiting_answer_without_report(&needs_you, agent);
    needs_you
        .settle_answer(agent, ENTRY, AnswerOutcome::Lost)
        .expect("settle");

    hold_the_agent(&needs_you, agent);

    assert_eq!(
        answer_state_of(&needs_you, agent),
        Some(AnswerState::NotDelivered)
    );
}

#[test]
fn only_a_terminal_open_a_stop_a_dismiss_and_a_read_clear_an_item_whose_answer_waits() {
    let needs_you = service();
    let agent = AgentId::generate();
    waiting_answer_without_report(&needs_you, agent);

    let resumed = needs_you
        .clear(agent, NeedsYouClearReason::Resumed)
        .expect("resumed");
    let released = needs_you
        .clear(agent, NeedsYouClearReason::HoldReleased)
        .expect("released");

    assert!(!resumed);
    assert!(!released);
    for reason in [
        NeedsYouClearReason::TerminalOpened,
        NeedsYouClearReason::Stopped,
    ] {
        waiting_answer_without_report(&needs_you, agent);
        assert!(needs_you.clear(agent, reason).expect("clear"), "{reason:?}");
    }
    waiting_answer_without_report(&needs_you, agent);
    assert_eq!(needs_you.dismiss(agent, None).expect("dismiss"), Vec::new());
}

#[test]
fn a_read_of_the_origin_notification_removes_an_item_whose_answer_waits() {
    let needs_you = service();
    let agent = AgentId::generate();
    let origin = NotificationId::generate();
    let item = needs_you
        .record(
            agent,
            event(AttentionKind::WaitingForInput, 10),
            Some(origin),
            None,
        )
        .expect("record");
    needs_you
        .keep_waiting_answer(item, ENTRY.to_owned(), None)
        .expect("keep");

    let removed = needs_you.clear_on_read(origin).expect("read");

    assert!(removed);
    assert_eq!(needs_you.item_of(agent).expect("item"), None);
}

#[test]
fn an_item_that_shows_answer_not_delivered_leaves_only_by_a_terminal_open_a_stop_or_a_dismiss() {
    let needs_you = service();
    let agent = AgentId::generate();
    waiting_answer_without_report(&needs_you, agent);
    needs_you
        .settle_answer(
            agent,
            ENTRY,
            AnswerOutcome::Withdrawn {
                reason: "the agent started a new session".to_owned(),
                text: "use option B".to_owned(),
            },
        )
        .expect("settle");

    let resumed = needs_you
        .clear(agent, NeedsYouClearReason::Resumed)
        .expect("resumed");
    let released = needs_you
        .clear(agent, NeedsYouClearReason::HoldReleased)
        .expect("released");
    let stopped = needs_you
        .clear(agent, NeedsYouClearReason::Stopped)
        .expect("stopped");

    assert!(!resumed);
    assert!(!released);
    assert!(stopped);
}

#[test]
fn an_item_that_shows_typed_but_not_sent_follows_the_ordinary_clear_rules() {
    let needs_you = service();
    let agent = AgentId::generate();
    waiting_answer_without_report(&needs_you, agent);
    needs_you
        .settle_answer(
            agent,
            ENTRY,
            AnswerOutcome::Unsubmitted {
                reason: "the text did not show".to_owned(),
            },
        )
        .expect("settle");

    let resumed = needs_you
        .clear(agent, NeedsYouClearReason::Resumed)
        .expect("resumed");

    assert!(resumed);
}

#[test]
fn each_outcome_changes_the_item_only_when_its_entry_is_the_last_answer() {
    let needs_you = service();
    let agent = AgentId::generate();
    waiting_answer_without_report(&needs_you, agent);

    for outcome in [
        AnswerOutcome::Submitted,
        AnswerOutcome::Unsubmitted {
            reason: "r".to_owned(),
        },
        AnswerOutcome::Withdrawn {
            reason: "r".to_owned(),
            text: "t".to_owned(),
        },
        AnswerOutcome::CutOff {
            text: "t".to_owned(),
        },
        AnswerOutcome::Lost,
    ] {
        let changed = needs_you
            .settle_answer(agent, "another-entry", outcome)
            .expect("settle");
        assert!(!changed);
    }

    assert_eq!(answer_state_of(&needs_you, agent), Some(AnswerState::Waits));
}

#[test]
fn an_outcome_for_an_agent_without_an_item_changes_nothing() {
    let needs_you = service();

    let changed = needs_you
        .settle_answer(AgentId::generate(), ENTRY, AnswerOutcome::Lost)
        .expect("settle");

    assert!(!changed);
}

#[test]
fn a_cut_off_and_a_lost_answer_show_not_delivered_with_their_reasons() {
    let needs_you = service();
    let cut = AgentId::generate();
    let lost = AgentId::generate();
    waiting_answer_without_report(&needs_you, cut);
    waiting_answer_without_report(&needs_you, lost);

    needs_you
        .settle_answer(
            cut,
            ENTRY,
            AnswerOutcome::CutOff {
                text: "use option B".to_owned(),
            },
        )
        .expect("cut off");
    needs_you
        .settle_answer(lost, ENTRY, AnswerOutcome::Lost)
        .expect("lost");

    let cut_answer = needs_you.item_of(cut).expect("item").and_then(|i| i.answer);
    let lost_answer = needs_you
        .item_of(lost)
        .expect("item")
        .and_then(|i| i.answer);
    let cut_answer = cut_answer.expect("answer");
    let lost_answer = lost_answer.expect("answer");
    assert_eq!(cut_answer.state, AnswerState::NotDelivered);
    assert_eq!(cut_answer.text.as_deref(), Some("use option B"));
    assert_eq!(lost_answer.state, AnswerState::NotDelivered);
    assert_eq!(lost_answer.text, None);
}

#[test]
fn a_permission_ask_gives_way_to_a_plain_wait_and_keeps_its_wait_time() {
    let needs_you = service();
    let agent = AgentId::generate();
    needs_you
        .record(agent, event(AttentionKind::PermissionAsked, 10), None, None)
        .expect("record");

    let replaced = needs_you
        .replace_permission_ask(agent, event(AttentionKind::WaitingForInput, 20), None)
        .expect("replace");

    assert!(replaced);
    let item = needs_you.item_of(agent).expect("read").expect("an item");
    assert_eq!(item.latest.kind, AttentionKind::WaitingForInput);
    assert_eq!(item.first_event_at, Timestamp::from_unix_millis(10));
}

#[test]
fn another_latest_event_and_a_dismissed_item_are_not_replaced() {
    let needs_you = service();
    let agent = AgentId::generate();
    let wait = || event(AttentionKind::WaitingForInput, 20);
    assert!(
        !needs_you
            .replace_permission_ask(agent, wait(), None)
            .expect("replace")
    );
    assert_eq!(needs_you.item_of(agent).expect("read"), None);

    needs_you
        .record(agent, event(AttentionKind::Bell, 10), None, None)
        .expect("record");
    assert!(
        !needs_you
            .replace_permission_ask(agent, wait(), None)
            .expect("replace")
    );
}

#[test]
fn a_dismiss_of_an_older_event_keeps_the_item() {
    let needs_you = service();
    let agent = AgentId::generate();
    let shown = needs_you
        .record(agent, event(AttentionKind::Bell, 10), None, None)
        .expect("record");
    let latest = needs_you
        .record(agent, event(AttentionKind::Bell, 20), None, None)
        .expect("record again");

    let stale = needs_you.dismiss(agent, Some(&shown.latest_id));

    assert_eq!(stale, Err(NotificationApplicationError::ItemChanged));
    let left = needs_you
        .dismiss(agent, Some(&latest.latest_id))
        .expect("dismiss the shown event");
    assert_eq!(left, Vec::<notification_domain::NeedsYouItem>::new());
}

#[test]
fn a_look_at_the_terminal_keeps_only_a_report_item() {
    let needs_you = service();
    let reported = AgentId::generate();
    let rang = AgentId::generate();
    needs_you
        .record_report(reported, report(10), None, None)
        .expect("report");
    needs_you
        .record(rang, event(AttentionKind::Bell, 10), None, None)
        .expect("record");

    let kept = needs_you.clear(reported, NeedsYouClearReason::TerminalLooked);
    let cleared = needs_you.clear(rang, NeedsYouClearReason::TerminalLooked);

    assert_eq!(kept, Ok(false));
    assert_eq!(cleared, Ok(true));
}

fn typed_but_not_sent() -> AnswerOutcome {
    AnswerOutcome::Unsubmitted {
        reason: "the text did not show".to_owned(),
    }
}

/// An item that holds a question whose answer is in the given state.
fn answered_question(needs_you: &NeedsYouService, outcome: Option<AnswerOutcome>) -> AgentId {
    let agent = AgentId::generate();
    let item = needs_you
        .record_report(agent, report(10), None, None)
        .expect("report");
    needs_you
        .keep_waiting_answer(item, ENTRY.to_owned(), None)
        .expect("keep");
    if let Some(outcome) = outcome {
        needs_you
            .settle_answer(agent, ENTRY, outcome)
            .expect("settle");
    }
    agent
}

#[test]
fn a_question_stays_until_the_person_sends_the_agent_a_message() {
    let needs_you = service();
    let agent = AgentId::generate();
    let origin = NotificationId::generate();
    needs_you
        .record_report(agent, report(10), Some(origin), None)
        .expect("report");

    for reason in [
        NeedsYouClearReason::TerminalOpened,
        NeedsYouClearReason::TerminalLooked,
        NeedsYouClearReason::Resumed,
        NeedsYouClearReason::HoldReleased,
        NeedsYouClearReason::OfficeTextSent,
    ] {
        assert_eq!(needs_you.clear(agent, reason), Ok(false), "{reason:?}");
    }
    assert_eq!(needs_you.clear_on_read(origin), Ok(false));
    assert_eq!(
        needs_you.clear(agent, NeedsYouClearReason::MessageSent),
        Ok(true)
    );
}

#[test]
fn a_message_in_the_terminal_clears_only_an_item_that_holds_a_question() {
    let needs_you = service();
    let reported = AgentId::generate();
    let waiting = AgentId::generate();
    needs_you
        .record_report(reported, report_of_kind("blocked", 10), None, None)
        .expect("report");
    needs_you
        .record(
            waiting,
            event(AttentionKind::WaitingForInput, 10),
            None,
            None,
        )
        .expect("record");

    for agent in [reported, waiting] {
        assert_eq!(
            needs_you.clear(agent, NeedsYouClearReason::MessageSent),
            Ok(false)
        );
    }
}

#[test]
fn a_message_in_the_terminal_keeps_a_question_whose_answer_did_not_arrive() {
    let needs_you = service();

    for outcome in [None, Some(AnswerOutcome::Lost)] {
        let agent = answered_question(&needs_you, outcome);

        assert_eq!(
            needs_you.clear(agent, NeedsYouClearReason::MessageSent),
            Ok(false)
        );
    }
}

#[test]
fn enter_on_the_answer_that_the_office_typed_clears_its_question() {
    for reason in [
        NeedsYouClearReason::OfficeTextSent,
        NeedsYouClearReason::MessageSent,
    ] {
        let needs_you = service();
        let agent = answered_question(&needs_you, Some(typed_but_not_sent()));

        assert_eq!(needs_you.clear(agent, reason), Ok(true), "{reason:?}");
    }
}
