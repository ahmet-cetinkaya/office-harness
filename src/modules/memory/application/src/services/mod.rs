// SPDX-License-Identifier: AGPL-3.0-or-later

mod check_scopes;
mod delete_scopes;
mod entry_rules;
mod meaning_entries;
mod memory_lock;
mod office_view;
mod open_reviews;
mod person_changes;
mod person_view;
mod read_entries;
mod replace_values;
mod review_scopes;
mod save_entry;
mod scope_states;
mod undo_agent;

pub use check_scopes::{CheckScopes, SourceFolder, SourceLook};
pub use delete_scopes::{DeleteFault, DeleteQuestion, DeleteScopes};
pub use meaning_entries::{EntryToPrepare, MeaningEntries, MeaningProgress};
pub use memory_lock::MemoryLock;
pub use office_view::{
    EntryLinks, LINKED_FROM_CAP, LinkedEntry, OfficeEntries, OfficeEntry, OfficeMatches,
    OfficeScope, OfficeView, ShownLink,
};
pub use open_reviews::{Review, ReviewRequest};
pub use person_changes::{ChangedEntry, Decision, EntryAtVersion, PersonChanges};
pub use person_view::{EntryView, PersonView, ScopeView};
pub use read_entries::{
    Found, MeaningSearch, Nearest, ReadEntries, ReadEntry, SEARCH_RESULT_CAP, SearchOrder,
};
pub use replace_values::ReplaceValues;
pub use review_scopes::{ReviewScopes, Reviewer};
pub use save_entry::{AddRequest, RemovalRequest, ReplaceRequest, SaveEntry, Saved};
pub use scope_states::{QUESTION_LIMIT, ScopeStates};
pub use undo_agent::{UndoAgent, UndoFault, UndoTarget};
