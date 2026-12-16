// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::entities::Session;

use crate::common::errors::PortError;
use crate::common::interfaces::SessionStore;

/// The key of the conversation that `session` belongs to (0055 D2): the id of
/// the first session of its chain of continues, as text. Every continue keeps
/// the key, so it names a conversation also for a CLI that reports its own
/// session id late or never.
///
/// # Errors
/// The errors of the store.
pub fn session_key_of(session: &Session, sessions: &dyn SessionStore) -> Result<String, PortError> {
    let first = match session.continued_from {
        None => session.id,
        Some(_) => sessions.root_of(session.id)?,
    };
    Ok(first.to_string())
}

#[cfg(test)]
#[path = "session_key.tests.rs"]
mod tests;
