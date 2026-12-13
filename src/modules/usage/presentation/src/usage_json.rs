// SPDX-License-Identifier: AGPL-3.0-or-later

//! The JSON forms of the usage answers, field for field as the contract
//! words them.

use kernel::Timestamp;
use serde_json::{Value, json};
use usage_application::common::interfaces::{ContextReading, ReadingState};
use usage_application::common::models::{DayUsage, ReasonRecord};
use usage_application::queries::agent_usage::{AgentSession, AgentUsage};
use usage_application::queries::list_usage::{RowReading, UsageList, UsageRow};
use usage_domain::{NoReading, PlanKey};

const STATE_COUNTING: &str = "counting";
const STATE_STALE: &str = "stale";
const STATE_NO_SOURCE: &str = "no_source";

fn reason_json(reason: &ReasonRecord) -> Value {
    json!({ "code": reason.code.code(), "detail": reason.detail })
}

fn code_json(reason: NoReading) -> Value {
    json!({ "code": reason.code(), "detail": null })
}

fn plan_json(plan: Option<&PlanKey>) -> Value {
    plan.map_or(
        Value::Null,
        |plan| json!({ "cli": plan.cli, "folder": plan.folder.to_string_lossy() }),
    )
}

fn row_json(row: &UsageRow) -> Value {
    let (counted, cache_read, partial, reason) = match &row.reading {
        RowReading::Counted {
            counted,
            cache_read,
            partial,
        } => (*counted, *cache_read, *partial, Value::Null),
        RowReading::NoReading(reason) => (0, 0, false, reason_json(reason)),
    };
    json!({
        "agent_id": row.agent_id.to_string(),
        "name": row.name,
        "deleted": row.deleted,
        "plan": plan_json(row.plan.as_ref()),
        "counted": counted,
        "cache_read": cache_read,
        "share_percent": row.share_percent,
        "partial": partial,
        "reason": reason,
    })
}

/// The answer of `usage.list`.
#[must_use]
pub fn usage_list_json(list: &UsageList) -> Value {
    json!({
        "period_start": list.period_start.as_unix_millis(),
        "total": { "counted": list.total_counted, "cache_read": list.total_cache_read },
        "uncounted_agents": list.uncounted_agents,
        "rows": list.rows.iter().map(row_json).collect::<Vec<_>>(),
    })
}

fn state_name(state: ReadingState) -> &'static str {
    match state {
        ReadingState::Counting => STATE_COUNTING,
        ReadingState::Stale { .. } => STATE_STALE,
        ReadingState::NoSource { .. } => STATE_NO_SOURCE,
    }
}

/// The context share, or null with the reason of its absence in the second
/// value. A share that the newest answer could not refresh keeps its value
/// and carries the reason too.
fn context_json(session: &AgentSession) -> (Value, Value) {
    match session.usage.context {
        ContextReading::Share { percent, at } => (
            json!({ "percent": percent, "at": at.as_unix_millis() }),
            session.usage.context_reason.map_or(Value::Null, code_json),
        ),
        ContextReading::None { reason } => (Value::Null, code_json(reason)),
    }
}

fn session_json(session: &AgentSession) -> Value {
    let usage = &session.usage;
    let (context, context_reason) = context_json(session);
    json!({
        "started_at": usage.started_at.as_unix_millis(),
        "counted": usage.counted,
        "cache_read": usage.cache_read,
        "read_at": usage.read_at.map(Timestamp::as_unix_millis),
        "state": state_name(usage.state),
        "reason": session.reason.as_ref().map_or(Value::Null, reason_json),
        "context": context,
        "context_reason": context_reason,
    })
}

fn day_json(day: &DayUsage) -> Value {
    json!({
        "date": day.date.to_string(),
        "counted": day.counted,
        "cache_read": day.cache_read,
    })
}

/// The answer of `usage.agent`.
#[must_use]
pub fn agent_usage_json(usage: &AgentUsage) -> Value {
    json!({
        "session": usage.session.as_ref().map_or(Value::Null, session_json),
        "days": usage.days.iter().map(day_json).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
#[path = "usage_json.tests.rs"]
mod tests;
