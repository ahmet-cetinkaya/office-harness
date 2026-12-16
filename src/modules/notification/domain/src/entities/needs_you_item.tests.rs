// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;

use kernel::{AgentId, Timestamp};

use super::*;
use crate::value_objects::{AttentionEvent, AttentionKind, NotificationId};

fn event(kind: AttentionKind, at: i64) -> AttentionEvent {
    AttentionEvent {
        kind,
        detail: None,
        at: Timestamp::from_unix_millis(at),
    }
}

fn item(agent_id: AgentId, kind: AttentionKind, first_event_at: i64) -> NeedsYouItem {
    record_event(None, agent_id, event(kind, first_event_at), None)
}

fn names(pairs: &[(AgentId, &str)]) -> impl Fn(AgentId) -> String {
    let by_agent: HashMap<AgentId, String> = pairs
        .iter()
        .map(|(agent_id, name)| (*agent_id, (*name).to_owned()))
        .collect();
    move |agent_id| by_agent.get(&agent_id).cloned().unwrap_or_default()
}

fn agents_of(items: &[NeedsYouItem]) -> Vec<AgentId> {
    items.iter().map(|item| item.agent_id).collect()
}

#[test]
fn failed_comes_before_waiting_and_waiting_before_exited() {
    let exited = AgentId::generate();
    let waiting = AgentId::generate();
    let failed = AgentId::generate();
    // The exited agent waited longest, so only its group can put it last.
    let items = vec![
        item(exited, AttentionKind::Exited, 1),
        item(waiting, AttentionKind::WaitingForInput, 2),
        item(failed, AttentionKind::Failed, 3),
    ];

    let ordered = order(items, names(&[]));

    assert_eq!(agents_of(&ordered), [failed, waiting, exited]);
}

#[test]
fn waiting_bell_and_auto_hold_share_one_group_ordered_by_wait() {
    let held = AgentId::generate();
    let bell = AgentId::generate();
    let waiting = AgentId::generate();
    let items = vec![
        item(bell, AttentionKind::Bell, 20),
        item(waiting, AttentionKind::WaitingForInput, 30),
        item(held, AttentionKind::AutoHold, 10),
    ];

    let ordered = order(items, names(&[]));

    assert_eq!(agents_of(&ordered), [held, bell, waiting]);
}

#[test]
fn a_resume_hold_waits_in_the_same_group_as_an_auto_hold() {
    let resume_held = AgentId::generate();
    let failed = AgentId::generate();
    let exited = AgentId::generate();
    let items = vec![
        item(exited, AttentionKind::Exited, 1),
        item(resume_held, AttentionKind::ResumeHold, 20),
        item(failed, AttentionKind::Failed, 30),
    ];

    let ordered = order(items, names(&[]));

    assert_eq!(agents_of(&ordered), [failed, resume_held, exited]);
}

#[test]
fn the_longest_wait_comes_first_inside_a_group() {
    let newer = AgentId::generate();
    let older = AgentId::generate();
    let items = vec![
        item(newer, AttentionKind::Failed, 50),
        item(older, AttentionKind::Failed, 5),
    ];

    let ordered = order(items, names(&[]));

    assert_eq!(agents_of(&ordered), [older, newer]);
}

#[test]
fn equal_waits_are_ordered_by_agent_name() {
    let ana = AgentId::generate();
    let raj = AgentId::generate();
    let items = vec![
        item(raj, AttentionKind::Bell, 10),
        item(ana, AttentionKind::Bell, 10),
    ];

    let ordered = order(items, names(&[(ana, "Ana"), (raj, "Raj")]));

    assert_eq!(agents_of(&ordered), [ana, raj]);
}

#[test]
fn a_second_event_keeps_the_wait_time_and_changes_the_latest() {
    let agent = AgentId::generate();
    let first = item(agent, AttentionKind::Bell, 10);

    let second = record_event(
        Some(first.clone()),
        agent,
        event(AttentionKind::WaitingForInput, 40),
        Some(NotificationId::generate()),
    );

    assert_eq!(second.first_event_at, first.first_event_at);
    assert_eq!(second.latest, event(AttentionKind::WaitingForInput, 40));
    assert_eq!(second.origin, first.origin);
}

#[test]
fn a_waiting_agent_that_fails_moves_to_the_failed_group_and_keeps_its_wait() {
    let waiting_long = AgentId::generate();
    let failing = AgentId::generate();
    let waiting_since_early = item(waiting_long, AttentionKind::WaitingForInput, 5);
    let waiting_since_late = item(failing, AttentionKind::WaitingForInput, 50);

    let failed = record_event(
        Some(waiting_since_late),
        failing,
        event(AttentionKind::Failed, 90),
        None,
    );
    let ordered = order(vec![waiting_since_early, failed.clone()], names(&[]));

    assert_eq!(failed.first_event_at, Timestamp::from_unix_millis(50));
    assert_eq!(agents_of(&ordered), [failing, waiting_long]);
}

#[test]
fn an_agent_without_an_item_gets_a_new_one_with_its_origin_at_the_event_time() {
    let agent = AgentId::generate();
    let origin = NotificationId::generate();

    let created = record_event(None, agent, event(AttentionKind::Exited, 70), Some(origin));

    assert_eq!(created.first_event_at, Timestamp::from_unix_millis(70));
    assert_eq!(created.origin, Some(origin));
}

fn report(kind: &str, text: &str, at: i64) -> ItemReport {
    ItemReport::new(
        kind.to_owned(),
        text.to_owned(),
        Timestamp::from_unix_millis(at),
    )
}

#[test]
fn a_report_starts_an_item_in_the_waiting_group() {
    let asking = AgentId::generate();
    let exited = AgentId::generate();

    let reported = record_report(None, asking, report("question", "which branch?", 30), None);
    let items = order(
        vec![item(exited, AttentionKind::Exited, 10), reported.clone()],
        names(&[]),
    );

    assert_eq!(agents_of(&items), vec![asking, exited]);
    assert_eq!(reported.latest.kind, AttentionKind::Report);
    assert_eq!(reported.latest.detail.as_deref(), Some("question"));
    assert_eq!(reported.first_event_at, Timestamp::from_unix_millis(30));
}

#[test]
fn a_later_event_keeps_the_report_and_a_second_report_replaces_it() {
    let agent = AgentId::generate();
    let first_report = report("question", "first", 10);
    let second_report = report("done", "second", 30);
    let first = record_report(None, agent, first_report.clone(), None);

    let waited = record_event(
        Some(first),
        agent,
        event(AttentionKind::WaitingForInput, 20),
        None,
    );
    let second = record_report(Some(waited.clone()), agent, second_report.clone(), None);

    assert_eq!(waited.latest.kind, AttentionKind::WaitingForInput);
    assert_eq!(waited.report, Some(first_report));
    assert_eq!(second.report, Some(second_report));
    assert_eq!(second.first_event_at, Timestamp::from_unix_millis(10));
}

#[test]
fn a_report_on_a_waiting_item_keeps_its_wait_time_and_origin() {
    let agent = AgentId::generate();
    let origin = NotificationId::generate();
    let waiting = record_event(
        None,
        agent,
        event(AttentionKind::WaitingForInput, 5),
        Some(origin),
    );

    let reported = record_report(Some(waiting), agent, report("blocked", "no key", 40), None);

    assert_eq!(reported.first_event_at, Timestamp::from_unix_millis(5));
    assert_eq!(reported.origin, Some(origin));
}

#[test]
fn a_new_item_waits_only_when_its_event_is_a_wait() {
    let waiting = item(AgentId::generate(), AttentionKind::WaitingForInput, 1);
    let bell = item(AgentId::generate(), AttentionKind::Bell, 1);

    assert!(waiting.waits_only);
    assert!(!bell.waits_only);
}

#[test]
fn waits_only_stays_true_through_waits_and_turns_false_on_any_other_event() {
    let agent = AgentId::generate();
    let waiting = item(agent, AttentionKind::WaitingForInput, 1);

    let waited_again = record_event(
        Some(waiting.clone()),
        agent,
        event(AttentionKind::WaitingForInput, 2),
        None,
    );

    assert!(waited_again.waits_only);
    for kind in [
        AttentionKind::Bell,
        AttentionKind::AutoHold,
        AttentionKind::ResumeHold,
        AttentionKind::LeftoverKept,
        AttentionKind::Failed,
        AttentionKind::Exited,
    ] {
        let changed = record_event(Some(waiting.clone()), agent, event(kind, 3), None);
        assert!(!changed.waits_only, "{kind:?}");
    }
}

#[test]
fn a_wait_after_a_bell_does_not_make_the_item_waits_only_again() {
    let agent = AgentId::generate();
    let rung = item(agent, AttentionKind::Bell, 1);

    let waited = record_event(
        Some(rung),
        agent,
        event(AttentionKind::WaitingForInput, 2),
        None,
    );

    assert!(!waited.waits_only);
}

#[test]
fn a_report_turns_waits_only_false_and_a_later_wait_keeps_it_false() {
    let agent = AgentId::generate();
    let waiting = item(agent, AttentionKind::WaitingForInput, 1);

    let reported = record_report(Some(waiting), agent, report("done", "text", 2), None);
    let waited = record_event(
        Some(reported.clone()),
        agent,
        event(AttentionKind::WaitingForInput, 3),
        None,
    );

    assert!(!reported.waits_only);
    assert!(!waited.waits_only);
}

fn event_with_detail(kind: AttentionKind, detail: Option<&str>) -> AttentionEvent {
    AttentionEvent {
        kind,
        detail: detail.map(str::to_owned),
        at: Timestamp::from_unix_millis(1),
    }
}

fn is_uuid_v4(text: &str) -> bool {
    uuid::Uuid::parse_str(text).is_ok_and(|id| id.get_version_num() == 4)
}

#[test]
fn each_event_and_each_report_gets_a_new_uuid_v4() {
    let agent = AgentId::generate();
    let first = record_event(None, agent, event(AttentionKind::Bell, 1), None);

    let second = record_event(
        Some(first.clone()),
        agent,
        event(AttentionKind::Bell, 2),
        None,
    );
    let reported = record_report(Some(second.clone()), agent, report("done", "x", 3), None);
    let reported_again = record_report(Some(reported.clone()), agent, report("done", "y", 4), None);

    let ids = [
        &first.latest_id,
        &second.latest_id,
        &reported.latest_id,
        &reported_again.latest_id,
    ];
    assert!(ids.iter().all(|id| is_uuid_v4(id)));
    assert_eq!(
        ids.iter().collect::<std::collections::HashSet<_>>().len(),
        4
    );
    assert!(is_uuid_v4(&reported.report.as_ref().expect("report").id));
    assert_ne!(
        reported.report.as_ref().map(|held| &held.id),
        reported_again.report.as_ref().map(|held| &held.id)
    );
}

#[test]
fn an_event_and_a_report_record_the_current_session() {
    let agent = AgentId::generate();
    let waited = record_event(None, agent, event(AttentionKind::Bell, 1), None)
        .in_session(Some("root-1".to_owned()));
    assert_eq!(waited.latest_session, Some("root-1".to_owned()));

    let reported = record_report(Some(waited), agent, report("done", "x", 2), None)
        .in_session(Some("root-2".to_owned()));

    assert_eq!(reported.latest_session, Some("root-2".to_owned()));
    assert_eq!(
        reported
            .report
            .as_ref()
            .and_then(|held| held.session.clone()),
        Some("root-2".to_owned())
    );
}

#[test]
fn a_report_followed_by_turn_stopped_keeps_the_report_session() {
    let agent = AgentId::generate();
    let reported = record_report(None, agent, report("question", "which?", 1), None)
        .in_session(Some("root-1".to_owned()));

    let stopped = record_event(
        Some(reported),
        agent,
        event_with_detail(AttentionKind::WaitingForInput, Some("turn_stopped")),
        None,
    )
    .in_session(Some("root-2".to_owned()));

    assert_eq!(stopped.latest_session, Some("root-2".to_owned()));
    assert_eq!(stopped.answer_session(), Some("root-1"));
}

#[test]
fn the_answer_session_is_the_latest_events_when_the_item_holds_no_report() {
    let item = item(AgentId::generate(), AttentionKind::WaitingForInput, 1)
        .in_session(Some("root-3".to_owned()));

    assert_eq!(item.answer_session(), Some("root-3"));
}

#[test]
fn only_a_report_and_a_wait_with_any_detail_are_answerable() {
    for kind in AttentionKind::ALL {
        for detail in [
            None,
            Some("5000"),
            Some("turn_stopped"),
            Some("turn_failed"),
        ] {
            let item = record_event(
                None,
                AgentId::generate(),
                event_with_detail(kind, detail),
                None,
            );
            let expected = kind == AttentionKind::Report || kind == AttentionKind::WaitingForInput;

            assert_eq!(item.answerable(), expected, "{kind:?} {detail:?}");
        }
    }
}

fn item_with_answer(entry: &str) -> NeedsYouItem {
    let agent = AgentId::generate();
    let mut item = record_report(None, agent, report("question", "which?", 1), None);
    let report_id = item.report.as_ref().map(|held| held.id.clone());
    item.answer_accepted(
        entry.to_owned(),
        report_id,
        Some("question".to_owned()),
        Some(Timestamp::from_unix_millis(1)),
    );
    item
}

fn answer_of(item: &NeedsYouItem) -> &ItemAnswer {
    item.answer.as_ref().expect("answer")
}

#[test]
fn a_new_answer_replaces_the_last_one_and_waits_with_no_reason_or_text() {
    let mut item = item_with_answer("e1");
    assert!(item.answer_withdrawn("e1", "r".to_owned(), "typed".to_owned()));

    item.answer_accepted("e2".to_owned(), Some("rid".to_owned()), None, None);

    let answer = answer_of(&item);
    assert_eq!(answer.entry, "e2");
    assert_eq!(answer.state, AnswerState::Waits);
    assert_eq!(answer.reason, None);
    assert_eq!(answer.text, None);
    assert_eq!(answer.report_id.as_deref(), Some("rid"));
    assert!(!item.answer_lost("e1"));
}

#[test]
fn each_answer_method_changes_the_item_only_for_its_entry() {
    let mut item = item_with_answer("e1");
    let before = item.clone();

    assert!(!item.answer_unsubmitted("e2", "r".to_owned()));
    assert!(!item.answer_withdrawn("e2", "r".to_owned(), "t".to_owned()));
    assert!(!item.answer_cut_off("e2", "t".to_owned()));
    assert!(!item.answer_lost("e2"));
    assert_eq!(item.answer_submitted("e2"), AfterSubmit::Unchanged);

    assert_eq!(item, before);
    let mut without = record_event(
        None,
        AgentId::generate(),
        event(AttentionKind::Bell, 1),
        None,
    );
    assert!(!without.answer_lost("e1"));
    assert_eq!(without.answer_submitted("e1"), AfterSubmit::Unchanged);
}

#[test]
fn the_not_delivered_methods_set_their_reason_and_text() {
    let mut item = item_with_answer("e1");

    assert!(item.answer_unsubmitted("e1", "taken back".to_owned()));
    assert_eq!(answer_of(&item).state, AnswerState::TypedNotSent);
    assert_eq!(answer_of(&item).reason.as_deref(), Some("taken back"));

    assert!(item.answer_withdrawn("e1", "withdrawn".to_owned(), "mine".to_owned()));
    assert_eq!(answer_of(&item).state, AnswerState::NotDelivered);
    assert_eq!(answer_of(&item).text.as_deref(), Some("mine"));

    assert!(item.answer_cut_off("e1", "cut".to_owned()));
    assert_eq!(answer_of(&item).reason.as_deref(), Some(REASON_CUT_OFF));
    assert_eq!(answer_of(&item).text.as_deref(), Some("cut"));

    assert!(item.answer_lost("e1"));
    assert_eq!(answer_of(&item).state, AnswerState::NotDelivered);
    assert_eq!(
        answer_of(&item).reason.as_deref(),
        Some(REASON_LOST_AT_START)
    );
    assert_eq!(answer_of(&item).text, None);
}

#[test]
fn a_submit_removes_the_item_unless_a_later_report_came() {
    let mut same = item_with_answer("e1");
    assert_eq!(same.answer_submitted("e1"), AfterSubmit::Removed);
    assert_eq!(answer_of(&same).state, AnswerState::Waits);

    let mut later = item_with_answer("e1");
    later.report = Some(report("done", "newer", 9));

    assert_eq!(later.answer_submitted("e1"), AfterSubmit::Kept);
    assert_eq!(answer_of(&later).state, AnswerState::Settled);
}

#[test]
fn an_item_keeps_its_answer_while_it_waits_or_was_not_delivered_only() {
    let mut item = item_with_answer("e1");
    assert!(item.keeps_answer());

    assert!(item.answer_unsubmitted("e1", "r".to_owned()));
    assert!(!item.keeps_answer());

    assert!(item.answer_withdrawn("e1", "r".to_owned(), "typed".to_owned()));
    assert!(item.keeps_answer());

    item.report = Some(report("done", "newer", 9));
    assert_eq!(item.answer_submitted("e1"), AfterSubmit::Kept);
    assert!(!item.keeps_answer());
}

#[test]
fn an_item_without_an_answer_keeps_none() {
    let item = item(AgentId::generate(), AttentionKind::Bell, 1);

    assert!(!item.keeps_answer());
}

#[test]
fn answer_state_words_round_trip_and_unknown_words_fail() {
    for state in [
        AnswerState::Settled,
        AnswerState::Waits,
        AnswerState::TypedNotSent,
        AnswerState::NotDelivered,
    ] {
        assert_eq!(state.as_str().parse::<AnswerState>().expect("parse"), state);
    }
    assert!("later".parse::<AnswerState>().is_err());
}
