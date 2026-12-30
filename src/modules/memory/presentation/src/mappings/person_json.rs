// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the person reads in the Memory tab and in the tree (0101). Each text
//! goes out in visible form (0015/FR-003).

use std::collections::{HashMap, HashSet};

use kernel::{Timestamp, visible_lines, visible_text};
use memory_application::services::{EntryLinks, EntryView, Review, ScopeView};
use memory_domain::{
    Author, CheckState, Content, EntryState, EntryVersion, Flag, ListedEntry, MemoryId,
    NEAR_CAP_ENTRIES, Proposal, Scope, ScopeNews,
};
use serde_json::{Value, json};
use wire::Event;

use super::office_json::add_links;
use super::pages::{Part, page};

const CHANGED_EVENT: &str = "memory.changed";
const SCOPE_REMOVED_EVENT: &str = "memory.scope_removed";

/// The news of a scope changed.
#[must_use]
pub fn memory_changed_event(scope: &Scope, news: &ScopeNews) -> Event {
    let mut body = news_json(scope, news);
    body["newest_change"] = json!(news.newest_change);
    event(CHANGED_EVENT, body)
}

/// The project or the team of a memory was deleted.
#[must_use]
pub fn memory_scope_removed_event(scope: &Scope) -> Event {
    event(SCOPE_REMOVED_EVENT, json!({"scope": scope_json(scope)}))
}

pub(super) fn event(kind: &str, body: Value) -> Event {
    let fields = match body {
        Value::Object(fields) => fields,
        _ => serde_json::Map::new(),
    };
    Event::new(kind, fields)
}

pub(crate) fn scopes_json(scopes: &[(Scope, ScopeNews)]) -> Value {
    let rows: Vec<Value> = scopes
        .iter()
        .map(|(scope, news)| news_json(scope, news))
        .collect();
    json!({"scopes": rows})
}

/// One page of the list, in the order of the ids.
pub(crate) fn list_json(view: &ScopeView, weekly_review: &Value, after: Option<&str>) -> Value {
    let ScopeView {
        entries,
        proposals,
        news,
        flags,
        checks,
        review: _,
    } = view;
    let mut flags_of: HashMap<MemoryId, Vec<&Flag>> = HashMap::new();
    for flag in flags {
        flags_of.entry(flag.entry_id).or_default().push(flag);
    }
    let active = entries
        .iter()
        .filter(|listed| listed.entry.state == EntryState::Active)
        .count();
    let versions: HashMap<MemoryId, u32> = entries
        .iter()
        .map(|listed| (listed.entry.id, listed.entry.version))
        .collect();
    let entry_items = entries.iter().map(|listed| Part {
        key: listed.entry.id.to_string(),
        value: entry_item(
            listed,
            news.seen_change,
            flags_of.get(&listed.entry.id).map_or(&[], Vec::as_slice),
        ),
    });
    let proposal_items = proposals.iter().map(|proposal| Part {
        key: proposal.id.to_string(),
        value: proposal_item(proposal, versions.get(&proposal.entry_id).copied()),
    });
    let mut items: Vec<Part> = entry_items.chain(proposal_items).collect();
    items.sort_by(|first, second| first.key.cmp(&second.key));
    let head = json!({
        "newest_change": news.newest_change,
        "revision": news.revision,
        "counts": counts_json(view),
        "checks": checks_json(checks, active, weekly_review),
        "review": view.review.as_ref().map(review_json),
    });
    page(head, "items", items, after)
}

/// One page of an entry: its versions, the newest first, then its proposals.
/// Only the first page has the links.
pub(crate) fn entry_json(
    view: &EntryView,
    links: Option<&EntryLinks>,
    after: Option<&str>,
) -> Value {
    let entry = &view.entry;
    let mut head = content_json(&entry.content);
    head["entry_id"] = json!(entry.id.to_string());
    head["scope"] = scope_json(&entry.scope);
    head["state"] = json!(entry.state.as_str());
    head["version"] = json!(entry.version);
    head["author"] = author_json(&entry.author);
    head["changed_at"] = json!(entry.changed_at);
    head["has_person_word"] = json!(entry.has_person_word);
    head["is_pinned"] = json!(entry.pinned_at.is_some());
    head["flags"] = flags_json(view.flags.iter());
    head["last_read_at"] = json!(entry.last_read_at);
    head["revision"] = json!(view.news.revision);
    if let Some(links) = links {
        add_links(&mut head, links);
    }
    let versions = view.versions.iter().map(version_part);
    let proposals = view.proposals.iter().map(proposal_part);
    page(head, "parts", versions.chain(proposals).collect(), after)
}

fn version_part(version: &EntryVersion) -> Part {
    let mut value = content_json(&version.content);
    value["part_kind"] = json!("version");
    value["number"] = json!(version.number);
    value["author"] = author_json(&version.author);
    value["written_at"] = json!(version.written_at);
    value["has_person_word"] = json!(version.has_person_word);
    Part {
        key: format!("version-{}", version.number),
        value,
    }
}

fn proposal_part(proposal: &Proposal) -> Part {
    let mut value = content_json(&proposal.content);
    value["part_kind"] = json!("proposal");
    value["item_id"] = json!(proposal.id.to_string());
    value["action"] = json!(action_word(proposal));
    value["state"] = json!(if proposal.is_rejected {
        "rejected"
    } else {
        "waiting"
    });
    value["base_version"] = json!(proposal.base_version);
    value["reason"] = reason_json(proposal);
    value["author"] = author_json(&proposal.author);
    value["made_at"] = json!(proposal.made_at);
    Part {
        key: proposal.id.to_string(),
        value,
    }
}

fn entry_item(listed: &ListedEntry, seen_change: i64, flags: &[&Flag]) -> Value {
    let entry = &listed.entry;
    let item_kind = match entry.state {
        EntryState::Active | EntryState::Archived => "entry",
        EntryState::Proposed | EntryState::Rejected => "proposed_entry",
    };
    let is_waiting = entry.state == EntryState::Proposed;
    let marks = entry_marks(listed, seen_change, is_waiting, !flags.is_empty());
    let mut item = item(
        &ItemHead {
            item_id: entry.id,
            entry_id: entry.id,
            proposal_id: None,
            item_kind,
            state: entry.state,
            version: Some(entry.version),
            base_version: None,
            marks,
        },
        (&entry.content, &entry.author, entry.changed_at),
    );
    item["flags"] = flags_json(flags.iter().copied());
    item
}

/// The marks of an entry, in the order in which the window shows them.
pub(super) fn entry_marks(
    listed: &ListedEntry,
    seen_change: i64,
    is_waiting: bool,
    needs_look: bool,
) -> Vec<&'static str> {
    [
        (listed.entry.pinned_at.is_some(), "pinned"),
        (listed.is_new_after(seen_change), "new"),
        (listed.is_changed_after(seen_change), "changed"),
        (is_waiting, "waiting"),
        (needs_look, "needs_look"),
    ]
    .into_iter()
    .filter_map(|(is_set, mark)| is_set.then_some(mark))
    .collect()
}

fn proposal_item(proposal: &Proposal, entry_version: Option<u32>) -> Value {
    let (state, marks) = if proposal.is_rejected {
        (EntryState::Rejected, Vec::new())
    } else {
        (EntryState::Proposed, vec!["waiting"])
    };
    let mut item = item(
        &ItemHead {
            item_id: proposal.id,
            entry_id: proposal.entry_id,
            proposal_id: Some(proposal.id),
            item_kind: action_word(proposal),
            state,
            version: entry_version,
            base_version: Some(proposal.base_version),
            marks,
        },
        (&proposal.content, &proposal.author, proposal.made_at),
    );
    item["reason"] = reason_json(proposal);
    item
}

const fn action_word(proposal: &Proposal) -> &'static str {
    match proposal.removal_reason {
        Some(_) => "removal",
        None => "change",
    }
}

fn reason_json(proposal: &Proposal) -> Value {
    json!(proposal.removal_reason.as_deref().map(visible_text))
}

/// What an item of the list is, beside its words.
struct ItemHead {
    item_id: MemoryId,
    entry_id: MemoryId,
    proposal_id: Option<MemoryId>,
    item_kind: &'static str,
    state: EntryState,
    /// The current version of the entry.
    version: Option<u32>,
    base_version: Option<u32>,
    marks: Vec<&'static str>,
}

fn item(head: &ItemHead, (content, author, at): (&Content, &Author, Timestamp)) -> Value {
    let mut item = content_json(content);
    item["item_id"] = json!(head.item_id.to_string());
    item["entry_id"] = json!(head.entry_id.to_string());
    item["proposal_id"] = json!(head.proposal_id.map(|id| id.to_string()));
    item["item_kind"] = json!(head.item_kind);
    item["state"] = json!(head.state.as_str());
    item["version"] = json!(head.version);
    item["base_version"] = json!(head.base_version);
    item["author"] = author_json(author);
    item["changed_at"] = json!(at);
    item["reason"] = Value::Null;
    item["marks"] = json!(head.marks);
    item["flags"] = json!([]);
    item
}

fn counts_json(view: &ScopeView) -> Value {
    let entries_in = |state: EntryState| {
        view.entries
            .iter()
            .filter(|listed| listed.entry.state == state)
            .count()
    };
    let rejected_changes = view
        .proposals
        .iter()
        .filter(|proposal| proposal.is_rejected)
        .count();
    let flagged: HashSet<MemoryId> = view.flags.iter().map(|flag| flag.entry_id).collect();
    json!({
        "active": entries_in(EntryState::Active),
        "waiting": view.news.waiting,
        "needs_look": flagged.len(),
        "archived": entries_in(EntryState::Archived),
        "rejected": entries_in(EntryState::Rejected) + rejected_changes,
    })
}

fn review_json(review: &Review) -> Value {
    json!({
        "review_id": review.id.to_string(),
        "agent_id": review.agent_id,
        "agent_name": visible_text(&review.agent_name),
        "started_at": review.started_at,
    })
}

fn checks_json(checks: &CheckState, active: usize, weekly_review: &Value) -> Value {
    json!({
        "daily_check": checks.is_on,
        "last_check_at": checks.last_check_at,
        "sources_checked": checks.has_checked_sources,
        "is_near_cap": checks.is_on && active >= NEAR_CAP_ENTRIES,
        "weekly_review": weekly_review,
    })
}

fn flags_json<'flags>(flags: impl Iterator<Item = &'flags Flag>) -> Value {
    flags
        .map(|flag| {
            json!({
                "reason": flag.reason.as_str(),
                "other_entry_id": flag.other_entry_id.map(|id| id.to_string()),
                "found_at": flag.found_at,
            })
        })
        .collect()
}

fn news_json(scope: &Scope, news: &ScopeNews) -> Value {
    json!({
        "scope": scope_json(scope),
        "new": news.new,
        "changed": news.changed,
        "waiting": news.waiting,
    })
}

pub(super) fn scope_json(scope: &Scope) -> Value {
    json!({"kind": scope.kind.as_str(), "id": scope.id})
}

pub(crate) fn author_json(author: &Author) -> Value {
    json!({
        "kind": author.kind.as_str(),
        "id": author.agent_id,
        "name": visible_text(&author.name),
    })
}

/// The four fields of a writer. The answers for an agent use it too.
pub(crate) fn content_json(content: &Content) -> Value {
    json!({
        "title": visible_text(&content.title),
        "text": visible_lines(&content.text),
        "kind": content.kind.as_str(),
        "source": content.source.as_deref().map(visible_text),
    })
}
