// SPDX-License-Identifier: AGPL-3.0-or-later

mod kept_documents;

pub use kept_documents::{KeepError, KeptCopy, KeptDocuments, NewDocument, OFFICE_TOTAL_BYTES};

#[cfg(test)]
#[path = "kept_documents.tests.rs"]
mod tests;
