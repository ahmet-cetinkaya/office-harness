// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{Timestamp, visible_lines, visible_text};
use memory_application::services::ScopeView;
use memory_domain::{EntryState, MemoryEntry, Scope};
use serde_json::{Value, json};

use super::pages::{Part, page};

/// What the host knows and the memory does not.
pub struct ExportFacts<'host> {
    pub now: Timestamp,
    /// The day of a time where the person is, as "2026-12-27".
    pub day_of: &'host dyn Fn(Timestamp) -> String,
    /// Writes each secret as "[secret]", without its name (0026/FR-015).
    pub without_secrets: &'host dyn Fn(&str) -> String,
}

/// One page of the files of an export: one for each active entry, in the order
/// of the ids. No name holds a word of a writer.
pub(crate) fn export_json(
    (scope, scope_name): (&Scope, &str),
    view: &ScopeView,
    facts: &ExportFacts<'_>,
    after: Option<&str>,
) -> Value {
    let mut entries: Vec<&MemoryEntry> = view
        .entries
        .iter()
        .map(|listed| &listed.entry)
        .filter(|entry| entry.state == EntryState::Active)
        .collect();
    entries.sort_by_key(|entry| entry.id);
    let files = entries
        .into_iter()
        .map(|entry| Part {
            key: entry.id.to_string(),
            value: json!({
                "name": format!("{}-{}.md", entry.content.kind.as_str(), entry.id),
                "text": (facts.without_secrets)(&file_text(entry, scope_name, facts)),
            }),
        })
        .collect();
    let day = (facts.day_of)(facts.now);
    let head = json!({
        "folder_name": format!("memory-{}-{}-{day}", scope.kind.as_str(), safe_name(&scope.id)),
        "revision": view.news.revision,
    });
    page(head, "files", files, after)
}

fn file_text(entry: &MemoryEntry, scope_name: &str, facts: &ExportFacts<'_>) -> String {
    let content = &entry.content;
    // No name is replaced on its way here, and the shown form of one can hide
    // a value from the last replacement.
    let name = |name: &str| visible_text(&(facts.without_secrets)(name));
    let source = content
        .source
        .as_deref()
        .map_or_else(String::new, |source| {
            format!("- Source: {}\n", visible_text(source))
        });
    format!(
        "# {}\n\n- Kind: {}\n- Scope: {} {}\n- Author: {} ({})\n- Date: {}\n{source}\n{}\n",
        visible_text(&content.title),
        content.kind.as_str(),
        entry.scope.kind.as_str(),
        name(scope_name),
        name(&entry.author.name),
        entry.author.kind.as_str(),
        (facts.day_of)(entry.changed_at),
        visible_lines(&content.text),
    )
}

/// An id is a UUID; what a request sends in its place names no other folder.
fn safe_name(id: &str) -> String {
    id.chars()
        .filter(|character| character.is_ascii_alphanumeric() || *character == '-')
        .collect()
}
