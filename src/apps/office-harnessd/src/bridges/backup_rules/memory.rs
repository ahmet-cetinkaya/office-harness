// SPDX-License-Identifier: AGPL-3.0-or-later

//! Memory rules (0100/FR-008): the rules of an entry, its caps, and one active
//! title of a scope. The cap of waiting changes of one agent does not count
//! here, because a file names its agents without an id.

use std::collections::HashMap;

use agent_domain::value_objects::DisplayName;
use backup_domain::{MemoryAuthor, MemoryEntry, MemoryScope, MemoryState, OfficeDocument, Refusal};
use memory_domain::{
    ACTIVE_ENTRY_CAP, Content, ContentDraft, EntryKind, KEPT_ARCHIVED_CAP, KEPT_REJECTED_CAP,
    WAITING_PROPOSAL_CAP_PER_SCOPE, parse_reason, title_key,
};

use super::names::record_of;
use super::projects::name_reason;

const SECTION: &str = "memory_entries";
/// What an export writes in place of a named placeholder.
const NAMELESS_PLACEHOLDER: &str = "[secret]";
const ONLY_FOR_ACTIVE: &str = "only an active entry has this";

/// The records of one scope so far, by the cap that they count for.
#[derive(Default)]
struct ScopeCounts {
    active: usize,
    archived: usize,
    rejected: usize,
    waiting: usize,
}

/// # Errors
/// The `Refusal` of the first entry that the office would refuse.
pub fn check(document: &OfficeDocument) -> Result<(), Refusal> {
    let mut counts: HashMap<(&'static str, &str), ScopeCounts> = HashMap::new();
    let mut active_titles: HashMap<(&'static str, &str, String), usize> = HashMap::new();
    for (index, entry) in document.memory_entries.iter().enumerate() {
        let place = record_of(SECTION, index);
        check_entry(&place, entry)?;
        let (kind, reference) = scope_key(&entry.scope);
        let scope_counts = counts.entry((kind, reference)).or_default();
        scope_counts.add(entry);
        scope_counts.check(&place)?;
        // Titles that are equal only because a secret lost its name get a
        // number at the import.
        if entry.state == MemoryState::Active && !entry.title.contains(NAMELESS_PLACEHOLDER) {
            let key = (kind, reference, title_key(entry.title.trim()));
            if let Some(first) = active_titles.insert(key, index) {
                let first = record_of(SECTION, first);
                let reason = format!("same title as {first} when case is ignored");
                return Err(Refusal::new(place, "title", reason));
            }
        }
    }
    Ok(())
}

fn check_entry(place: &str, entry: &MemoryEntry) -> Result<(), Refusal> {
    check_content(
        place,
        "",
        (&entry.title, &entry.text, entry.source.as_deref()),
    )?;
    check_author(place, "author.name", &entry.author)?;
    for change in &entry.changes {
        check_content(
            place,
            "changes.",
            (&change.title, &change.text, change.source.as_deref()),
        )?;
        check_author(place, "changes.author.name", &change.author)?;
    }
    if let Some(removal) = &entry.removal {
        parse_reason(&removal.reason)
            .map_err(|rule| Refusal::new(place, "removal.reason", rule.to_string()))?;
        check_author(place, "removal.author.name", &removal.author)?;
    }
    if entry.state != MemoryState::Active {
        if entry.pinned_at.is_some() {
            return Err(Refusal::new(place, "pinned_at", ONLY_FOR_ACTIVE));
        }
        if !entry.changes.is_empty() {
            return Err(Refusal::new(place, "changes", ONLY_FOR_ACTIVE));
        }
        if entry.removal.is_some() {
            return Err(Refusal::new(place, "removal", ONLY_FOR_ACTIVE));
        }
    }
    Ok(())
}

/// The kind is known already: the file has a word for each and no other.
fn check_content(
    place: &str,
    field_start: &str,
    (title, text, source): (&str, &str, Option<&str>),
) -> Result<(), Refusal> {
    Content::parse(&ContentDraft {
        title: title.to_owned(),
        text: text.to_owned(),
        kind: EntryKind::Fact.as_str().to_owned(),
        source: source.map(str::to_owned),
    })
    .map(|_| ())
    .map_err(|rule| {
        Refusal::new(
            place,
            format!("{field_start}{}", rule.field()),
            rule.to_string(),
        )
    })
}

fn check_author(place: &str, field: &str, author: &MemoryAuthor) -> Result<(), Refusal> {
    DisplayName::parse("author name", &author.name)
        .map(|_| ())
        .map_err(|error| Refusal::new(place, field, name_reason(&error)))
}

fn scope_key(scope: &MemoryScope) -> (&'static str, &str) {
    match scope {
        MemoryScope::Project(reference) => ("project", reference),
        MemoryScope::Team(reference) => ("team", reference),
    }
}

impl ScopeCounts {
    fn add(&mut self, entry: &MemoryEntry) {
        match entry.state {
            MemoryState::Active => self.active += 1,
            MemoryState::Archived => self.archived += 1,
            MemoryState::Rejected => self.rejected += 1,
            MemoryState::Proposed => self.waiting += 1,
        }
        self.waiting += entry.changes.len() + usize::from(entry.removal.is_some());
    }

    fn check(&self, place: &str) -> Result<(), Refusal> {
        let caps = [
            (self.active, ACTIVE_ENTRY_CAP, "active entries"),
            (self.archived, KEPT_ARCHIVED_CAP, "archived entries"),
            (self.rejected, KEPT_REJECTED_CAP, "rejected entries"),
            (
                self.waiting,
                WAITING_PROPOSAL_CAP_PER_SCOPE,
                "waiting proposals",
            ),
        ];
        match caps.iter().find(|(count, cap, _)| count > cap) {
            Some((_, cap, what)) => Err(Refusal::new(
                place,
                "scope",
                format!("the project or team has more than {cap} {what}"),
            )),
            None => Ok(()),
        }
    }
}
