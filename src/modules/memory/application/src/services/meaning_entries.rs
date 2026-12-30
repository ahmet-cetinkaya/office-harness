// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use kernel::TextRedactor;
use memory_domain::{EntryState, MeaningVector, MemoryId, Reach, Scope, entry_text};
use sha2::{Digest, Sha256};

use super::MemoryLock;
use crate::common::errors::MemoryApplicationError;
use crate::common::interfaces::{
    MeaningSetting, MeaningStore, MemoryStore, ModelChoice, PreparedCount, PreparedEntry, TextMark,
};

/// The text of an entry that goes to the model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryToPrepare {
    pub entry_id: MemoryId,
    pub mark: TextMark,
    pub text: String,
}

/// How far the entries are prepared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeaningProgress {
    pub count: PreparedCount,
    pub total: usize,
}

/// The setting of the search by meaning and the vectors of the entries
/// (0120). It talks to no model program; the host does.
pub struct MeaningEntries {
    entries: Arc<dyn MemoryStore>,
    meaning: Arc<dyn MeaningStore>,
    lock: MemoryLock,
    redactor: Arc<dyn TextRedactor>,
}

#[allow(
    clippy::missing_errors_doc,
    reason = "every method fails only with `Storage`"
)]
impl MeaningEntries {
    #[must_use]
    pub fn new(
        entries: Arc<dyn MemoryStore>,
        meaning: Arc<dyn MeaningStore>,
        lock: MemoryLock,
        redactor: Arc<dyn TextRedactor>,
    ) -> Self {
        Self {
            entries,
            meaning,
            lock,
            redactor,
        }
    }

    pub fn setting(&self) -> Result<MeaningSetting, MemoryApplicationError> {
        self.meaning.setting()
    }

    pub fn switch_on(&self, choice: &ModelChoice) -> Result<(), MemoryApplicationError> {
        self.meaning.replace_setting(true, Some(choice))
    }

    /// Keeps the choice for the next time.
    pub fn switch_off(&self) -> Result<(), MemoryApplicationError> {
        let choice = self.meaning.setting()?.choice;
        self.meaning.replace_setting(false, choice.as_ref())
    }

    /// The program has other content under the name of the model. `false` when
    /// a change of the person came first.
    pub fn replace_digest(
        &self,
        generation: i64,
        digest: Option<&str>,
    ) -> Result<bool, MemoryApplicationError> {
        self.meaning.replace_digest(generation, digest)
    }

    pub fn confirm_reach(&self, reach: Reach) -> Result<(), MemoryApplicationError> {
        self.meaning.confirm_reach(reach)
    }

    /// The progress in these scopes, those of the office that are not archived.
    pub fn progress(&self, scopes: &[Scope]) -> Result<MeaningProgress, MemoryApplicationError> {
        let mut total = 0;
        for scope in scopes {
            total += self.entries.active_count(scope)?;
        }
        Ok(MeaningProgress {
            count: self.meaning.prepared_count()?,
            total,
        })
    }

    /// The entries of these scopes whose text of now the model was not asked
    /// about. The vectors of every other scope go.
    pub fn unprepared(
        &self,
        scopes: &[Scope],
        model: &str,
    ) -> Result<Vec<MemoryId>, MemoryApplicationError> {
        self.meaning.forget_outside(scopes)?;
        let marks = self.meaning.marks()?;
        let mut unprepared = Vec::new();
        for scope in scopes {
            for entry in self.entries.active_entries(scope)? {
                let text = self.text_of(model, &entry.content.title, &entry.content.text);
                if marks.get(&entry.id) != Some(&mark_of(&text)) {
                    unprepared.push(entry.id);
                }
            }
        }
        Ok(unprepared)
    }

    /// Reads the texts at the last moment, so that a value that became a
    /// secret does not go out.
    pub fn texts_of(
        &self,
        ids: &[MemoryId],
        model: &str,
    ) -> Result<Vec<EntryToPrepare>, MemoryApplicationError> {
        let mut texts = Vec::with_capacity(ids.len());
        for id in ids {
            if let Some(text) = self.active_text(*id, model)? {
                texts.push(EntryToPrepare {
                    entry_id: *id,
                    mark: mark_of(&text),
                    text,
                });
            }
        }
        Ok(texts)
    }

    /// Keeps what the model gave, except for an entry that changed since.
    pub fn keep(
        &self,
        generation: i64,
        model: &str,
        prepared: Vec<PreparedEntry>,
    ) -> Result<(), MemoryApplicationError> {
        // No text changes between the look and the write.
        let _turn = self.lock.acquire();
        let mut current = Vec::with_capacity(prepared.len());
        for entry in prepared {
            let text = self.active_text(entry.entry_id, model)?;
            if text.is_some_and(|text| mark_of(&text) == entry.mark) {
                current.push(entry);
            }
        }
        self.meaning.keep_prepared(generation, &current)
    }

    pub fn mark_prepared(&self, generation: i64) -> Result<(), MemoryApplicationError> {
        self.meaning.mark_prepared(generation)
    }

    pub fn vector_length(&self) -> Result<Option<usize>, MemoryApplicationError> {
        self.meaning.vector_length()
    }

    /// Removes the vectors of the entries outside of these scopes.
    pub fn forget_outside(&self, scopes: &[Scope]) -> Result<(), MemoryApplicationError> {
        self.meaning.forget_outside(scopes)
    }

    /// How near each prepared entry of the scopes is to the query.
    pub fn nearness(
        &self,
        query: &MeaningVector,
        scopes: &[Scope],
    ) -> Result<HashMap<MemoryId, f32>, MemoryApplicationError> {
        let mut nearness = HashMap::new();
        for scope in scopes.iter().collect::<HashSet<_>>() {
            for (id, vector) in self.meaning.vectors_in(scope)? {
                nearness.insert(id, vector.nearness_to(query));
            }
        }
        Ok(nearness)
    }

    fn active_text(
        &self,
        id: MemoryId,
        model: &str,
    ) -> Result<Option<String>, MemoryApplicationError> {
        let entry = self.entries.entry(id)?;
        Ok(entry
            .filter(|entry| entry.state == EntryState::Active)
            .map(|entry| self.text_of(model, &entry.content.title, &entry.content.text)))
    }

    fn text_of(&self, model: &str, title: &str, text: &str) -> String {
        entry_text(
            model,
            &self.redactor.redact_text(title),
            &self.redactor.redact_text(text),
        )
    }
}

fn mark_of(text: &str) -> TextMark {
    Sha256::digest(text.as_bytes()).into()
}
