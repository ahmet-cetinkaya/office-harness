// SPDX-License-Identifier: AGPL-3.0-or-later

use serde_json::json;

use super::*;
use crate::confine::cause::Cause;

#[test]
fn each_state_has_its_wire_name_and_reason() {
    let cases = [
        (
            ProtectionState::NotHidden(NotHiddenReason::SystemRefuses(Cause::MountRefused)),
            json!({"state": "not_hidden", "reason": "this system does not allow it"}),
        ),
        (
            ProtectionState::NotHidden(NotHiddenReason::MoveNotFinished),
            json!({"state": "not_hidden", "reason": "the move did not finish"}),
        ),
        (
            ProtectionState::NoSession(Some(NotHiddenReason::Windows)),
            json!({"state": "no_session", "reason": "Windows does not offer this yet"}),
        ),
        (
            ProtectionState::NoSession(None),
            json!({"state": "no_session", "reason": null}),
        ),
        (
            ProtectionState::HiddenFileReads,
            json!({"state": "hidden_file_reads", "reason": null}),
        ),
    ];
    for (state, expected) in cases {
        assert_eq!(Value::Object(protection_fields(&state)), expected);
    }
}

#[test]
fn the_event_carries_the_same_body_as_the_answer() {
    let state = ProtectionState::HiddenFileReads;
    let event: Value =
        serde_json::from_str(&protection_changed_event(&state).encode()).expect("json");
    assert_eq!(event["type"], "protection.changed");
    assert_eq!(event["state"], "hidden_file_reads");
    assert_eq!(event["reason"], Value::Null);
}

#[test]
fn only_the_two_requests_of_the_card_are_accepted() {
    assert!(ProtectionGateway::accepts("office.protection"));
    assert!(ProtectionGateway::looks_for_a_service(
        "office.shared_service"
    ));
    assert!(!ProtectionGateway::looks_for_a_service("office.protection"));
    assert!(!ProtectionGateway::accepts("office.actions"));
}
