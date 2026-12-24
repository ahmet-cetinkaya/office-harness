// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use kernel::Timestamp;
use notification_domain::{DocumentFormat, ItemDocument};
use sha2::{Digest, Sha256};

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

/// The kept copies of the documents of the Needs you items (0107/FR-003).
///
/// A file belongs to the office only while an item names it. A copy that was
/// just written has no item yet, so its `KeptCopy` keeps it until then.
#[derive(Clone)]
pub struct KeptDocuments {
    shelf: Arc<Shelf>,
}

struct Shelf {
    files: Arc<dyn DocumentFiles>,
    items: Arc<dyn NeedsYouStore>,
    confirmations: Arc<dyn ConfirmationStore>,
    /// The id and the size of each copy whose `KeptCopy` still lives. Held
    /// while files and rows are compared, so no copy goes in between.
    in_hand: Mutex<HashMap<String, u64>>,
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

    fn is_named(&self, document_id: &str) -> Result<bool, NotificationApplicationError> {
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
            hex::encode(Sha256::digest(content)),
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
        self.shelf
            .files
            .read(document_id)?
            .map(|content| {
                String::from_utf8(content).map_err(|_| NotificationApplicationError::Storage {
                    message: "a kept document is no UTF-8 text".to_owned(),
                    is_disk_failure: false,
                })
            })
            .transpose()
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
