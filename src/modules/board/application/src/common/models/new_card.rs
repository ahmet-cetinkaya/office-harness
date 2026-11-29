// SPDX-License-Identifier: AGPL-3.0-or-later

use board_domain::{CardId, CardNote, CardStatus, CardTitle, Changer};

/// A card to keep. The store gives it the next `seq`, version 1, and
/// revision 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewCard {
    pub id: CardId,
    pub title: CardTitle,
    pub note: CardNote,
    pub status: CardStatus,
    pub project_id: Option<String>,
    pub assignee_id: Option<String>,
    pub changer: Changer,
    /// Made by the window when its form opened; one key keeps one card.
    pub request_key: String,
}
