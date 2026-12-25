// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::TextRedactor;
use sha2::{Digest, Sha256};

use super::{KeptDocuments, SeenCopy};
use crate::common::errors::NotificationApplicationError;

/// The most bytes of shown content in one part: in base64 it fits one frame.
pub const PART_MAX_BYTES: usize = 512 * 1024;

/// One part of a document as it is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentPart {
    pub bytes: Vec<u8>,
    pub is_end: bool,
    /// The bytes of the whole shown content.
    pub size: u64,
    /// SHA-256 of the whole shown content, in hex.
    pub fingerprint: String,
}

impl KeptDocuments {
    /// The part of the shown content from `offset` on, or `None` as `read`
    /// answers it. Secret values are replaced over the whole content before it
    /// is cut, so no cut leaves half of one (0107/D6). The last part and a
    /// missing file are noted for `seen`.
    ///
    /// # Errors
    /// `Storage`.
    pub fn part(
        &self,
        document_id: &str,
        offset: u64,
        redactor: &dyn TextRedactor,
    ) -> Result<Option<DocumentPart>, NotificationApplicationError> {
        if !self.shelf.is_named(document_id)? {
            return Ok(None);
        }
        let Some(content) = self.shelf.text_of(document_id)? else {
            self.note_seen(document_id, SeenCopy::Missing);
            return Ok(None);
        };
        let part = cut(redactor.redact_text(&content).as_bytes(), offset);
        if part.is_end {
            let fingerprint = part.fingerprint.clone();
            self.note_seen(document_id, SeenCopy::Loaded { fingerprint });
        }
        Ok(Some(part))
    }
}

fn cut(shown: &[u8], offset: u64) -> DocumentPart {
    let start = usize::try_from(offset).map_or(shown.len(), |offset| offset.min(shown.len()));
    let end = shown.len().min(start + PART_MAX_BYTES);
    DocumentPart {
        bytes: shown[start..end].to_vec(),
        is_end: end == shown.len(),
        size: shown.len() as u64,
        fingerprint: hex::encode(Sha256::digest(shown)),
    }
}
