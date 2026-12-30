// SPDX-License-Identifier: AGPL-3.0-or-later

//! Memory module presentation: the requests and the answers of the memory for
//! an agent and for the person. The host names the caller from the connection
//! and the place of an agent from the tree; nothing in a request says who asks.

mod contracts;
mod handlers;
mod mappings;

pub use contracts::{MeaningRequest, WantedModel, scope_in};
pub use handlers::{
    AgentCaller, AgentMemoryHandlers, ChangeHandled, Handled, KeptChange, KeptWrite, NOT_AN_ORDER,
    PersonAction, PersonChangeHandlers, PersonHandled, PersonHost, PersonMemoryHandlers,
    PersonUndoHandlers, ReviewCandidate, ReviewHost, ReviewRefusal, StorageFailure, WriteAction,
    answer_review, is_export, is_person_change, is_read, is_review, is_undo, is_write,
};
pub use mappings::{
    ExportFacts, meaning_cancelled, meaning_changed_event, meaning_json, meaning_refusal,
    memory_changed_event, memory_scope_removed_event, offers_json, review_request_text,
};
