// SPDX-License-Identifier: AGPL-3.0-or-later

mod agent_requests;
mod field_reading;
mod person_requests;

pub(crate) use agent_requests::{AddFields, GetFields, ReplaceFields, SearchFields};
pub(crate) use person_requests::{
    DecideFields, EntryFields, ListFields, PinFields, SaveFields, SeenFields, check_scopes_fields,
    read_shown_entry,
};
