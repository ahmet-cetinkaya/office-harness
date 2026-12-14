// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// Identifier shared by every agent that one archive action archived (0044),
/// so a restore and a permanent delete can tell the agents of a set apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ArchiveSetId(Uuid);

#[derive(Debug, Error, PartialEq, Eq)]
#[error("archive set id is not a valid UUID: {0}")]
pub struct ArchiveSetIdError(String);

impl ArchiveSetId {
    #[must_use]
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }

    /// Builds an id from its raw value. Tests use this for fixed ids.
    #[must_use]
    pub fn from_u128(value: u128) -> Self {
        Self(Uuid::from_u128(value))
    }

    /// Reads the id as stored text. `None` for any text that is not a UUID.
    #[must_use]
    pub fn from_uuid_text(text: &str) -> Option<Self> {
        Uuid::parse_str(text).ok().map(Self)
    }

    #[must_use]
    pub fn as_uuid_text(&self) -> String {
        self.0.to_string()
    }
}

impl fmt::Display for ArchiveSetId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

impl FromStr for ArchiveSetId {
    type Err = ArchiveSetIdError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Uuid::parse_str(text)
            .map(Self)
            .map_err(|_| ArchiveSetIdError(text.to_owned()))
    }
}

#[cfg(test)]
#[path = "archive_set_id.tests.rs"]
mod tests;
