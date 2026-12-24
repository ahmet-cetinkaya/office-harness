// SPDX-License-Identifier: AGPL-3.0-or-later

//! Notification module infrastructure: the SQLite store of the rows the user
//! must see, the `notification_` migrations, and the files of the kept
//! documents.

pub mod documents;
pub mod persistence;
