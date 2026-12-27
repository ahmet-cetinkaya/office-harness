// SPDX-License-Identifier: AGPL-3.0-or-later

//! Memory rows to the `memory_entries` records of the export file, and back.

use std::collections::HashSet;

use backup_domain::{
    MemoryAuthor, MemoryAuthorKind, MemoryBase, MemoryChange, MemoryEntry as EntryRecord,
    MemoryKind, MemoryScope, MemoryState,
};
use kernel::{TextRedactor, Timestamp};
use memory_domain::{
    Author, AuthorKind, Content, EntryKind, EntryState, MemoryEntry, MemoryId, Proposal, Scope,
    ScopeKind, cut_to, free_title, replaced_content, title_key,
};
use memory_infrastructure::persistence::backup_store::MemoryBackupRow;

use super::{ExportRefs, ImportIds};

/// The most characters of an agent name, which the name of an author keeps
/// also after a replaced secret made it longer.
pub const AUTHOR_NAME_MAX_CHARS: usize = 64;
/// What an export writes in place of a named placeholder.
const NAMELESS_PLACEHOLDER: &str = "[secret]";
const FIRST_VERSION: u32 = 1;
/// No entry has this version, so a change of it stays out of date.
const OUTDATED_VERSION: u32 = 0;

/// The entries of the projects and teams that the file carries, each stored
/// secret value replaced.
#[must_use]
pub fn export_memory(
    rows: &[MemoryBackupRow],
    refs: &ExportRefs,
    redactor: &dyn TextRedactor,
) -> Vec<EntryRecord> {
    rows.iter()
        .filter_map(|row| {
            let scope = record_scope(&row.entry.scope, refs)?;
            Some(entry_record(row, scope, redactor))
        })
        .collect()
}

fn entry_record(
    row: &MemoryBackupRow,
    scope: MemoryScope,
    redactor: &dyn TextRedactor,
) -> EntryRecord {
    let entry = &row.entry;
    let is_active = entry.state == EntryState::Active;
    let content = shown_content(&entry.content, redactor);
    EntryRecord {
        scope,
        state: record_state(entry.state),
        title: content.title,
        text: content.text,
        kind: record_kind(content.kind),
        source: content.source,
        author: record_author(&entry.author, redactor),
        has_person_word: entry.has_person_word,
        changed_at: entry.changed_at.as_unix_millis(),
        pinned_at: entry
            .pinned_at
            .filter(|_| is_active)
            .map(Timestamp::as_unix_millis),
        changes: row
            .changes
            .iter()
            .filter(|_| is_active)
            .map(|change| change_record(change, entry.version, redactor))
            .collect(),
    }
}

fn change_record(
    change: &Proposal,
    current_version: u32,
    redactor: &dyn TextRedactor,
) -> MemoryChange {
    let content = shown_content(&change.content, redactor);
    MemoryChange {
        base: if change.base_version == current_version {
            MemoryBase::Current
        } else {
            MemoryBase::Outdated
        },
        title: content.title,
        text: content.text,
        kind: record_kind(content.kind),
        source: content.source,
        author: record_author(&change.author, redactor),
        made_at: change.made_at.as_unix_millis(),
    }
}

/// The rows with fresh ids, for a file that passed `backup_rules::memory`. An
/// entry of a team that the import leaves out is left out too. Two active
/// titles of a scope that are equal, because a secret lost its name or was
/// replaced, stay apart by a number.
#[must_use]
pub fn import_memory(
    records: &[EntryRecord],
    ids: &ImportIds,
    redactor: &dyn TextRedactor,
) -> Vec<MemoryBackupRow> {
    let mut rows: Vec<MemoryBackupRow> = records
        .iter()
        .filter_map(|record| {
            Some(entry_row(
                record,
                stored_scope(&record.scope, ids)?,
                redactor,
            ))
        })
        .collect();
    let mut taken: HashSet<(Scope, String)> = active_entries(&mut rows)
        .map(|entry| (entry.scope.clone(), title_key(&entry.content.title)))
        .collect();
    let mut named: HashSet<(Scope, String)> = HashSet::new();
    for entry in active_entries(&mut rows) {
        let key_of = |title: &str| (entry.scope.clone(), title_key(title));
        if !named.insert(key_of(&entry.content.title)) {
            let title = free_title(&entry.content.title, |key| {
                taken.contains(&(entry.scope.clone(), key.to_owned()))
            });
            taken.insert(key_of(&title));
            entry.content.title = title;
        }
    }
    rows
}

fn active_entries(rows: &mut [MemoryBackupRow]) -> impl Iterator<Item = &mut MemoryEntry> {
    rows.iter_mut()
        .map(|row| &mut row.entry)
        .filter(|entry| entry.state == EntryState::Active)
}

fn entry_row(record: &EntryRecord, scope: Scope, redactor: &dyn TextRedactor) -> MemoryBackupRow {
    let id = MemoryId::generate();
    let entry = MemoryEntry {
        id,
        scope,
        state: stored_state(record.state),
        version: FIRST_VERSION,
        content: stored_content(
            (&record.title, &record.text, record.source.as_deref()),
            record.kind,
            redactor,
        ),
        author: stored_author(&record.author, redactor),
        has_person_word: record.has_person_word,
        changed_at: Timestamp::from_unix_millis(record.changed_at),
        last_read_at: None,
        pinned_at: record.pinned_at.map(Timestamp::from_unix_millis),
    };
    let changes = record
        .changes
        .iter()
        .map(|change| Proposal {
            id: MemoryId::generate(),
            entry_id: id,
            base_version: match change.base {
                MemoryBase::Current => FIRST_VERSION,
                MemoryBase::Outdated => OUTDATED_VERSION,
            },
            content: stored_content(
                (&change.title, &change.text, change.source.as_deref()),
                change.kind,
                redactor,
            ),
            author: stored_author(&change.author, redactor),
            made_at: Timestamp::from_unix_millis(change.made_at),
            is_rejected: false,
        })
        .collect();
    MemoryBackupRow { entry, changes }
}

fn shown_content(content: &Content, redactor: &dyn TextRedactor) -> Content {
    replaced_content(content, &|text| redactor.redact_text(text))
}

fn stored_content(
    (title, text, source): (&str, &str, Option<&str>),
    kind: MemoryKind,
    redactor: &dyn TextRedactor,
) -> Content {
    let content = Content {
        title: title.trim().to_owned(),
        text: text.trim().to_owned(),
        kind: stored_kind(kind),
        source: source
            .map(str::trim)
            .filter(|source| !source.is_empty())
            .map(str::to_owned),
    };
    shown_content(&content, redactor)
}

/// The name within its limit. A placeholder that is longer than a name can be
/// goes as a whole, and an author without a name would refuse the file.
fn shown_name(name: &str, redactor: &dyn TextRedactor) -> String {
    let shown = cut_to(&redactor.redact_text(name), AUTHOR_NAME_MAX_CHARS);
    if shown.is_empty() {
        return NAMELESS_PLACEHOLDER.to_owned();
    }
    shown
}

fn record_author(author: &Author, redactor: &dyn TextRedactor) -> MemoryAuthor {
    MemoryAuthor {
        kind: match author.kind {
            AuthorKind::Person => MemoryAuthorKind::Person,
            AuthorKind::Agent => MemoryAuthorKind::Agent,
            AuthorKind::Temp => MemoryAuthorKind::Temp,
        },
        name: shown_name(&author.name, redactor),
    }
}

/// An imported author has no id: it is no agent of this office.
fn stored_author(author: &MemoryAuthor, redactor: &dyn TextRedactor) -> Author {
    Author {
        kind: match author.kind {
            MemoryAuthorKind::Person => AuthorKind::Person,
            MemoryAuthorKind::Agent => AuthorKind::Agent,
            MemoryAuthorKind::Temp => AuthorKind::Temp,
        },
        agent_id: None,
        name: shown_name(author.name.trim(), redactor),
    }
}

fn record_scope(scope: &Scope, refs: &ExportRefs) -> Option<MemoryScope> {
    match scope.kind {
        ScopeKind::Project => refs
            .projects
            .get(&scope.id)
            .cloned()
            .map(MemoryScope::Project),
        ScopeKind::Team => refs.teams.get(&scope.id).cloned().map(MemoryScope::Team),
    }
}

fn stored_scope(scope: &MemoryScope, ids: &ImportIds) -> Option<Scope> {
    match scope {
        MemoryScope::Project(reference) => ids.projects.get(reference).map(Scope::project),
        MemoryScope::Team(reference) => ids.teams.get(reference).map(Scope::team),
    }
}

const fn record_state(state: EntryState) -> MemoryState {
    match state {
        EntryState::Active => MemoryState::Active,
        EntryState::Proposed => MemoryState::Proposed,
        EntryState::Rejected => MemoryState::Rejected,
        EntryState::Archived => MemoryState::Archived,
    }
}

const fn stored_state(state: MemoryState) -> EntryState {
    match state {
        MemoryState::Active => EntryState::Active,
        MemoryState::Proposed => EntryState::Proposed,
        MemoryState::Rejected => EntryState::Rejected,
        MemoryState::Archived => EntryState::Archived,
    }
}

const fn record_kind(kind: EntryKind) -> MemoryKind {
    match kind {
        EntryKind::Fact => MemoryKind::Fact,
        EntryKind::Decision => MemoryKind::Decision,
        EntryKind::HowTo => MemoryKind::HowTo,
        EntryKind::Warning => MemoryKind::Warning,
    }
}

const fn stored_kind(kind: MemoryKind) -> EntryKind {
    match kind {
        MemoryKind::Fact => EntryKind::Fact,
        MemoryKind::Decision => EntryKind::Decision,
        MemoryKind::HowTo => EntryKind::HowTo,
        MemoryKind::Warning => EntryKind::Warning,
    }
}

#[cfg(test)]
#[path = "memory.tests.rs"]
mod tests;
