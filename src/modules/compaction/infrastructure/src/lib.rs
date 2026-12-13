// SPDX-License-Identifier: AGPL-3.0-or-later

//! Compaction module infrastructure: the SQLite store of the rules and runs
//! and the `compaction_` migrations. The host opens the database file
//! owner-only and hands the connection over.

pub mod persistence;
