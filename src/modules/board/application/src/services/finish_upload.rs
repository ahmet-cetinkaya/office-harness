// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use board_domain::{AttachmentRule, SIGNATURE_BYTES};

use super::BoardLock;
use super::attachment_room::{ensure_room, refused};
use super::begin_upload::PendingUpload;
use super::leftover_files::remove_leftover_files;
use crate::common::errors::BoardApplicationError;
use crate::common::interfaces::{AttachmentFiles, BoardStore};
use crate::common::models::{AttachmentChange, NewAttachment};

/// Checks the bytes of an upload and keeps the file.
#[derive(Clone)]
pub struct FinishUpload {
    store: Arc<dyn BoardStore>,
    files: Arc<dyn AttachmentFiles>,
    lock: BoardLock,
}

impl FinishUpload {
    #[must_use]
    pub fn new(
        store: Arc<dyn BoardStore>,
        files: Arc<dyn AttachmentFiles>,
        lock: BoardLock,
    ) -> Self {
        Self { store, files, lock }
    }

    /// Keeps the file when the card is still there, the counts still allow
    /// it, the bytes have the announced size, and their start is the type of
    /// the name. The file takes its place before the row is kept, in one
    /// board lock. When anything fails, no file and no part file of the
    /// upload stays.
    ///
    /// # Errors
    /// `AttachmentRefused` with the rule, `NotFound`, `Storage`.
    pub fn run(&self, upload: &PendingUpload) -> Result<AttachmentChange, BoardApplicationError> {
        let _guard = self.lock.acquire();
        let kept = self.keep(upload);
        if kept.is_err() {
            remove_leftover_files(&*self.files, &[upload.id]);
        }
        kept
    }

    fn keep(&self, upload: &PendingUpload) -> Result<AttachmentChange, BoardApplicationError> {
        self.store
            .get(upload.card_id)?
            .ok_or(BoardApplicationError::NotFound)?;
        ensure_room(&*self.store, upload.card_id, upload.size)?;
        if self.files.part_size(upload.id)? != upload.size {
            return Err(refused(AttachmentRule::SizeMismatch));
        }
        let start = self.files.part_start(upload.id, SIGNATURE_BYTES)?;
        if !upload.kind.content_matches(&start) {
            return Err(refused(AttachmentRule::ContentNotOfType));
        }
        self.files.commit(upload.id)?;
        self.store.add_attachment(&NewAttachment {
            id: upload.id,
            card_id: upload.card_id,
            name: upload.name.clone(),
            kind: upload.kind,
            size: upload.size,
            author: upload.author.clone(),
        })
    }
}

#[cfg(test)]
#[path = "finish_upload.tests.rs"]
mod tests;
