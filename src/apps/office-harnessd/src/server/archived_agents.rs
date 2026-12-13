// SPDX-License-Identifier: AGPL-3.0-or-later

//! The archived agents as the person sees them (0044 contract): the agent
//! objects with the place they had, and the events that move agents between
//! the active and the archived list.

use std::collections::HashMap;
use std::str::FromStr;

use agent_application::queries::list_agents::ListAgentsHandler;
use agent_domain::entities::Agent;
use agent_presentation::mappings::{agent_json, archived_agent_json};
use hierarchy_application::TreeQuery;
use hierarchy_application::queries::tree::LastPlace;
use hierarchy_presentation::last_place_json;
use kernel::AgentId;
use serde_json::{Map, Value, json};
use wire::Event;

use super::agent_requests::fill_places;

const ARCHIVED_EVENT: &str = "agent.archived";
const RESTORED_EVENT: &str = "agent.restored";

/// Puts `archive.last_place` into every archived agent object of a result. An
/// object without an archive mark, or without a stored place, keeps its null.
pub(super) fn fill_last_places(result: &mut Value, places: &HashMap<AgentId, LastPlace>) {
    let objects: Vec<&mut Value> = match result {
        Value::Array(agents) => agents.iter_mut().collect(),
        object @ Value::Object(_) => vec![object],
        _ => Vec::new(),
    };
    for agent in objects {
        let Some(place) = agent_id_of(agent).and_then(|agent_id| places.get(&agent_id)) else {
            continue;
        };
        if let Some(archive) = agent.get_mut("archive").and_then(Value::as_object_mut) {
            archive.insert("last_place".to_owned(), last_place_json(place));
        }
    }
}

fn agent_id_of(agent: &Value) -> Option<AgentId> {
    AgentId::from_str(agent.get("id")?.as_str()?).ok()
}

/// `agent.archived { agent_ids, archived_agents }` for the agents that an
/// archive moved. An agent that cannot be read is left out of the objects.
///
/// # Errors
/// The text of a failed read of the places.
pub(super) fn archived_event(
    agents: &ListAgentsHandler,
    tree: &TreeQuery,
    agent_ids: &[AgentId],
) -> Result<Event, String> {
    let places = tree.last_places().map_err(|error| error.to_string())?;
    let mut objects = Value::Array(
        read_agents(agents, agent_ids)
            .iter()
            .map(archived_agent_json)
            .collect(),
    );
    fill_last_places(&mut objects, &places);
    let mut fields = Map::new();
    fields.insert(
        "agent_ids".to_owned(),
        json!(
            agent_ids
                .iter()
                .map(AgentId::as_uuid_text)
                .collect::<Vec<_>>()
        ),
    );
    fields.insert("archived_agents".to_owned(), objects);
    Ok(Event::new(ARCHIVED_EVENT, fields))
}

/// `agent.restored { agents }`: the restored agents as `agent.list` shows
/// them, with the role and team of the place they came back to.
///
/// # Errors
/// The text of a failed read of the places.
pub(super) fn restored_event(
    agents: &ListAgentsHandler,
    tree: &TreeQuery,
    agent_ids: &[AgentId],
) -> Result<Event, String> {
    let places = tree.row_places().map_err(|error| error.to_string())?;
    let mut objects = Value::Array(
        read_agents(agents, agent_ids)
            .iter()
            .map(agent_json)
            .collect(),
    );
    fill_places(&mut objects, &places);
    let mut fields = Map::new();
    fields.insert("agents".to_owned(), objects);
    Ok(Event::new(RESTORED_EVENT, fields))
}

fn read_agents(agents: &ListAgentsHandler, agent_ids: &[AgentId]) -> Vec<Agent> {
    agent_ids
        .iter()
        .filter_map(|agent_id| agents.handle_one(*agent_id).ok())
        .collect()
}
