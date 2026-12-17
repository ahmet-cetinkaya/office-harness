// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

const SESSION: &str = "0123abcd-4567-89ab-cdef-0123456789ab";

fn url(port: &str, session: &str) -> String {
    format!("http://127.0.0.1:{port}/v1/hook/{session}")
}

#[test]
fn the_contract_form_gives_the_port_and_session() {
    let target = Target::parse(&url("65535", SESSION)).expect("target");
    assert_eq!(target.port, 65535);
    assert_eq!(target.session, SESSION);
}

#[test]
fn a_url_off_the_contract_form_gives_no_target() {
    let upper = SESSION.to_uppercase();
    let rejected = [
        url("0", SESSION),
        url("08080", SESSION),
        url("65536", SESSION),
        url("", SESSION),
        url("80 80", SESSION),
        url("8080", &upper),
        url("8080", "not-a-uuid"),
        url("8080", &format!("{SESSION}/x")),
        format!("https://127.0.0.1:8080/v1/hook/{SESSION}"),
        format!("http://localhost:8080/v1/hook/{SESSION}"),
        format!("http://127.0.0.1:8080/v1/other/{SESSION}"),
        format!("http://user@127.0.0.1:8080/v1/hook/{SESSION}"),
    ];
    for candidate in rejected {
        assert_eq!(Target::parse(&candidate), None, "{candidate}");
    }
}

#[test]
fn a_helper_body_names_the_helper() {
    assert_eq!(
        request_body("Stop", true),
        r#"{"hook_event_name":"Stop","agent_id":"helper"}"#
    );
    assert_eq!(request_body("Stop", false), r#"{"hook_event_name":"Stop"}"#);
}

fn parse(text: &str) -> Option<bool> {
    let mut deserializer = serde_json::Deserializer::from_str(text);
    HookPayload::deserialize(&mut deserializer)
        .ok()
        .map(|payload| payload.from_helper)
}

#[test]
fn only_an_object_with_a_set_agent_id_is_a_helper() {
    assert_eq!(parse(r#"{"agent_id":"a","x":[1]}"#), Some(true));
    assert_eq!(parse(r#"{"agent_id":null}"#), Some(false));
    assert_eq!(parse(r#"{"x":1}"#), Some(false));
    assert_eq!(parse(r#"{"x":1} trailing"#), Some(false));
    assert_eq!(parse(r#"{"tool_response":{"agent_id":"a"}}"#), Some(false));
    assert_eq!(parse("[1]"), None);
    assert_eq!(parse(r#"{"agent_id":"a""#), None);
}
