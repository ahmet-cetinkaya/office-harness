// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use board_domain::{
    AttachmentAuthor, AttachmentId, AttachmentKind, AttachmentName, AttachmentRule, CardId,
};

use super::BoardLock;
use super::attachment_room::{ensure_room, refused};
use crate::common::errors::BoardApplicationError;
use crate::common::interfaces::{AttachmentFiles, BoardStore};

/// A file that the person or an agent wants to attach, before any byte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BeginUploadInput {
    pub card_id: CardId,
    pub name: String,
    pub size: u64,
    pub author: AttachmentAuthor,
}

/// An upload that passed the checks before the bytes: the id under which its
/// part file waits, and what the finish must find again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingUpload {
    pub id: AttachmentId,
    pub card_id: CardId,
    pub name: AttachmentName,
    pub kind: AttachmentKind,
    pub size: u64,
    pub author: AttachmentAuthor,
}

/// Checks a file against the rules that need no byte and makes its part file.
#[derive(Clone)]
pub struct BeginUpload {
    store: Arc<dyn BoardStore>,
    files: Arc<dyn AttachmentFiles>,
    lock: BoardLock,
}

impl BeginUpload {
    #[must_use]
    pub fn new(
        store: Arc<dyn BoardStore>,
        files: Arc<dyn AttachmentFiles>,
        lock: BoardLock,
    ) -> Self {
        Self { store, files, lock }
    }

    /// Keeps nothing and makes no file unless the name, the type, the size,
    /// and the counts of the card and the office all allow the file.
    ///
    /// # Errors
    /// `AttachmentRefused` with the rule, `NotFound`, `Storage`.
    pub fn run(&self, input: &BeginUploadInput) -> Result<PendingUpload, BoardApplicationError> {
        let name = AttachmentName::parse(&input.name).map_err(refused)?;
        let kind = name
            .kind()
            .ok_or_else(|| refused(AttachmentRule::TypeNotAllowed))?;
        let _guard = self.lock.acquire();
        self.store
            .get(input.card_id)?
            .ok_or(BoardApplicationError::NotFound)?;
        ensure_room(&*self.store, input.card_id, input.size)?;
        let id = AttachmentId::generate();
        self.files.start(id)?;
        Ok(PendingUpload {
            id,
            card_id: input.card_id,
            name,
            kind,
            size: input.size,
            author: input.author.clone(),
        })
    }
}

#[cfg(test)]
#[path = "begin_upload.tests.rs"]
mod tests;
