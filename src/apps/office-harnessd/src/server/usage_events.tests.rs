// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::AgentId;

use super::*;

#[test]
fn the_event_names_its_agent_and_nothing_else() {
    let agent_id = AgentId::from_u128(7);

    let frame: Value = serde_json::from_str(&usage_changed_event(agent_id).encode()).expect("json");

    assert_eq!(frame["type"], USAGE_CHANGED_EVENT);
    assert_eq!(frame["agent_id"], agent_id.to_string());
    assert_eq!(frame.as_object().expect("object").len(), 2);
}
