// SPDX-License-Identifier: AGPL-3.0-or-later

//! Agent module protocol surface: the `agent.*` (except `agent.actions`, which
//! the audit module answers), `project.*`, and `settings.*` requests, and
//! the `agent.status`, `agent.changed`, `agent.definition.changed`, and
//! `agent.deleted` events.

pub mod contracts;
pub mod handlers;
pub mod mappings;

pub use handlers::{
    AgentHandlers, AgentUseCases, CEO_GUIDE_PREFIX, Handled, REQUEST_PREFIXES, RoleRequests,
    RoleResult, RoleSeed, SubtreeRequests, SubtreeResult,
};
pub use mappings::{
    agent_line_event, agent_status_event, agent_task_event, definition_changed_event,
    session_names_changed_event, system_prompt_changed_event,
};
