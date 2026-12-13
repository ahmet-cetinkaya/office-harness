// SPDX-License-Identifier: AGPL-3.0-or-later

//! Usage module protocol surface: the `usage.list` and `usage.agent`
//! requests and their JSON forms (0054 contracts section 6). The
//! `usage.changed` event is made by the host, which knows when a change is
//! stored.

mod usage_handlers;
mod usage_json;

pub use usage_handlers::{AGENT_REQUEST, LIST_REQUEST, UsageHandlers};
pub use usage_json::{agent_usage_json, usage_list_json};
