// SPDX-License-Identifier: AGPL-3.0-or-later

//! Usage module infrastructure: the SQLite store of the usage history and the
//! `usage_` migrations, the incremental reader of a conversation record, and
//! the parser of status line data. The host opens the database file
//! owner-only and hands the connection over.

pub mod persistence;
pub mod record_reader;
pub mod status_line;
