// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::AgentId;
use serde_json::{Value, json};
use wire::{ErrorCode, Request};

use super::{ResumeGateway, agent_ids_of, refuse_unknown_fields, second_press_reason};
use crate::bridges::WakeStage;

fn request(kind: &str, fields: &Value) -> Request {
    Request {
        id: 1,
        kind: kind.to_owned(),
        fields: fields.as_object().cloned().unwrap_or_default(),
    }
}

fn refusal_of(fields: &Value) -> String {
    match agent_ids_of(&request("resume.start", fields)) {
        Err((ErrorCode::Invalid, message)) => message,
        other => panic!("expected an invalid refusal, got {other:?}"),
    }
}

#[test]
fn the_gateway_takes_only_the_two_resume_requests_and_the_wake() {
    assert!(ResumeGateway::accepts("resume.plan"));
    assert!(ResumeGateway::accepts("resume.start"));
    assert!(ResumeGateway::accepts("wake.start"));
    assert!(!ResumeGateway::accepts("resume.other"));
    assert!(!ResumeGateway::accepts("agent.resume"));
    assert!(!ResumeGateway::accepts("agent.wake"));
}

#[test]
fn a_wake_takes_only_the_agent_id() {
    let agent_id = AgentId::generate().to_string();
    assert!(refuse_unknown_fields(&request("wake.start", &json!({"agent_id": agent_id}))).is_ok());
    let refused = refuse_unknown_fields(&request(
        "wake.start",
        &json!({"agent_id": agent_id, "after_session": "s1"}),
    ));
    assert_eq!(
        refused,
        Err((
            ErrorCode::Invalid,
            "after_session is not a field of wake.start".to_owned()
        ))
    );
}

#[test]
fn agent_ids_are_read_in_request_order() {
    let [first, second] = std::array::from_fn(|_| AgentId::generate());
    let fields = json!({"agent_ids": [first.to_string(), second.to_string()]});

    let ids = agent_ids_of(&request("resume.start", &fields)).expect("ids");

    assert_eq!(ids, [first, second]);
}

#[test]
fn an_empty_list_a_duplicate_and_a_bad_id_are_refused() {
    let agent_id = AgentId::generate().to_string();

    assert!(refusal_of(&json!({"agent_ids": []})).contains("1 to 1000"));
    assert!(refusal_of(&json!({"agent_ids": [agent_id, agent_id]})).contains("twice"));
    assert!(refusal_of(&json!({"agent_ids": ["not-an-id"]})).contains("not an agent id"));
    assert!(refusal_of(&json!({"agent_ids": "x"})).contains("a list"));
}

#[test]
fn more_than_a_thousand_ids_are_refused() {
    let ids: Vec<String> = (0..1001).map(|_| AgentId::generate().to_string()).collect();

    assert!(refusal_of(&json!({ "agent_ids": ids })).contains("1 to 1000"));
}

#[test]
fn a_field_the_request_does_not_take_is_refused() {
    let plan = refuse_unknown_fields(&request("resume.plan", &json!({"agent_id": "x"})));
    let start = refuse_unknown_fields(&request("resume.start", &json!({"agent_idz": []})));

    assert_eq!(
        plan,
        Err((
            ErrorCode::Invalid,
            "agent_id is not a field of resume.plan".to_owned()
        ))
    );
    assert!(matches!(start, Err((ErrorCode::Invalid, message)) if message.contains("agent_idz")));
}

#[test]
fn a_second_press_says_the_wake_runs_until_the_session_is_checked() {
    assert_eq!(
        second_press_reason(WakeStage::GoingToSleep),
        "the agent is already being woken"
    );
    assert_eq!(
        second_press_reason(WakeStage::Waking),
        "the agent is already being woken"
    );
    assert_eq!(
        second_press_reason(WakeStage::Checking),
        "the agent is no longer asleep"
    );
}
