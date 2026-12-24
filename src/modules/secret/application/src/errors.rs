// SPDX-License-Identifier: AGPL-3.0-or-later

use secret_domain::{LockedReason, SecretError};
use thiserror::Error;

/// Why a secret request fails. No text holds a value or the store key.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum SecretServiceError {
    #[error("{0}")]
    Invalid(#[from] SecretError),
    #[error("at most {max} secrets")]
    TooManySecrets { max: usize },
    #[error("no secret named {name}")]
    NoSuchSecret { name: String },
    #[error("agent {agent_id} does not exist")]
    NoSuchAgent { agent_id: String },
    #[error("the agent already holds this grant")]
    AlreadyGranted,
    #[error("the agent holds no grant")]
    NotGranted,
    /// One text for a missing, a deleted, and an ungranted secret (FR-007).
    #[error("no secret named {name} is available to this agent")]
    NotAvailable { name: String },
    #[error("the secret store is locked: {0}")]
    Locked(LockedReason),
    #[error("the secret {name} cannot be read")]
    CannotRead { name: String },
    #[error("the store holds {current} secrets, not the number confirmed")]
    ConfirmCountDiffers { current: usize },
    /// The secret and the briefing texts stay as they were (0096/FR-002); some
    /// documents of Needs you can hold the placeholder already (0107/FR-004).
    #[error("the texts for the agents could not be changed, so the secret was not: {message}")]
    TextsNotChanged { message: String },
    /// The texts hold the placeholder already when the secret fails to change
    /// (0096/FR-002).
    #[error("{changed_texts} texts changed, but the secret was not: {cause}")]
    OnlyTextsChanged {
        changed_texts: usize,
        cause: Box<SecretServiceError>,
    },
    #[error("secret storage failed: {message}")]
    Storage {
        message: String,
        is_disk_failure: bool,
    },
}
