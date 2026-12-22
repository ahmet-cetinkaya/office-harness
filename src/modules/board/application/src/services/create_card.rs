// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use board_domain::{
    BoardRule, CARD_CAP, CardId, CardNote, CardStatus, CardTitle, Changer, TextRule,
    validate_card_text,
};

use super::BoardLock;
use super::link_check::missing_links;
use crate::common::errors::BoardApplicationError;
use crate::common::interfaces::{BoardStore, OfficeDirectory};
use crate::common::models::{CardSummary, NewCard};

pub const REQUEST_KEY_FIELD: &str = "request_key";
pub const REQUEST_KEY_MAX_CHARS: usize = 128;

/// The fields the person saves for a new card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateCardInput {
    pub title: String,
    pub note: String,
    pub status: CardStatus,
    pub project_id: Option<String>,
    pub assignee_id: Option<String>,
    pub changer: Changer,
    pub request_key: String,
}

/// The card that the save kept, or that an earlier save with the same key kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Created {
    pub card: CardSummary,
    pub repeated: bool,
}

/// Keeps a new card at the last place of its column.
#[derive(Clone)]
pub struct CreateCard {
    store: Arc<dyn BoardStore>,
    directory: Arc<dyn OfficeDirectory>,
    lock: BoardLock,
}

impl CreateCard {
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

    /// A key that the store already holds answers with that card, whatever the
    /// other fields say, and keeps nothing again, so a repeated save keeps one
    /// card. Otherwise nothing is kept unless every field meets its rule, the
    /// project and the assignee exist in the office, and the board holds fewer
    /// cards than the cap.
    ///
    /// # Errors
    /// `Invalid`, `CapReached`, `Storage`.
    pub fn run(&self, input: &CreateCardInput) -> Result<Created, BoardApplicationError> {
        if let Some(rule) = request_key_rule(&input.request_key) {
            return Err(BoardApplicationError::Invalid(vec![rule]));
        }
        let _guard = self.lock.acquire();
        if let Some(card) = self.store.find_by_key(&input.request_key)? {
            return Ok(Created {
                card: card.into(),
                repeated: true,
            });
        }
        let (title, note) = self.checked_text_and_links(input)?;
        if self.store.count()? >= CARD_CAP {
            return Err(BoardApplicationError::CapReached { cap: CARD_CAP });
        }
        let card = self.store.insert(&NewCard {
            id: CardId::generate(),
            title,
            note,
            status: input.status,
            project_id: input.project_id.clone(),
            assignee_id: input.assignee_id.clone(),
            changer: input.changer.clone(),
            request_key: input.request_key.clone(),
        })?;
        Ok(Created {
            card: card.into(),
            repeated: false,
        })
    }
}

impl CreateCard {
    /// The title and the note as kept, or every failing field at once: the
    /// text rules and the links that name nothing in the office.
    fn checked_text_and_links(
        &self,
        input: &CreateCardInput,
    ) -> Result<(CardTitle, CardNote), BoardApplicationError> {
        let text = validate_card_text(&input.title, &input.note);
        let mut rules = text.as_ref().err().cloned().unwrap_or_default();
        rules.extend(missing_links(
            &*self.directory,
            input.project_id.as_deref(),
            input.assignee_id.as_deref(),
        )?);
        match text {
            Ok(parsed) if rules.is_empty() => Ok(parsed),
            _ => Err(BoardApplicationError::Invalid(rules)),
        }
    }
}

pub(super) fn request_key_rule(request_key: &str) -> Option<BoardRule> {
    let rule = if request_key.trim().is_empty() {
        TextRule::Blank
    } else if request_key.chars().count() > REQUEST_KEY_MAX_CHARS {
        TextRule::TooLong {
            max: REQUEST_KEY_MAX_CHARS,
        }
    } else {
        return None;
    };
    Some(BoardRule {
        field: REQUEST_KEY_FIELD,
        rule,
    })
}

#[cfg(test)]
#[path = "create_card.tests.rs"]
mod tests;
