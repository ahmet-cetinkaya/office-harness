// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use board_domain::{AttachmentKind, AttachmentRule, SIGNATURE_BYTES};

use super::BoardLock;
use super::attachment_room::{ensure_room, refused};
use super::begin_upload::PendingUpload;
use super::leftover_files::{discard_part_file, remove_leftover_files};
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
    /// board lock. The upload is taken by value, so it ends here. A refusal
    /// before the file takes its place removes only the part file; a row that
    /// fails after that removes the kept file too, so no file without a row
    /// stays.
    ///
    /// # Errors
    /// `AttachmentRefused` with the rule, `NotFound`, `Storage`.
    pub fn run(&self, upload: PendingUpload) -> Result<AttachmentChange, BoardApplicationError> {
        let _guard = self.lock.acquire();
        if let Err(refusal) = self.check_and_commit(&upload) {
            discard_part_file(&*self.files, upload.id);
            return Err(refusal);
        }
        self.store
            .add_attachment(&NewAttachment {
                id: upload.id,
                card_id: upload.card_id,
                name: upload.name,
                kind: upload.kind,
                size: upload.size,
                author: upload.author,
            })
            .inspect_err(|_| {
                // The sweep at the next start removes a file that stays.
                let _unremoved = remove_leftover_files(&*self.files, &[upload.id]);
            })
    }

    fn check_and_commit(&self, upload: &PendingUpload) -> Result<(), BoardApplicationError> {
        self.store
            .get(upload.card_id)?
            .ok_or(BoardApplicationError::NotFound)?;
        ensure_room(&*self.store, upload.card_id, upload.size)?;
        if self.files.part_size(upload.id)? != upload.size {
            return Err(refused(AttachmentRule::SizeMismatch));
        }
        if is_checked_by_content(upload.kind) {
            let start = self.files.part_start(upload.id, SIGNATURE_BYTES)?;
            if !upload.kind.content_matches(&start) {
                return Err(refused(AttachmentRule::ContentNotOfType));
            }
        }
        self.files.commit(upload.id)
    }
}

/// Text and zip files accept any start, so their bytes are not read.
fn is_checked_by_content(kind: AttachmentKind) -> bool {
    !matches!(kind, AttachmentKind::Text | AttachmentKind::Zip)
}

#[cfg(test)]
#[path = "finish_upload.tests.rs"]
mod tests;
