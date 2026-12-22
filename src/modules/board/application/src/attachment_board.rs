// SPDX-License-Identifier: AGPL-3.0-or-later

//! A board with in-memory attachment files, for the attachment use case
//! tests: the services over one store and one disk that a test can look at.

use std::sync::Arc;

use board_domain::{AttachmentAuthor, CardId, CardStatus, Changer};

use crate::common::errors::BoardApplicationError;
use crate::common::models::AttachmentChange;
use crate::services::{
    BeginUpload, BeginUploadInput, BoardLock, CreateCard, CreateCardInput, DeleteAttachment,
    DeleteCard, FinishUpload, WriteUploadPart,
};
use crate::test_support::{MemoryDirectory, MemoryFiles, MemoryStore};

pub const PNG_START: &[u8] = b"\x89PNG\r\n\x1a\nimage bytes";
pub const JPEG_START: &[u8] = b"\xff\xd8\xff\xe0image bytes";
pub const PDF_START: &[u8] = b"%PDF-1.7 document";
pub const ZIP_START: &[u8] = b"PK\x03\x04archive";
pub const SCRIPT: &[u8] = b"<script>alert(1)</script>";

pub struct AttachmentBoard {
    pub store: Arc<MemoryStore>,
    pub files: Arc<MemoryFiles>,
    pub begin: BeginUpload,
    pub write: WriteUploadPart,
    pub finish: FinishUpload,
    pub delete: DeleteAttachment,
    pub delete_card: DeleteCard,
    create: CreateCard,
}

impl AttachmentBoard {
    pub fn new() -> Self {
        let store = MemoryStore::shared();
        let files = MemoryFiles::shared();
        let lock = BoardLock::default();
        Self {
            begin: BeginUpload::new(store.clone(), files.clone(), lock.clone()),
            write: WriteUploadPart::new(files.clone(), lock.clone()),
            finish: FinishUpload::new(store.clone(), files.clone(), lock.clone()),
            delete: DeleteAttachment::new(store.clone(), files.clone(), lock.clone()),
            delete_card: DeleteCard::new(store.clone(), files.clone(), lock.clone()),
            create: CreateCard::new(store.clone(), MemoryDirectory::shared(), lock),
            store,
            files,
        }
    }

    pub fn card(&self, key: &str) -> CardId {
        self.create
            .run(&CreateCardInput {
                title: key.to_owned(),
                note: String::new(),
                status: CardStatus::Todo,
                project_id: None,
                assignee_id: None,
                changer: Changer::Person,
                request_key: key.to_owned(),
            })
            .expect("create")
            .card
            .id
    }

    pub fn begin_input(card_id: CardId, name: &str, size: u64) -> BeginUploadInput {
        BeginUploadInput {
            card_id,
            name: name.to_owned(),
            size,
            author: AttachmentAuthor::Person,
            required_assignee: None,
        }
    }

    /// The whole path of one file: begin, one part with all the bytes, finish.
    pub fn upload(
        &self,
        card_id: CardId,
        name: &str,
        bytes: &[u8],
    ) -> Result<AttachmentChange, BoardApplicationError> {
        let size = u64::try_from(bytes.len()).expect("size");
        let pending = self.begin.run(&Self::begin_input(card_id, name, size))?;
        self.write.run(&pending, bytes)?;
        self.finish.run(pending)
    }
}
