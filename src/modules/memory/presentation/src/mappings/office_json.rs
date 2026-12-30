// SPDX-License-Identifier: AGPL-3.0-or-later

//! The memory of the whole office for the window (0119 contract). Each text
//! goes out in visible form (0015/FR-003).

use kernel::visible_text;
use memory_application::services::{
    EntryLinks, LinkedEntry, OfficeEntries, OfficeEntry, OfficeMatches, ShownLink,
};
use serde_json::{Value, json};

use super::pages::{Part, page};
use super::person_json::{author_json, entry_marks, scope_json};

/// One page of the entries, in the order of the ids.
pub(crate) fn office_json(office: &OfficeEntries, after: Option<&str>) -> Value {
    let entries = office.entries.iter().map(|shown| Part {
        key: shown.listed.entry.id.to_string(),
        value: office_entry(shown),
    });
    let head = json!({"revision": office.revision});
    page(head, "entries", entries.collect(), after)
}

pub(crate) fn matches_json(found: &OfficeMatches) -> Value {
    let entry_ids: Vec<String> = found.entry_ids.iter().map(ToString::to_string).collect();
    json!({"revision": found.revision, "entry_ids": entry_ids})
}

/// Puts the links into the head of the first page of an entry.
pub(crate) fn add_links(head: &mut Value, found: &EntryLinks) {
    head["links"] = found.links.iter().map(link_json).collect();
    head["linked_from"] = found.linked_from.iter().map(linked_json).collect();
    head["linked_from_more"] = json!(found.linked_from_more);
}

fn office_entry(shown: &OfficeEntry) -> Value {
    let entry = &shown.listed.entry;
    let links: Vec<String> = shown.links.iter().map(ToString::to_string).collect();
    json!({
        "entry_id": entry.id.to_string(),
        "scope": scope_json(&entry.scope),
        "title": visible_text(&entry.content.title),
        "kind": entry.content.kind.as_str(),
        "state": entry.state.as_str(),
        "author": author_json(&entry.author),
        "changed_at": entry.changed_at,
        "marks": entry_marks(&shown.listed, shown.seen_change, shown.is_waiting, shown.needs_look),
        "links": links,
    })
}

fn link_json(link: &ShownLink) -> Value {
    json!({
        "written": visible_text(&link.written),
        "is_self": link.is_self,
        "target": link.target.as_ref().map(linked_json),
    })
}

fn linked_json(linked: &LinkedEntry) -> Value {
    json!({
        "entry_id": linked.id.to_string(),
        "title": visible_text(&linked.title),
        "scope": scope_json(&linked.scope),
    })
}
