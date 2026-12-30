// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;

use memory_domain::{MeaningVector, MemoryId, ModelAddress, ModelProgram, Reach, Scope};

use crate::common::errors::MemoryApplicationError;

/// The model that the person picked, and where it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelChoice {
    pub address: ModelAddress,
    pub program: ModelProgram,
    pub model: String,
    /// What the program calls the content of the model, when it does.
    pub digest: Option<String>,
    /// What the person confirmed.
    pub reach: Reach,
}

/// The setting of the search by meaning (0120). A switch off keeps the choice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeaningSetting {
    pub is_enabled: bool,
    pub choice: Option<ModelChoice>,
    /// Another number after each change that makes the vectors useless, so
    /// that a late answer of the model is known as one.
    pub generation: i64,
    /// Every entry was prepared once under this choice.
    pub is_prepared: bool,
}

/// The hash of the text that was sent for an entry.
pub type TextMark = [u8; 32];

/// What the model gave for an entry; no vector when it could not.
#[derive(Debug, Clone, PartialEq)]
pub struct PreparedEntry {
    pub entry_id: MemoryId,
    pub mark: TextMark,
    pub vector: Option<MeaningVector>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PreparedCount {
    pub prepared: usize,
    pub failed: usize,
}

/// The setting and the vectors. The vector of an entry goes in the step that
/// changes its words or its state or deletes it. Every method fails only with
/// `Storage`.
#[allow(clippy::missing_errors_doc, reason = "the trait names the one error")]
pub trait MeaningStore: Send + Sync {
    fn setting(&self) -> Result<MeaningSetting, MemoryApplicationError>;

    /// Keeps the setting under a new generation and removes every vector.
    fn replace_setting(
        &self,
        is_enabled: bool,
        choice: Option<&ModelChoice>,
    ) -> Result<(), MemoryApplicationError>;

    /// As `replace_setting`, for other content under the name of the model;
    /// `false`, and nothing changes, when the generation is over.
    fn replace_digest(
        &self,
        generation: i64,
        digest: Option<&str>,
    ) -> Result<bool, MemoryApplicationError>;

    /// Keeps what the person confirmed for the same choice.
    fn confirm_reach(&self, reach: Reach) -> Result<(), MemoryApplicationError>;

    /// Says that every entry was prepared once.
    fn mark_prepared(&self, generation: i64) -> Result<(), MemoryApplicationError>;

    fn prepared_count(&self) -> Result<PreparedCount, MemoryApplicationError>;

    /// The mark of the text of each entry that the model was asked about.
    fn marks(&self) -> Result<HashMap<MemoryId, TextMark>, MemoryApplicationError>;

    /// Keeps nothing when the generation is over.
    fn keep_prepared(
        &self,
        generation: i64,
        entries: &[PreparedEntry],
    ) -> Result<(), MemoryApplicationError>;

    /// How many numbers a kept vector has.
    fn vector_length(&self) -> Result<Option<usize>, MemoryApplicationError>;

    /// The vectors of the active entries of the scope.
    fn vectors_in(
        &self,
        scope: &Scope,
    ) -> Result<Vec<(MemoryId, MeaningVector)>, MemoryApplicationError>;

    /// Removes the vectors of the entries of every other scope.
    fn forget_outside(&self, scopes: &[Scope]) -> Result<(), MemoryApplicationError>;
}
