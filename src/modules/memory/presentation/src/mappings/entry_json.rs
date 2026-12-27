// SPDX-License-Identifier: AGPL-3.0-or-later

//! The answers of the memory to an agent. Each text of a writer goes out in
//! visible form (0015/FR-003).

use kernel::{visible_lines, visible_text};
use memory_application::services::{Found, ReadEntry, Saved};
use memory_domain::{Content, MemoryEntry, Proposal, WriteWay};
use serde_json::{Value, json};

use crate::handlers::{AgentCaller, NOT_AN_ORDER};

const NO_MATCH: &str = "No entry matches";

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
    }
    answer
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

fn content_json(content: &Content) -> Value {
    json!({
        "title": visible_text(&content.title),
        "text": visible_lines(&content.text),
        "kind": content.kind.as_str(),
        "source": content.source.as_deref().map(visible_text),
    })
}

fn scope_json(entry: &MemoryEntry, caller: &AgentCaller) -> Value {
    json!({
        "kind": entry.scope.kind.as_str(),
        "id": entry.scope.id,
        "name": visible_text(caller.scope_name(&entry.scope)),
    })
}
