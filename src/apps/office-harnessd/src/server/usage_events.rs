// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::AgentId;
use serde_json::{Map, Value};
use wire::Event;

/// The event that tells the clients that the usage of one agent changed
/// (0054 contracts section 6). A window asks again for what it shows.
pub const USAGE_CHANGED_EVENT: &str = "usage.changed";

/// `usage.changed`: the agent whose usage changed.
#[must_use]
pub fn usage_changed_event(agent_id: AgentId) -> Event {
    let mut fields = Map::new();
    fields.insert("agent_id".to_owned(), Value::String(agent_id.to_string()));
    Event::new(USAGE_CHANGED_EVENT, fields)
}

#[cfg(test)]
#[path = "usage_events.tests.rs"]
mod tests;
