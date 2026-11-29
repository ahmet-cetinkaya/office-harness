// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use super::BoardLock;
use crate::common::errors::BoardApplicationError;
use crate::common::interfaces::{BoardStore, OfficeDirectory};
use crate::common::models::CardSummary;

/// Clears the project and the assignee that name a project or an agent that
/// the office no longer has. The host runs it after a delete of an agent (a
/// temp that ended included) or of a project, and once at start.
#[derive(Clone)]
pub struct ClearGoneLinks {
    store: Arc<dyn BoardStore>,
    directory: Arc<dyn OfficeDirectory>,
    lock: BoardLock,
}

impl ClearGoneLinks {
    #[must_use]
    pub fn new(
        store: Arc<dyn BoardStore>,
        directory: Arc<dyn OfficeDirectory>,
        lock: BoardLock,
    ) -> Self {
        Self {
            store,
            directory,
            lock,
        }
    }

    /// Returns the cards it changed. Nothing is cleared when the office
    /// cannot be read, so a failed read never empties the links.
    ///
    /// # Errors
    /// `Storage`.
    pub fn run(&self) -> Result<Vec<CardSummary>, BoardApplicationError> {
        let _guard = self.lock.acquire();
        let agents = self.directory.live_agent_ids()?;
        let projects = self.directory.live_project_ids()?;
        let cleared = self.store.clear_gone_links(&agents, &projects)?;
        Ok(cleared.into_iter().map(Into::into).collect())
    }
}

#[cfg(test)]
#[path = "clear_gone_links.tests.rs"]
mod tests;
