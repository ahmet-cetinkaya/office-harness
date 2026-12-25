// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use kernel::Timestamp;
use notification_domain::{DocumentFormat, ItemDocument};
use sha2::{Digest, Sha256};

use super::SeenCopy;
use crate::common::errors::NotificationApplicationError;
use crate::common::interfaces::{ConfirmationStore, DocumentFiles, NeedsYouStore};

/// The most bytes that the kept copies of one office have together
/// (0107/FR-002).
pub const OFFICE_TOTAL_BYTES: u64 = 100_000_000;

/// A document to keep. The secret values in its name and its content are
/// replaced before it comes here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewDocument {
    pub name: String,
    pub format: DocumentFormat,
    pub content: String,
    pub copied_at: Timestamp,
    /// The id of the kept copy that this one takes the place of. It counts
    /// for the office total no more.
    pub replaces: Option<String>,
}

/// Why a document was not kept.
#[derive(Debug, PartialEq, Eq)]
pub enum KeepError {
    /// The copies of the office would be larger than `OFFICE_TOTAL_BYTES`.
    OfficeTotal,
    Storage(NotificationApplicationError),
}

impl From<NotificationApplicationError> for KeepError {
    fn from(error: NotificationApplicationError) -> Self {
        Self::Storage(error)
    }
}

fn fingerprint_of(content: &[u8]) -> String {
    hex::encode(Sha256::digest(content))
}

fn no_text_failure() -> NotificationApplicationError {
    NotificationApplicationError::Storage {
        message: "a kept document is no UTF-8 text".to_owned(),
        is_disk_failure: false,
    }
}

/// The kept copies of the documents of the Needs you items (0107/FR-003).
///
/// A file belongs to the office only while an item names it. A copy that was
/// just written has no item yet, so its `KeptCopy` keeps it until then.
#[derive(Clone)]
pub struct KeptDocuments {
    pub(super) shelf: Arc<Shelf>,
}

pub(super) struct Shelf {
    files: Arc<dyn DocumentFiles>,
    items: Arc<dyn NeedsYouStore>,
    confirmations: Arc<dyn ConfirmationStore>,
    /// The id and the size of each copy whose `KeptCopy` still lives. Held
    /// while files and rows are compared, so no copy goes in between.
    in_hand: Mutex<HashMap<String, u64>>,
    /// What the window got of each document, by id. An entry stays until the
    /// office stops: a decision is recorded after its item left Needs you, and
    /// an entry is some 100 bytes for a document that the person opened.
    seen: Mutex<HashMap<String, SeenCopy>>,
}

impl Shelf {
    fn in_hand(&self) -> MutexGuard<'_, HashMap<String, u64>> {
        // Each change of the map is one step, so a panic leaves it whole.
        self.in_hand.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The documents of the items that Needs you shows.
    fn named(&self) -> Result<Vec<ItemDocument>, NotificationApplicationError> {
        let of_reports = self
            .items
            .list()?
            .into_iter()
            .filter_map(|item| item.report?.document);
        let of_requests = self
            .confirmations
            .list_open()?
            .into_iter()
            .filter_map(|item| item.document);
        Ok(of_reports.chain(of_requests).collect())
    }

    pub(super) fn text_of(
        &self,
        document_id: &str,
    ) -> Result<Option<String>, NotificationApplicationError> {
        self.files
            .read(document_id)?
            .map(|content| String::from_utf8(content).map_err(|_| no_text_failure()))
            .transpose()
    }

    /// The text of a copy, or `None` after the removal of one that is no
    /// text: nobody can use it, and it could hold a value that no change of a
    /// secret reaches. A read that fails removes nothing, because the next
    /// one can succeed.
    fn text_or_removal(
        &self,
        document_id: &str,
        report_removal: &dyn Fn(&NotificationApplicationError),
    ) -> Result<Option<String>, NotificationApplicationError> {
        let Some(content) = self.files.read(document_id)? else {
            return Ok(None);
        };
        if let Ok(text) = String::from_utf8(content) {
            return Ok(Some(text));
        }
        self.files.remove(document_id)?;
        report_removal(&no_text_failure());
        Ok(None)
    }

    /// The document after `replaced` ran over its name and its file, which
    /// is written before the row; `None` when nothing changed.
    fn with_replaced_values(
        &self,
        document: &ItemDocument,
        replaced: &dyn Fn(&str) -> String,
        report_removal: &dyn Fn(&NotificationApplicationError),
    ) -> Result<Option<ItemDocument>, NotificationApplicationError> {
        let mut changed = document.clone();
        changed.name = replaced(&document.name);
        // The file of an item that left Needs you is gone; its name is not.
        if let Some(text) = self.text_or_removal(&document.id, report_removal)? {
            let new_text = replaced(&text);
            if new_text != text {
                self.files.write(&document.id, new_text.as_bytes())?;
            }
            changed.size = new_text.len() as u64;
            changed.fingerprint = fingerprint_of(new_text.as_bytes());
        }
        Ok((changed != *document).then_some(changed))
    }

    pub(super) fn is_named(&self, document_id: &str) -> Result<bool, NotificationApplicationError> {
        Ok(self
            .named()?
            .iter()
            .any(|document| document.id == document_id))
    }
}

/// A written copy. Store the item that names it, then drop this: a copy that
/// no item names goes with it.
#[must_use = "the copy goes when this is dropped before an item names it"]
pub struct KeptCopy {
    shelf: Arc<Shelf>,
    document: ItemDocument,
}

impl KeptCopy {
    #[must_use]
    pub const fn document(&self) -> &ItemDocument {
        &self.document
    }
}

impl Drop for KeptCopy {
    fn drop(&mut self) {
        let mut in_hand = self.shelf.in_hand();
        in_hand.remove(&self.document.id);
        // A failure leaves a file that no item names; the next clean-up takes
        // it.
        if matches!(self.shelf.is_named(&self.document.id), Ok(false)) {
            let _unremoved = self.shelf.files.remove(&self.document.id);
        }
    }
}

impl KeptDocuments {
    #[must_use]
    pub fn new(
        files: Arc<dyn DocumentFiles>,
        items: Arc<dyn NeedsYouStore>,
        confirmations: Arc<dyn ConfirmationStore>,
    ) -> Self {
        Self {
            shelf: Arc::new(Shelf {
                files,
                items,
                confirmations,
                in_hand: Mutex::default(),
                seen: Mutex::default(),
            }),
        }
    }

    /// Writes the copy whole.
    ///
    /// # Errors
    /// `OfficeTotal` when it does not fit, `Storage`. Nothing is kept then.
    pub fn keep(&self, new: NewDocument) -> Result<KeptCopy, KeepError> {
        let content = new.content.as_bytes();
        let size = content.len() as u64;
        let mut in_hand = self.shelf.in_hand();
        let named: u64 = self
            .shelf
            .named()?
            .iter()
            .filter(|document| new.replaces.as_ref() != Some(&document.id))
            // A copy in hand may have its item already; it counts once.
            .filter(|document| !in_hand.contains_key(&document.id))
            .map(|document| document.size)
            .sum();
        if named + in_hand.values().sum::<u64>() + size > OFFICE_TOTAL_BYTES {
            return Err(KeepError::OfficeTotal);
        }
        let document = ItemDocument::new(
            new.name,
            new.format,
            size,
            fingerprint_of(content),
            new.copied_at,
        );
        if let Err(error) = self.shelf.files.write(&document.id, content) {
            // The file may stand whole when only its last step failed.
            let _unremoved = self.shelf.files.remove(&document.id);
            return Err(error.into());
        }
        in_hand.insert(document.id.clone(), size);
        drop(in_hand);
        Ok(KeptCopy {
            shelf: Arc::clone(&self.shelf),
            document,
        })
    }

    /// The content of a copy that an item in Needs you names, or `None` when
    /// no item names it or its file is gone.
    ///
    /// # Errors
    /// `Storage`, also when the file is no text.
    pub fn read(&self, document_id: &str) -> Result<Option<String>, NotificationApplicationError> {
        if !self.shelf.is_named(document_id)? {
            return Ok(None);
        }
        self.shelf.text_of(document_id)
    }

    /// What the person's window got of the document, also after its item left
    /// Needs you.
    #[must_use]
    pub fn seen(&self, document_id: &str) -> SeenCopy {
        self.seen_copies()
            .get(document_id)
            .cloned()
            .unwrap_or(SeenCopy::NotOpened)
    }

    pub(super) fn note_seen(&self, document_id: &str, seen: SeenCopy) {
        self.seen_copies().insert(document_id.to_owned(), seen);
    }

    fn seen_copies(&self) -> MutexGuard<'_, HashMap<String, SeenCopy>> {
        // Each change of the map is one step, so a panic leaves it whole.
        self.shelf
            .seen
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Runs `replaced` over every kept copy, its name, and the choices of the
    /// reports (0107/FR-004). How many of these texts changed. The caller lets
    /// no copy be taken and no item be written meanwhile.
    ///
    /// A copy that is no text is removed, and `report_removal` gets
    /// the cause. Its item stays and has a missing document then.
    ///
    /// # Errors
    /// `Storage`. The texts before the failure stay replaced.
    pub fn replace_values(
        &self,
        replaced: &dyn Fn(&str) -> String,
        report_removal: &dyn Fn(&NotificationApplicationError),
    ) -> Result<usize, NotificationApplicationError> {
        let mut changed_texts = 0;
        for mut item in self.shelf.items.list()? {
            let Some(report) = item.report.as_mut() else {
                continue;
            };
            let choices: Vec<String> = report.choices.iter().map(|text| replaced(text)).collect();
            let has_new_choices = choices != report.choices;
            let new_document = report
                .document
                .as_ref()
                .map(|document| {
                    self.shelf
                        .with_replaced_values(document, replaced, report_removal)
                })
                .transpose()?
                .flatten();
            if !has_new_choices && new_document.is_none() {
                continue;
            }
            changed_texts += usize::from(has_new_choices) + usize::from(new_document.is_some());
            report.choices = choices;
            if new_document.is_some() {
                report.document = new_document;
            }
            self.shelf.items.save(&item)?;
        }
        for (item_id, document) in self.shelf.confirmations.list_documents()? {
            let new_document =
                self.shelf
                    .with_replaced_values(&document, replaced, report_removal)?;
            if let Some(new_document) = new_document {
                self.shelf
                    .confirmations
                    .set_document(&item_id, &new_document)?;
                changed_texts += 1;
            }
        }
        Ok(changed_texts)
    }

    /// Removes each file that no item names: at the start, and after an item
    /// left Needs you or got another document. How many went.
    ///
    /// # Errors
    /// `Storage`. When the rows cannot be read, no file goes.
    pub fn clear_unnamed(&self) -> Result<usize, NotificationApplicationError> {
        let in_hand = self.shelf.in_hand();
        let kept: HashSet<String> = self
            .shelf
            .named()?
            .into_iter()
            .map(|document| document.id)
            .chain(in_hand.keys().cloned())
            .collect();
        self.shelf.files.sweep(&kept)
    }
}
