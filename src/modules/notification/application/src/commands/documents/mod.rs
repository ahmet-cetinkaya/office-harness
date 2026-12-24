// SPDX-License-Identifier: AGPL-3.0-or-later

mod document_part;
mod kept_documents;
mod seen_copy;

pub use document_part::{DocumentPart, PART_MAX_BYTES};
pub use kept_documents::{KeepError, KeptCopy, KeptDocuments, NewDocument, OFFICE_TOTAL_BYTES};
pub use seen_copy::SeenCopy;

#[cfg(test)]
#[path = "kept_documents.tests.rs"]
mod tests;
