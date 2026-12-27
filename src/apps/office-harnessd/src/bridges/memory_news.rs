// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex, PoisonError};

use memory_application::common::errors::MemoryApplicationError;
use memory_application::services::PersonView;
use memory_domain::Scope;
use memory_presentation::{memory_changed_event, memory_scope_removed_event};

use crate::bootstrap::ServerLog;
use crate::server::EventHub;

/// Tells every window what is new in a memory (0101/FR-006). A caller holds
/// no lock of the memory.
#[derive(Clone)]
pub struct MemoryNews {
    view: Arc<PersonView>,
    events: EventHub,
    log: ServerLog,
    /// Held from the read of the numbers to their event, so that the last
    /// event of a scope has its last numbers.
    turn: Arc<Mutex<()>>,
}

impl MemoryNews {
    #[must_use]
    pub fn new(view: Arc<PersonView>, events: EventHub, log: ServerLog) -> Self {
        Self {
            view,
            events,
            log,
            turn: Arc::default(),
        }
    }

    pub fn changed(&self, scope: &Scope) {
        let _turn = self.turn.lock().unwrap_or_else(PoisonError::into_inner);
        match self.view.news(scope) {
            Ok(news) => self.events.publish(&memory_changed_event(scope, &news)),
            Err(error) => self.report(&error),
        }
    }

    /// After a change that can be in any memory.
    pub fn all_changed(&self) {
        match self.view.scopes() {
            Ok(scopes) => scopes.iter().for_each(|scope| self.changed(scope)),
            Err(error) => self.report(&error),
        }
    }

    pub fn removed(&self, scope: &Scope) {
        self.events.publish(&memory_scope_removed_event(scope));
    }

    fn report(&self, error: &MemoryApplicationError) {
        self.log
            .error(&format!("the news of a memory cannot be read: {error}"));
    }
}
