// SPDX-License-Identifier: AGPL-3.0-or-later

//! Memory module infrastructure: the SQLite store of the entries and the
//! `memory_` migrations, and the client of a model program (0120). The host
//! opens the database file owner-only and hands the connection over.

pub mod model_program;
pub mod persistence;
