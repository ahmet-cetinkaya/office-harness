// SPDX-License-Identifier: AGPL-3.0-or-later

mod memory_lock;
mod read_entries;
mod replace_values;
mod save_entry;

pub use memory_lock::MemoryLock;
pub use read_entries::{Found, ReadEntries, ReadEntry, SEARCH_RESULT_CAP};
pub use replace_values::ReplaceValues;
pub use save_entry::{AddRequest, ReplaceRequest, SaveEntry, Saved};
