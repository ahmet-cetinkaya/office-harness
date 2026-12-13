// SPDX-License-Identifier: AGPL-3.0-or-later

//! Backup module protocol surface: the `office.export.*` and
//! `office.import.*` requests, with the chunked file transfer and the paged
//! preview and result. No answer passes `wire::MAX_FRAME_BYTES`.

mod office_errors;
mod office_handlers;
mod office_requests;

pub use office_errors::HandlerError;
pub use office_handlers::{Handled, NowMillis, OfficeBackupHandlers};
pub use office_requests::{REQUEST_PREFIXES, handles, refuse_unknown_fields};
