// SPDX-License-Identifier: AGPL-3.0-or-later

//! Board module domain: the cards of the office's task board, their four
//! statuses, the text rules of a title and a note, and the place of a card in
//! its column. No I/O.

mod board_rule;
mod card;
mod card_id;
mod card_status;
mod card_text;
mod place;

pub use board_rule::{BoardRule, NOTE_FIELD, TITLE_FIELD, TextRule};
pub use card::{CARD_CAP, Card};
pub use card_id::{CardId, CardIdError};
pub use card_status::{CardStatus, CardStatusError};
pub use card_text::{CardNote, CardTitle, NOTE_MAX_CHARS, TITLE_MAX_CHARS, validate_card_text};
pub use place::{Place, place_of};
