// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn every_generated_id_is_new() {
    assert_ne!(EntryId::generate(), EntryId::generate());
}

#[test]
fn an_id_reads_back_from_its_text() {
    let id = EntryId::generate();
    assert_eq!(EntryId::from_uuid_text(&id.as_uuid_text()), Some(id));
}

#[test]
fn text_that_is_no_uuid_is_no_id() {
    assert_eq!(EntryId::from_uuid_text("not-an-id"), None);
}
