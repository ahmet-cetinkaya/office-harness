// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_application::common::models::{AdditionsView, TaskSessionLine};
use agent_domain::entities::Agent;
use agent_domain::enums::AgentStatus;
use agent_domain::value_objects::{ProjectId, TaskText, setup_position};
use kernel::AgentId;
use serde_json::{Map, Value};
use wire::Event;

use super::{additions_json, agent_json_with_task, task_json};

/// `agent.status`. `detail` carries the text of a failure.
#[must_use]
pub fn agent_status_event(agent_id: AgentId, status: AgentStatus, detail: Option<&str>) -> Event {
    let mut fields = Map::new();
    fields.insert("agent_id".to_owned(), Value::String(agent_id.to_string()));
    fields.insert(
        "status".to_owned(),
        Value::String(status.as_str().to_owned()),
    );
    if let Some(detail) = detail {
        fields.insert("detail".to_owned(), Value::String(detail.to_owned()));
    }
    Event::new("agent.status", fields)
}

/// A new agent holds no task session, so the event carries a null task.
#[must_use]
pub fn agent_changed_event(agent: &Agent) -> Event {
    let mut fields = Map::new();
    fields.insert("agent".to_owned(), agent_json_with_task(agent, None));
    Event::new("agent.changed", fields)
}

/// `agent.definition.changed`: the agent as in `agent.list`, without
/// `last_line`, so a client patches the definition and keeps its own last
/// line. `agent.changed` would replace the whole agent with an empty line.
/// `task` is the agent's current task session (0052 D14).
#[must_use]
pub fn definition_changed_event(agent: &Agent, task: Option<&TaskSessionLine>) -> Event {
    let mut fields = Map::new();
    let mut agent = agent_json_with_task(agent, task);
    if let Some(agent) = agent.as_object_mut() {
        agent.remove("last_line");
    }
    fields.insert("agent".to_owned(), agent);
    Event::new("agent.definition.changed", fields)
}

/// `agent.line`: the agent's last output line changed.
#[must_use]
pub fn agent_line_event(agent_id: AgentId, line: &str) -> Event {
    let mut fields = Map::new();
    fields.insert("agent_id".to_owned(), Value::String(agent_id.to_string()));
    fields.insert("line".to_owned(), Value::String(line.to_owned()));
    Event::new("agent.line", fields)
}

/// `agent.task`: the agent's task text changed. It carries no `last_line`
/// and no `status`, so a client patches only the task line (0011).
#[must_use]
pub fn agent_task_event(agent_id: AgentId, task: Option<&TaskText>) -> Event {
    let mut fields = Map::new();
    fields.insert("agent_id".to_owned(), Value::String(agent_id.to_string()));
    fields.insert("task".to_owned(), task_json(task));
    Event::new("agent.task", fields)
}

#[must_use]
pub fn agent_deleted_event(agent_id: AgentId) -> Event {
    let mut fields = Map::new();
    fields.insert("agent_id".to_owned(), Value::String(agent_id.to_string()));
    Event::new("agent.deleted", fields)
}

/// `agent.additions.changed`: another client's open editor refreshes.
#[must_use]
pub fn additions_changed_event(agent_id: AgentId, view: &AdditionsView) -> Event {
    let mut fields = Map::new();
    fields.insert("agent_id".to_owned(), Value::String(agent_id.to_string()));
    fields.insert("additions".to_owned(), additions_json(view));
    Event::new("agent.additions.changed", fields)
}

/// `agent.briefing.changed`: the Briefing section of the agent has to be
/// read again, because the office gave a briefing or the one it would give
/// now changed (0068 D14). It carries no text.
#[must_use]
pub fn briefing_changed_event(agent_id: AgentId) -> Event {
    let mut fields = Map::new();
    fields.insert("agent_id".to_owned(), Value::String(agent_id.to_string()));
    Event::new("agent.briefing.changed", fields)
}

/// `agent.system_prompt.changed`: the system prompt, its source, or the Expert
/// mode of the agent changed, so each window reads the section again (0079
/// D9). It carries no text.
#[must_use]
pub fn system_prompt_changed_event(agent_id: AgentId) -> Event {
    let mut fields = Map::new();
    fields.insert("agent_id".to_owned(), Value::String(agent_id.to_string()));
    Event::new("agent.system_prompt.changed", fields)
}

/// `agent.session_names.changed`: the names of sessions of the agent changed
/// outside a rename, so each window reads its session list again (0102/FR-008).
/// It carries no name.
#[must_use]
pub fn session_names_changed_event(agent_id: AgentId) -> Event {
    let mut fields = Map::new();
    fields.insert("agent_id".to_owned(), Value::String(agent_id.to_string()));
    Event::new("agent.session_names.changed", fields)
}

/// `setup.changed`: every window, the one that wrote the state included,
/// learns the state word and the step of the first-run setup (0078 D2). The
/// step is null while the setup is not started.
#[must_use]
pub fn setup_changed_event(stored_state: &str) -> Event {
    let (state, step) = setup_position(stored_state);
    let mut fields = Map::new();
    fields.insert("state".to_owned(), Value::String(state));
    fields.insert("step".to_owned(), step.map_or(Value::Null, Value::String));
    Event::new("setup.changed", fields)
}

#[cfg(test)]
#[path = "events.tests.rs"]
mod tests;

/// `project.changed`: a client that did not send the project request
/// reloads its project list. `cause` is `created` or `deleted`.
#[must_use]
pub fn project_changed_event(cause: &str, project_id: ProjectId) -> Event {
    let mut fields = Map::new();
    fields.insert("cause".to_owned(), Value::String(cause.to_owned()));
    fields.insert(
        "project_id".to_owned(),
        Value::String(project_id.to_string()),
    );
    Event::new("project.changed", fields)
}
