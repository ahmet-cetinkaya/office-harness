// SPDX-License-Identifier: AGPL-3.0-or-later

mod compaction_repository;
pub mod migrations;

pub use compaction_repository::{CompactionRepository, SharedHandle};
pub use migrations::{COMPACTION_LEDGER_TABLE, COMPACTION_SCRIPTS};
