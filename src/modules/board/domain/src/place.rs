// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::{Card, CardId};

/// The place of a card in its column: "`rank` of `count`".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    /// 1-based rank by `seq` among the cards of the same status.
    pub rank: usize,
    pub count: usize,
}

/// The place of the card with `id` among `cards`; `None` when it is not there.
#[must_use]
pub fn place_of(cards: &[Card], id: CardId) -> Option<Place> {
    let status = cards.iter().find(|card| card.id == id)?.status;
    let column: Vec<&Card> = cards.iter().filter(|card| card.status == status).collect();
    let target = column.iter().find(|card| card.id == id)?;
    let rank = column.iter().filter(|card| card.seq <= target.seq).count();
    Some(Place {
        rank,
        count: column.len(),
    })
}

#[cfg(test)]
#[path = "place.tests.rs"]
mod tests;
