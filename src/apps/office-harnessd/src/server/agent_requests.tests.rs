// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;
use serde_json::json;

#[test]
fn every_agent_of_a_response_carries_last_line_even_without_output() {
    let mut result = json!([
        {"id": "00000000-0000-4000-8000-000000000001", "name": "Ana"},
        {"id": "00000000-0000-4000-8000-000000000002", "name": "Ben"},
    ]);
    fill_last_lines(&mut result, &|agent_id| {
        (agent_id.to_string().ends_with('1')).then(|| "Building".to_owned())
    });

    assert_eq!(result[0]["last_line"], "Building");
    assert_eq!(
        result[1].get("last_line"),
        Some(&Value::Null),
        "the key must be present with null, not omitted"
    );
}

#[test]
fn a_response_that_is_one_agent_carries_last_line_too() {
    let mut result = json!({"id": "00000000-0000-4000-8000-000000000001", "name": "Ana"});

    fill_last_lines(&mut result, &|_| None);

    assert_eq!(result.get("last_line"), Some(&Value::Null));
}

#[test]
fn every_request_that_starts_a_child_is_refused_once_the_server_stops() {
    for kind in STARTING_REQUESTS {
        assert!(refused_while_stopping(kind, true), "{kind}");
    }
}

#[test]
fn nothing_is_refused_before_the_server_stops() {
    for kind in STARTING_REQUESTS {
        assert!(!refused_while_stopping(kind, false), "{kind}");
    }
}

#[test]
fn a_stop_or_a_delete_still_runs_while_the_server_stops() {
    assert!(!refused_while_stopping("agent.stop", true));
    assert!(!refused_while_stopping("agent.delete", true));
}

fn request_of(kind: &str) -> Request {
    Request {
        id: 1,
        kind: kind.to_owned(),
        fields: serde_json::Map::new(),
    }
}

/// 0118/FR-001: only these end the hold that the office put on a CEO.
#[test]
fn only_an_accepted_start_of_the_person_counts_as_one() {
    let accepted = Response::success(1, json!({}));
    let refused = Response::failure(1, ErrorCode::Conflict, "the agent runs already");
    let agent = AgentId::from_uuid_text("00000000-0000-4000-8000-000000000001").expect("agent id");

    for kind in STARTING_REQUESTS {
        let start = request_of(kind);
        assert!(
            is_accepted_start_by_person(&start, &accepted, Actor::User),
            "{kind}"
        );
        assert!(!is_accepted_start_by_person(&start, &refused, Actor::User));
        for other in [Actor::Office, Actor::Agent(agent)] {
            assert!(
                !is_accepted_start_by_person(&start, &accepted, other),
                "{kind}"
            );
        }
    }
    let stop = request_of("agent.stop");
    assert!(!is_accepted_start_by_person(&stop, &accepted, Actor::User));
}

fn set_setting(key: &str, value: &str) -> (Request, Response) {
    let request = Request {
        id: 1,
        kind: "settings.set".to_owned(),
        fields: serde_json::Map::new(),
    };
    (
        request,
        Response::success(1, json!({"key": key, "value": value})),
    )
}

#[test]
fn only_the_agent_schedule_switch_going_off_triggers_the_sweep() {
    let (request, off) = set_setting("agents_manage_schedules", "off");
    let (_, on) = set_setting("agents_manage_schedules", "on");
    let (_, other) = set_setting("schedule_cap", "off");
    let refused = Response::failure(1, ErrorCode::Invalid, "bad value");

    assert!(switched_agent_schedules_off(&request, &off));
    assert!(!switched_agent_schedules_off(&request, &on));
    assert!(!switched_agent_schedules_off(&request, &other));
    assert!(!switched_agent_schedules_off(&request, &refused));
}

#[test]
fn only_a_kept_idle_time_reaches_the_idle_setting() {
    let (request, on) = set_setting("idle_sleep_minutes", "30");
    let (_, off) = set_setting("idle_sleep_minutes", "0");
    let (_, other) = set_setting("temp_idle_minutes", "30");
    let refused = Response::failure(1, ErrorCode::Invalid, "bad value");

    assert_eq!(kept_idle_minutes(&request, &on), Some(30));
    assert_eq!(kept_idle_minutes(&request, &off), Some(0));
    assert_eq!(kept_idle_minutes(&request, &other), None);
    assert_eq!(kept_idle_minutes(&request, &refused), None);
}

#[test]
fn a_refused_delete_fills_in_the_status_events_of_a_start() {
    assert!(fills_in_status_events("agent.delete"));
    assert!(fills_in_status_events("agent.start"));
    assert!(!fills_in_status_events("agent.stop"));
}

/// A start writes `starting` and stores its session row; holding the status
/// order there keeps every answer check out of that step (0055 D10). A temp's
/// first start and the bulk resume and wake run these same requests, and the
/// task session opener takes the order itself.
#[test]
fn every_request_that_starts_a_session_takes_the_status_order() {
    for kind in STARTING_REQUESTS {
        assert!(ORDERED_REQUESTS.contains(&kind), "{kind}");
    }
}
