// SPDX-License-Identifier: AGPL-3.0-or-later

//! Card rules: the title and note rules of the board. The number of cards
//! against the board cap is a structural check of the file.

use backup_domain::{OfficeDocument, Refusal};
use board_domain::{CardNote, CardTitle};

use super::names::record_of;

const SECTION: &str = "cards";

/// # Errors
/// The `Refusal` of the first card that the office would refuse.
pub fn check(document: &OfficeDocument) -> Result<(), Refusal> {
    for (index, card) in document.cards.iter().enumerate() {
        let place = record_of(SECTION, index);
        CardTitle::parse(&card.title)
            .map_err(|rule| Refusal::new(&place, "title", rule.to_string()))?;
        CardNote::parse(&card.note)
            .map_err(|rule| Refusal::new(&place, "note", rule.to_string()))?;
    }
    Ok(())
}
