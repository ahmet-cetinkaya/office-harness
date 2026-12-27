// SPDX-License-Identifier: AGPL-3.0-or-later

use memory_domain::Scope;

/// The text that asks an agent to review a memory (0101/FR-009). The office
/// fixes it, and it holds no text of any entry.
#[must_use]
pub fn review_request_text(scope: &Scope) -> String {
    let kind = scope.kind.as_str();
    let id = &scope.id;
    format!(
        "Please review the memory of the {kind} {id}. Read its entries with memory.search (scope: \
         {{\"kind\": \"{kind}\", \"id\": \"{id}\"}}) and memory.get. Look for entries that are \
         wrong, out of date, or there twice. Propose better words with memory.replace, an entry \
         that is missing with memory.add, and the removal of an entry with \
         memory.propose_removal. Until you are done, each of your changes waits for the person. \
         At the end, send a report of the kind done that says what you proposed."
    )
}
