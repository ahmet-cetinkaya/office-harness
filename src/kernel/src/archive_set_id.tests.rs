// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn round_trips_through_text() {
    let set_id = ArchiveSetId::generate();
    assert_eq!(set_id.to_string().parse::<ArchiveSetId>(), Ok(set_id));
    assert_eq!(
        ArchiveSetId::from_uuid_text(&set_id.as_uuid_text()),
        Some(set_id)
    );
}

#[test]
fn rejects_text_that_is_not_a_uuid() {
    assert_eq!(
        "not-an-id".parse::<ArchiveSetId>(),
        Err(ArchiveSetIdError("not-an-id".to_owned()))
    );
    assert_eq!(ArchiveSetId::from_uuid_text("not-an-id"), None);
}
