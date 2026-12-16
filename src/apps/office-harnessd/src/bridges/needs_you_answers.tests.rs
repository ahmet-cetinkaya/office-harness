// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_application::common::interfaces::SessionKeys;
use kernel::Timestamp;
use notification_domain::{AttentionEvent, AttentionKind, ItemReport, record_event, record_report};

use super::*;

const SESSION: &str = "session-1";
const REPORT_AT_MILLIS: i64 = 1_700_000_000_000;
const ENTRY: &str = "entry-1";

fn agent() -> AgentId {
    AgentId::from_u128(7)
}

fn sessions_in(key: Option<&str>) -> CurrentSessions {
    let sessions = CurrentSessions::default();
    if let Some(key) = key {
        sessions.stored(agent(), key.to_owned());
    }
    sessions
}

/// An item with a question report, sent from `SESSION`.
fn report_item() -> NeedsYouItem {
    let report = ItemReport::new(
        "question".to_owned(),
        "Use option A or B?".to_owned(),
        Timestamp::from_unix_millis(REPORT_AT_MILLIS),
    );
    record_report(None, agent(), report, None).in_session(Some(SESSION.to_owned()))
}

fn answered_item() -> NeedsYouItem {
    let mut item = report_item();
    let report_id = item.report.as_ref().map(|report| report.id.clone());
    item.answer_accepted(
        ENTRY.to_owned(),
        report_id,
        Some("question".to_owned()),
        Some(Timestamp::from_unix_millis(REPORT_AT_MILLIS)),
    );
    item
}

fn answer_of(item: &NeedsYouItem, sessions: &CurrentSessions) -> Value {
    let mut shown = with_answers(
        std::slice::from_ref(item),
        sessions,
        None,
        &WakeStages::default(),
    );
    shown.remove(0)["answer"].clone()
}

#[test]
fn an_item_with_no_answer_shows_state_none_and_nothing_pending() {
    let answer = answer_of(&report_item(), &sessions_in(Some(SESSION)));

    assert_eq!(answer["state"], "none");
    assert_eq!(answer["offered"], true);
    for absent in [
        "reason",
        "undelivered_text",
        "place",
        "wait_reason",
        "wake_result",
        "quoted",
    ] {
        assert_eq!(answer[absent], Value::Null, "{absent}");
    }
    assert_eq!(answer["waits_for_wake"], false);
}

#[test]
fn the_item_json_keeps_the_event_and_report_ids_next_to_the_answer() {
    let item = report_item();

    let shown = with_answers(
        std::slice::from_ref(&item),
        &sessions_in(Some(SESSION)),
        None,
        &WakeStages::default(),
    );

    assert_eq!(shown[0]["event_id"], item.latest_id.as_str());
    assert_eq!(
        shown[0]["report"]["id"],
        item.report.expect("report").id.as_str()
    );
}

#[test]
fn the_answer_is_offered_only_in_its_session_for_an_answerable_item() {
    let item = report_item();

    let in_session = answer_of(&item, &sessions_in(Some(SESSION)));
    let other_session = answer_of(&item, &sessions_in(Some("session-2")));
    let no_session = answer_of(&item, &sessions_in(None));

    assert_eq!(in_session["offered"], true);
    assert_eq!(other_session["offered"], false);
    assert_eq!(no_session["offered"], false);
}

#[test]
fn an_item_that_is_not_answerable_gets_no_offer() {
    let bell = AttentionEvent {
        kind: AttentionKind::Bell,
        detail: None,
        at: Timestamp::from_unix_millis(REPORT_AT_MILLIS),
    };
    let item = record_event(None, agent(), bell, None).in_session(Some(SESSION.to_owned()));

    let answer = answer_of(&item, &sessions_in(Some(SESSION)));

    assert_eq!(answer["offered"], false);
}

#[test]
fn an_answer_typed_but_not_sent_is_not_offered_again_and_shows_its_reason() {
    let mut item = answered_item();
    item.answer_unsubmitted(ENTRY, "the text did not show".to_owned());

    let answer = answer_of(&item, &sessions_in(Some(SESSION)));

    assert_eq!(answer["state"], "typed_not_sent");
    assert_eq!(answer["offered"], false);
    assert_eq!(answer["reason"], "the text did not show");
}

#[test]
fn an_answer_not_delivered_shows_its_reason_text_and_quoted_report_and_the_offer_follows_the_session()
 {
    let mut item = answered_item();
    item.answer_withdrawn(
        ENTRY,
        "the agent started a new session".to_owned(),
        "use option B".to_owned(),
    );

    let in_session = answer_of(&item, &sessions_in(Some(SESSION)));
    let moved_on = answer_of(&item, &sessions_in(Some("session-2")));

    assert_eq!(in_session["state"], "not_delivered");
    assert_eq!(in_session["reason"], "the agent started a new session");
    assert_eq!(in_session["undelivered_text"], "use option B");
    assert_eq!(
        in_session["quoted"],
        json!({ "kind": "question", "at": REPORT_AT_MILLIS })
    );
    assert_eq!(in_session["offered"], true);
    assert_eq!(moved_on["offered"], false);
}

#[test]
fn an_answer_that_waits_shows_no_place_before_the_queue_is_joined() {
    let answer = answer_of(&answered_item(), &sessions_in(Some(SESSION)));

    assert_eq!(answer["state"], "waits");
    assert_eq!(answer["place"], Value::Null);
    assert_eq!(answer["wait_reason"], Value::Null);
    assert_eq!(answer["waits_for_wake"], false);
}

#[test]
fn the_wire_names_the_quoted_report_while_a_newer_report_shows() {
    let newer = ItemReport::new(
        "done".to_owned(),
        "Finished".to_owned(),
        Timestamp::from_unix_millis(REPORT_AT_MILLIS + 1),
    );
    let item = record_report(Some(answered_item()), agent(), newer, None);

    let shown = with_answers(
        std::slice::from_ref(&item),
        &sessions_in(Some(SESSION)),
        None,
        &WakeStages::default(),
    );

    assert_eq!(shown[0]["report"]["kind"], "done");
    assert_eq!(
        shown[0]["answer"]["quoted"],
        json!({ "kind": "question", "at": REPORT_AT_MILLIS })
    );
}
