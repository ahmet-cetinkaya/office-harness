// SPDX-License-Identifier: AGPL-3.0-or-later

//! The answer of a presence check that ran before a continue took its turn
//! in the status order, kept for that continue on the same thread (0053 D5),
//! the way [`crate::common::cli_version_gate::VersionScope`] keeps the version answer. The
//! check reads files for up to 10 seconds, so it must not hold the status of
//! other agents.

use std::cell::RefCell;
use std::path::PathBuf;

use kernel::AgentId;

use crate::common::interfaces::{Presence, PresenceQuery};

/// What a presence check asked: the program, the arguments and flags, the
/// folder, the environment, and the session. Another place of the same agent
/// and session is another question, so an answer kept for one never answers
/// the other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PresenceKey {
    program: String,
    fixed_arguments: Vec<String>,
    flags: Vec<String>,
    cli_session_id: String,
    working_folder: PathBuf,
    environment: Vec<(String, String)>,
}

impl PresenceKey {
    pub(crate) fn of(query: &PresenceQuery<'_>) -> Self {
        Self {
            program: query.program.to_owned(),
            fixed_arguments: query.fixed_arguments.to_vec(),
            flags: query.flags.to_vec(),
            cli_session_id: query.cli_session_id.to_owned(),
            working_folder: query.working_folder.to_path_buf(),
            environment: query.environment.to_vec(),
        }
    }
}

struct Checked {
    agent_id: AgentId,
    key: PresenceKey,
    presence: Presence,
}

thread_local! {
    static CHECKED: RefCell<Option<Checked>> = const { RefCell::new(None) };
}

/// Keeps one presence answer until it drops at the end of the request, so a
/// later request on the same pooled thread never finds it.
#[must_use = "the answer is gone when the scope drops"]
pub struct PresenceScope {
    _private: (),
}

impl PresenceScope {
    pub(crate) fn enter(agent_id: AgentId, query: &PresenceQuery<'_>, presence: Presence) -> Self {
        CHECKED.with(|checked| {
            *checked.borrow_mut() = Some(Checked {
                agent_id,
                key: PresenceKey::of(query),
                presence,
            });
        });
        Self { _private: () }
    }

    /// The answer kept for exactly the question `query` of `agent_id`.
    pub(crate) fn kept(agent_id: AgentId, query: &PresenceQuery<'_>) -> Option<Presence> {
        CHECKED.with(|checked| {
            let checked = checked.borrow();
            let kept = checked.as_ref()?;
            (kept.agent_id == agent_id && kept.key == PresenceKey::of(query))
                .then(|| kept.presence.clone())
        })
    }
}

impl Drop for PresenceScope {
    fn drop(&mut self) {
        CHECKED.with(|checked| *checked.borrow_mut() = None);
    }
}
