// SPDX-License-Identifier: AGPL-3.0-or-later

//! Board module protocol surface: the `board.*` requests, their JSON forms,
//! and the `board.card_changed` and `board.card_deleted` events. A card on the
//! wire never carries its note except in the answer of `board.get`.

pub mod contracts;
pub mod handlers;
pub mod mappings;

pub use contracts::refuse_unknown_fields;
pub use handlers::{
    BoardHandlers, BoardUseCases, Cleared, Handled, HandlerError, REQUEST_PREFIX, Requester,
};
pub use mappings::{
    card_changed_event, card_deleted_event, card_json, card_summary_for_window_json,
    card_summary_json, changer_json, rules_json,
};
