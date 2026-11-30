// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::{Card, CardNote, CardStatus, CardTitle};

/// The fields of a card that a save changes. A field that is `None` is not
/// sent. A link is `Some(None)` when the save clears it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CardPatch {
    pub title: Option<CardTitle>,
    pub note: Option<CardNote>,
    pub status: Option<CardStatus>,
    pub project_id: Option<Option<String>>,
    pub assignee_id: Option<Option<String>>,
}

impl CardPatch {
    /// The patch without the fields that already hold the card's value, so a
    /// field that the person did not change is never checked or kept again.
    #[must_use]
    pub fn without_unchanged(self, card: &Card) -> Self {
        Self {
            title: self.title.filter(|title| *title != card.title),
            note: self.note.filter(|note| *note != card.note),
            status: self.status.filter(|status| *status != card.status),
            project_id: self.project_id.filter(|id| *id != card.project_id),
            assignee_id: self.assignee_id.filter(|id| *id != card.assignee_id),
        }
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

#[cfg(test)]
#[path = "card_patch.tests.rs"]
mod tests;
