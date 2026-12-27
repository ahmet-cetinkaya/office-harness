// SPDX-License-Identifier: AGPL-3.0-or-later

//! Backup module domain: the office export file (records, links, format
//! version, text codec), the secret placeholder rules, and the structural
//! checks of an import. No I/O, and no knowledge of any other module: the
//! host maps between these records and the rows of each module.

mod codec;
mod folders;
mod format;
mod links;
mod placeholders;
mod records;
mod refusal;
mod string_walk;
pub mod structural_checks;

pub use codec::{check_size, read, write};
pub use folders::{is_absolute_here, is_absolute_on_some_system};
pub use format::{
    CHUNK_BYTES, FORMAT_NAME, FORMAT_VERSION, MAX_FILE_BYTES, MAX_MEMORY_BYTES, MEMORY_VERSION,
    TEAM_WITHOUT_LEAD_VERSION,
};
pub use links::Link;
pub use placeholders::{
    SECRET_NAME_MAX_CHARS, count_nameless, is_named_placeholder, is_secret_name, make_nameless,
    nameless_text,
};
pub use records::{
    ARCHIVED_BY_PERSON, Agent, AgentRole, Archive, Card, CardColumn, Counts, Hold, HoldSetter,
    Maker, MemoryAuthor, MemoryAuthorKind, MemoryBase, MemoryChange, MemoryEntry, MemoryKind,
    MemoryRemoval, MemoryScope, MemoryState, NewTemp, OfficeDocument, Project, Repeat, RepeatKind,
    Schedule, Settings, Target, Task, TaskSession, Team, Template, TemplateKind, UnixMillis,
};
pub use refusal::Refusal;

#[cfg(test)]
#[path = "golden_fixture.tests.rs"]
mod golden_fixture_tests;
#[cfg(test)]
mod test_support;
