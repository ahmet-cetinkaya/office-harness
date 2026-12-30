// SPDX-License-Identifier: AGPL-3.0-or-later

//! The answers of the memory to an agent. Each text of a writer goes out in
//! visible form (0015/FR-003).

use kernel::visible_text;
use memory_application::services::{Found, Nearest, ReadEntry, Saved};
use memory_domain::{MemoryEntry, Proposal, WriteWay};
use serde_json::{Value, json};

use super::person_json::content_json;
use crate::handlers::{AgentCaller, NOT_AN_ORDER};

const NO_MATCH: &str = "No entry matches";
const BY_SOME_WORDS: &str = "No entry has every word. These have some of them.";
const BY_MEANING: &str =
    "No entry has every word. These may be near in meaning, or have some of the words.";

pub(crate) fn found_json(found: &Found, caller: &AgentCaller) -> Value {
    let entries: Vec<Value> = found
        .entries
        .iter()
        .map(|entry| {
            json!({
                "id": entry.id.to_string(),
                "title": visible_text(&entry.content.title),
                "kind": entry.content.kind.as_str(),
                "scope": scope_json(entry, caller),
                "changed_at": entry.changed_at,
                "author_kind": entry.author.kind.as_str(),
                "has_person_word": entry.has_person_word,
            })
        })
        .collect();
    let mut answer = json!({"note": NOT_AN_ORDER, "entries": entries, "more": found.more});
    if entries.is_empty() {
        answer["message"] = json!(NO_MATCH);
    } else if let Some(message) = nearest_message(found) {
        answer["message"] = json!(message);
    }
    answer
}

/// Tells the agent that entries without every word are in the answer.
fn nearest_message(found: &Found) -> Option<String> {
    match found.nearest {
        Nearest::None => None,
        Nearest::BySomeWords => Some(BY_SOME_WORDS.to_owned()),
        Nearest::ByMeaning { without_every_word } if without_every_word == found.entries.len() => {
            Some(BY_MEANING.to_owned())
        }
        Nearest::ByMeaning { without_every_word } => Some(format!(
            "{without_every_word} of these do not have every word. They may be near in meaning."
        )),
    }
}

pub(crate) fn read_json(read: &ReadEntry, caller: &AgentCaller) -> Value {
    let entry = &read.entry;
    let mut shown = content_json(&entry.content);
    shown["id"] = json!(entry.id.to_string());
    shown["scope"] = scope_json(entry, caller);
    shown["author_name"] = json!(visible_text(&entry.author.name));
    shown["author_kind"] = json!(entry.author.kind.as_str());
    shown["changed_at"] = json!(entry.changed_at);
    shown["state"] = json!(entry.state.as_str());
    shown["version"] = json!(entry.version);
    shown["has_person_word"] = json!(entry.has_person_word);
    let own_proposals: Vec<Value> = read.own_proposals.iter().map(proposal_json).collect();
    json!({"note": NOT_AN_ORDER, "entry": shown, "own_proposals": own_proposals})
}

pub(crate) fn saved_json(saved: &Saved) -> Value {
    let status = match saved.way {
        WriteWay::AtOnce => "active",
        WriteWay::ForThePerson => "waits_for_person",
    };
    json!({"id": saved.entry_id.to_string(), "version": saved.version, "status": status})
}

fn proposal_json(proposal: &Proposal) -> Value {
    let mut shown = content_json(&proposal.content);
    shown["state"] = json!(if proposal.is_rejected {
        "rejected"
    } else {
        "waiting"
    });
    shown["base_version"] = json!(proposal.base_version);
    shown["made_at"] = json!(proposal.made_at);
    shown
}

fn scope_json(entry: &MemoryEntry, caller: &AgentCaller) -> Value {
    json!({
        "kind": entry.scope.kind.as_str(),
        "id": entry.scope.id,
        "name": visible_text(caller.scope_name(&entry.scope)),
    })
}
