// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::{OfficeDocument, codec};

pub const FIXTURE: &str = include_str!("../tests/fixtures/office-v1.json");
pub const MEMORY_FIXTURE: &str = include_str!("../tests/fixtures/office-v3.json");
pub const TEAM_WITHOUT_LEAD_FIXTURE: &str = include_str!("../tests/fixtures/office-v2.json");

/// A check time after every time field of the fixture.
pub const NOW_MS: i64 = 1_800_000_000_000;

/// The golden fixture, parsed.
pub fn sample() -> OfficeDocument {
    codec::read(FIXTURE.as_bytes()).expect("the golden fixture reads")
}

/// The text of a document with its counts refreshed.
pub fn text_of(mut document: OfficeDocument) -> String {
    document.refresh_counts();
    codec::write(&document).expect("the document is written")
}
