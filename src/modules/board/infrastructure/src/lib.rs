// SPDX-License-Identifier: AGPL-3.0-or-later

//! Board module infrastructure: the SQLite store of the cards, the `board_`
//! migrations, and the owner-only folder of attachment files. The host opens the database file owner-only and hands
//! the connection over.

pub mod attachments;
pub mod persistence;
