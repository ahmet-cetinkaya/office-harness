// SPDX-License-Identifier: AGPL-3.0-or-later

//! Board module infrastructure: the SQLite store of the cards and the
//! `board_` migrations. The host opens the database file owner-only and hands
//! the connection over.

pub mod persistence;
