// SPDX-License-Identifier: AGPL-3.0-or-later

//! Memory module domain: the entries of a project or a team, their text
//! rules, the match rule of a search, the links between entries, and which
//! scopes an agent may read and write (0100, 0119), and the address, the
//! words, and the numbers of a search by meaning (0120). It knows a project and
//! a team only by their ids. No I/O.

mod access;
mod author;
mod check;
mod content;
mod embedding_model;
mod entry;
mod entry_kind;
mod entry_state;
mod invisible_characters;
mod link_targets;
mod links;
mod meaning_vector;
mod memory_id;
mod memory_rule;
mod model_address;
mod query;
mod replaced_text;
mod scope;
mod scope_news;
mod undo;

pub use access::{Place, PlaceFault, ScopeChoice, WriteWay};
pub use author::{Author, AuthorKind};
pub use check::{
    CheckState, ComparedTitle, Flag, FlagReason, NEAR_CAP_ENTRIES, SIMILAR_TITLE_CAP,
    is_unread_too_long,
};
pub use content::{
    Content, ContentDraft, REASON_MAX_CHARS, SOURCE_MAX_CHARS, TEXT_MAX_CHARS, TITLE_MAX_CHARS,
    parse_reason, title_key,
};
pub use embedding_model::{ModelProgram, Offer, OfferedModel, entry_text, query_text};
pub use entry::{
    ACTIVE_ENTRY_CAP, EntryVersion, KEPT_ARCHIVED_CAP, KEPT_REJECTED_CAP, KEPT_VERSION_CAP,
    MemoryEntry, Proposal, REPLACE_CAP, REPLACE_CAP_PERIOD_MS, WAITING_PROPOSAL_CAP_PER_AGENT,
    WAITING_PROPOSAL_CAP_PER_SCOPE,
};
pub use entry_kind::EntryKind;
pub use entry_state::EntryState;
pub use link_targets::{EarlierTitle, LinkTarget, LinkTargets};
pub use links::{COUNTED_LINK_CAP, WrittenLink, counted_links};
pub use meaning_vector::{MeaningVector, VECTOR_MAX_VALUES};
pub use memory_id::MemoryId;
pub use memory_rule::{MemoryField, MemoryRule, UnknownWord};
pub use model_address::{ADDRESS_MAX_CHARS, AddressFault, ModelAddress, Reach, ReachFault};
pub use query::{QUERY_MAX_CHARS, Query, WordMatch};
pub use replaced_text::{cut_to, free_title, replaced_content};
pub use scope::{Scope, ScopeKind};
pub use scope_news::{ListedEntry, ScopeNews};
pub use undo::{KeptEntry, KeptReason, RejectedItem, Revert, UndoPlan, UndoSource};
