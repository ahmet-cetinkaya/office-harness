// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use board_domain::{CardId, CardPatch, CardStatus, Changer, validate_optional_card_text};

use super::BoardLock;
use super::link_check::missing_links;
use crate::common::errors::BoardApplicationError;
use crate::common::interfaces::{BoardStore, OfficeDirectory};
use crate::common::models::CardSummary;

/// The fields that a save sends, with the version the sender last saw. A field
/// that is `None` is not sent; a link that is `Some(None)` is cleared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateCardInput {
    pub id: CardId,
    pub expected_version: i64,
    pub title: Option<String>,
    pub note: Option<String>,
    pub status: Option<CardStatus>,
    pub project_id: Option<Option<String>>,
    pub assignee_id: Option<Option<String>>,
    pub changer: Changer,
}

/// The card after the save, and whether the save changed anything.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Updated {
    pub card: CardSummary,
    pub changed: bool,
}

/// Edits a card. Only the fields that the save sends and that differ from the
/// card are checked and kept.
#[derive(Clone)]
pub struct UpdateCard {
    store: Arc<dyn BoardStore>,
    directory: Arc<dyn OfficeDirectory>,
    lock: BoardLock,
}

impl UpdateCard {
    #[must_use]
    pub fn new(
        store: Arc<dyn BoardStore>,
        directory: Arc<dyn OfficeDirectory>,
        lock: BoardLock,
    ) -> Self {
        Self {
            store,
            directory,
            lock,
        }
    }

    /// The version is checked first, so a save of a card that is not at the
    /// version the sender saw (it changed, or the sender names a version the
    /// card never had) is refused with the card as it is now. Then every
    /// failing field is named at once: a text that breaks its rules, and a
    /// project or an assignee that is set to something that does not exist.
    /// A field that holds the card's value is dropped before the links are
    /// checked, so a link that went away and was not touched never blocks a
    /// save. A status change takes the last place of the new column.
    ///
    /// # Errors
    /// `NotFound`, `Conflict`, `Invalid`, `Storage`.
    pub fn run(&self, input: UpdateCardInput) -> Result<Updated, BoardApplicationError> {
        let _guard = self.lock.acquire();
        let card = self
            .store
            .get(input.id)?
            .ok_or(BoardApplicationError::NotFound)?;
        if card.version != input.expected_version {
            return Err(BoardApplicationError::Conflict {
                current: Box::new(card.into()),
            });
        }
        let (text_rules, title, note) =
            match validate_optional_card_text(input.title.as_deref(), input.note.as_deref()) {
                Ok((title, note)) => (Vec::new(), title, note),
                Err(rules) => (rules, None, None),
            };
        let patch = CardPatch {
            title,
            note,
            status: input.status,
            project_id: input.project_id,
            assignee_id: input.assignee_id,
        }
        .without_unchanged(&card);
        let mut rules = text_rules;
        rules.extend(missing_links(
            &*self.directory,
            patch.project_id.as_ref().and_then(|id| id.as_deref()),
            patch.assignee_id.as_ref().and_then(|id| id.as_deref()),
        )?);
        if !rules.is_empty() {
            return Err(BoardApplicationError::Invalid(rules));
        }
        if patch.is_empty() {
            return Ok(Updated {
                card: card.into(),
                changed: false,
            });
        }
        let updated = self
            .store
            .update(input.id, &patch, &input.changer)?
            .ok_or(BoardApplicationError::NotFound)?;
        Ok(Updated {
            card: updated.into(),
            changed: true,
        })
    }
}

#[cfg(test)]
#[path = "update_card.tests.rs"]
mod tests;
