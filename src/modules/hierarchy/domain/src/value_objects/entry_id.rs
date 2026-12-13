// SPDX-License-Identifier: AGPL-3.0-or-later

use uuid::Uuid;

/// The identity of one waiting entry in a target's queue (0058/FR-003). A
/// random UUID, so no later entry repeats it, also after a restart that keeps
/// the queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EntryId(Uuid);

impl EntryId {
    #[must_use]
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }

    /// Builds an id from its raw value. Tests use this for fixed ids.
    #[must_use]
    pub fn from_u128(value: u128) -> Self {
        Self(Uuid::from_u128(value))
    }

    /// Reads the id as text. `None` for any text that is not a UUID.
    #[must_use]
    pub fn from_uuid_text(text: &str) -> Option<Self> {
        Uuid::parse_str(text).ok().map(Self)
    }

    #[must_use]
    pub fn as_uuid_text(&self) -> String {
        self.0.to_string()
    }
}

#[cfg(test)]
#[path = "entry_id.tests.rs"]
mod tests;
