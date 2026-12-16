// SPDX-License-Identifier: AGPL-3.0-or-later

//! The `answer` object of each Needs you item (0055 D9, contracts section 2).
//! The notification module sees items only, so the host adds what lives
//! outside it: the queue, the waiting list, and the current session.

use hierarchy_application::commands::send_directive::{ListedEntry, SendDirectiveHandler};
use kernel::AgentId;
use notification_domain::{AnswerState, ItemAnswer, NeedsYouItem};
use notification_presentation::needs_you_item_json;
use serde_json::{Value, json};

use super::CurrentSessions;
use super::answer_bridge::is_in_answer_session;
use super::answer_wake::WakeStages;
use crate::server::reason_json;

const ANSWER_FIELD: &str = "answer";

/// The wire form of each item with its `answer` object. `queue` is `None`
/// while the host is not wired yet: the items then show no place and no
/// wait reason.
pub(super) fn with_answers(
    items: &[NeedsYouItem],
    sessions: &CurrentSessions,
    queue: Option<&SendDirectiveHandler>,
    wake_stages: &WakeStages,
) -> Vec<Value> {
    items
        .iter()
        .map(|item| {
            let mut json = needs_you_item_json(item);
            if let Some(fields) = json.as_object_mut() {
                fields.insert(
                    ANSWER_FIELD.to_owned(),
                    answer_json(item, sessions, queue, wake_stages),
                );
            }
            json
        })
        .collect()
}

fn answer_json(
    item: &NeedsYouItem,
    sessions: &CurrentSessions,
    queue: Option<&SendDirectiveHandler>,
    wake_stages: &WakeStages,
) -> Value {
    let answer = item.answer.as_ref();
    let state = answer.map_or(AnswerState::Settled, |answer| answer.state);
    let waiting = answer
        .filter(|answer| answer.state == AnswerState::Waits)
        .and_then(|answer| listed_entry(queue?, item.agent_id, answer));
    json!({
        "offered": is_offered(item, sessions, state),
        "state": state.as_str(),
        "reason": answer.and_then(|answer| answer.reason.as_deref()),
        "undelivered_text": answer.and_then(|answer| answer.text.as_deref()),
        "place": waiting.as_ref().map(|entry| entry.place),
        "wait_reason": waiting.as_ref().map(|entry| reason_json(&entry.reason)),
        "waits_for_wake": waiting.as_ref().is_some_and(|entry| entry.waits_for_wake),
        "wake_result": waiting.as_ref().and_then(|entry| wake_stages.of(entry.entry_id)),
        "quoted": answer.and_then(quoted_json),
    })
}

/// The agent may be answered from this item now: the item is answerable, the
/// agent is still in the session of its answers, and no typed text waits at
/// the input line.
fn is_offered(item: &NeedsYouItem, sessions: &CurrentSessions, state: AnswerState) -> bool {
    item.answerable()
        && state != AnswerState::TypedNotSent
        && is_in_answer_session(item, sessions.key_of(item.agent_id).as_deref())
}

/// The waiting-list line of the answer; none when the list cannot be read or
/// the answer left the queue.
fn listed_entry(
    queue: &SendDirectiveHandler,
    agent_id: AgentId,
    answer: &ItemAnswer,
) -> Option<ListedEntry> {
    queue
        .waiting_list(agent_id)
        .ok()?
        .entries
        .into_iter()
        .find(|entry| entry.entry_id.as_uuid_text() == answer.entry)
}

fn quoted_json(answer: &ItemAnswer) -> Option<Value> {
    let kind = answer.quoted_kind.as_deref()?;
    let at = answer.quoted_at?;
    Some(json!({ "kind": kind, "at": at.as_unix_millis() }))
}

#[cfg(test)]
#[path = "needs_you_answers.tests.rs"]
mod tests;
