// SPDX-License-Identifier: AGPL-3.0-or-later

use memory_domain::Scope;
use serde_json::json;

/// The text that asks an agent to review a memory (0101/FR-009). The office
/// fixes it, and it holds no text of any entry. Its search is one that the
/// office takes from an agent, and leads to every entry of the scope.
#[must_use]
pub fn review_request_text(scope: &Scope) -> String {
    let kind = scope.kind.as_str();
    let id = &scope.id;
    let named = json!({format!("{kind}_id"): id});
    let search = json!({"query": "", "scope": named, "after": ""});
    format!(
        "Please review the memory of the {kind} {id}. Send memory.search with {search}. It \
         answers at most 5 entries. Send it again with the id of the last one in \"after\" until \
         it answers no entry, so that you see all of them. Read each entry with memory.get. Look \
         for entries that are wrong, out of date, or there twice. Propose better words with \
         memory.replace, an entry that is missing with memory.add and \"scope\": {named}, and the \
         removal of an entry with memory.propose_removal. Until you are done, each of your \
         changes to this memory waits for the person. At the end, send a report of the kind done that says what \
         you proposed."
    )
}
