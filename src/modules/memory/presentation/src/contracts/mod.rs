// SPDX-License-Identifier: AGPL-3.0-or-later

mod agent_requests;
mod field_reading;
mod meaning_requests;
mod person_requests;

pub(crate) use agent_requests::{AddFields, GetFields, RemovalFields, ReplaceFields, SearchFields};
pub use meaning_requests::{MeaningRequest, WantedModel};
pub use person_requests::scope_in;
pub(crate) use person_requests::{
    CheckFields, DecideFields, EntryFields, ListFields, OfficeFields, OfficeSearchFields,
    PinFields, ReviewAgentsFields, ReviewEndFields, ReviewStartFields, SaveFields, SeenFields,
    UndoPreviewFields, UndoRunFields, check_scopes_fields, read_shown_entry,
};
