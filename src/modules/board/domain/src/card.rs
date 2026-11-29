// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::{CardId, CardNote, CardStatus, CardTitle};

/// How many cards the board may hold.
pub const CARD_CAP: u32 = 200;

/// One task on the board. `seq` orders the cards of the board; `version`
/// starts at 1 and rises by 1 with each kept change to this card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    pub id: CardId,
    pub title: CardTitle,
    pub note: CardNote,
    pub status: CardStatus,
    pub seq: i64,
    pub version: i64,
}
