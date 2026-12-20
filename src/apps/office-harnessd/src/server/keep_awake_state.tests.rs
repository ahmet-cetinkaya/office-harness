// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::Timestamp;

use super::*;

fn state(kind: StateKind) -> KeepAwakeState {
    KeepAwakeState {
        kind,
        short_runs: 1,
        next_start_at: None,
        hold_reason: None,
    }
}

#[test]
fn each_state_has_the_name_of_the_protocol() {
    let names = [
        (StateKind::Awake, "awake"),
        (StateKind::Starting, "starting"),
        (StateKind::RetryWait, "retry_wait"),
        (StateKind::StoppedByPerson, "stopped_by_person"),
        (StateKind::Held, "held"),
        (StateKind::OfficeHeld, "office_held"),
        (StateKind::GaveUp, "gave_up"),
        (StateKind::MayStillRun, "may_still_run"),
    ];
    for (kind, name) in names {
        assert_eq!(keep_awake_state_json(Some(&state(kind)))["state"], name);
    }
}

#[test]
fn the_json_carries_the_count_the_next_start_and_the_hold_reason() {
    let held = KeepAwakeState {
        hold_reason: Some("night".to_owned()),
        ..state(StateKind::OfficeHeld)
    };
    let waiting = KeepAwakeState {
        next_start_at: Some(Timestamp::from_unix_millis(5_000)),
        ..state(StateKind::RetryWait)
    };

    assert_eq!(
        keep_awake_state_json(Some(&held)),
        json!({"state": "office_held", "short_runs": 1, "next_start_at": null, "hold_reason": "night"})
    );
    assert_eq!(
        keep_awake_state_json(Some(&waiting))["next_start_at"],
        5_000
    );
    assert_eq!(keep_awake_state_json(None), Value::Null);
}

#[test]
fn a_replace_names_the_agents_whose_state_changed_or_went() {
    let (kept, changed, gone, added) = (
        AgentId::generate(),
        AgentId::generate(),
        AgentId::generate(),
        AgentId::generate(),
    );
    let states = KeepAwakeStates::default();
    states.replace(HashMap::from([
        (kept, state(StateKind::Awake)),
        (changed, state(StateKind::Awake)),
        (gone, state(StateKind::Awake)),
    ]));

    let mut reported = states.replace(HashMap::from([
        (kept, state(StateKind::Awake)),
        (changed, state(StateKind::GaveUp)),
        (added, state(StateKind::Starting)),
    ]));
    reported.sort_by_key(|(agent_id, _)| agent_id.to_string());

    let mut expected = vec![
        (changed, Some(state(StateKind::GaveUp))),
        (gone, None),
        (added, Some(state(StateKind::Starting))),
    ];
    expected.sort_by_key(|(agent_id, _)| agent_id.to_string());
    assert_eq!(reported, expected);
    assert_eq!(states.get(gone), None);
    assert_eq!(states.get(kept), Some(state(StateKind::Awake)));
}
