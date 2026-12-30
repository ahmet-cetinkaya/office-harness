// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use kernel::TextRedactor;

/// Lets the office learn the stored secret values when it knows none yet, as
/// after a start with a locked store that was unlocked since (0096/FR-001).
/// It must not wait for a person.
pub trait SecretValuesSource: Send + Sync {
    fn learn_when_unknown(&self);

    /// The names of the stored secrets whose value is not known now; `None`
    /// when nobody can say it. It asks no keyring.
    fn unknown_names(&self) -> Option<Vec<String>>;
}

/// The one gate of the briefing texts (0096 D1): the CEO guide, the system
/// prompts, and the personas. A writer of a text holds it from the first read
/// of the stored text to the end of its record, and a change of a secret
/// holds it until the office replaces the new values. So no text is replaced
/// with one set of values and stored or recorded under another. It comes
/// before every other lock of these paths. Clones share one gate.
#[derive(Clone)]
pub struct BriefingTextGate {
    shared: Arc<Shared>,
}

struct Shared {
    lock: Mutex<()>,
    redactor: Arc<dyn TextRedactor>,
    source: OnceLock<Arc<dyn SecretValuesSource>>,
}

impl BriefingTextGate {
    #[must_use]
    pub fn new(redactor: Arc<dyn TextRedactor>) -> Self {
        Self {
            shared: Arc::new(Shared {
                lock: Mutex::new(()),
                redactor,
                source: OnceLock::new(),
            }),
        }
    }

    /// Connects the secret store, which startup builds after the texts. Only
    /// the first call counts.
    pub fn connect(&self, source: Arc<dyn SecretValuesSource>) {
        let _ = self.shared.source.set(source);
    }

    /// The redactor of the texts, for a view that writes nothing.
    #[must_use]
    pub fn redactor(&self) -> &Arc<dyn TextRedactor> {
        &self.shared.redactor
    }

    /// The stored secrets that the redactor cannot replace now, by name;
    /// `None` when nobody can say it.
    #[must_use]
    pub fn unknown_names(&self) -> Option<Vec<String>> {
        self.shared.source.get()?.unknown_names()
    }

    /// Whether the redactor can replace every stored value now. A text that
    /// leaves the office must not go out before (0120).
    #[must_use]
    pub fn knows_values(&self) -> bool {
        self.unknown_names().is_some_and(|names| names.is_empty())
    }

    /// Holds the gate for a writer of a text.
    #[must_use]
    pub fn hold(&self) -> HeldBriefingTexts<'_> {
        let held = self.hold_for_values();
        if let Some(source) = self.shared.source.get() {
            source.learn_when_unknown();
        }
        held
    }

    /// Holds the gate for a change of the secret values themselves.
    #[must_use]
    pub fn hold_for_values(&self) -> HeldBriefingTexts<'_> {
        HeldBriefingTexts {
            // The lock guards no data, so a poisoned one is safe to reuse.
            _lock: self
                .shared
                .lock
                .lock()
                .unwrap_or_else(PoisonError::into_inner),
            redactor: &*self.shared.redactor,
        }
    }
}

/// The gate while it is held: the values that it replaces do not change.
pub struct HeldBriefingTexts<'gate> {
    _lock: MutexGuard<'gate, ()>,
    redactor: &'gate dyn TextRedactor,
}

impl HeldBriefingTexts<'_> {
    #[must_use]
    pub fn redactor(&self) -> &dyn TextRedactor {
        self.redactor
    }

    /// `text` as it may be stored: each stored secret value replaced.
    #[must_use]
    pub fn replaced(&self, text: &str) -> String {
        self.redactor.redact_text(text)
    }
}

#[cfg(test)]
#[path = "briefing_text_gate.tests.rs"]
mod tests;
