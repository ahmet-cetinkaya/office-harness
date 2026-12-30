// SPDX-License-Identifier: AGPL-3.0-or-later

mod meaning_store;
mod memory_store;

pub use meaning_store::{
    MeaningSetting, MeaningStore, ModelChoice, PreparedCount, PreparedEntry, TextMark,
};
pub use memory_store::{CheckResult, CheckedEntry, EntryStep, MemoryStore, UnseenSource};
