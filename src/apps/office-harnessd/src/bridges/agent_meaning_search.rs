// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc::sync_channel;
use std::time::Duration;

use memory_application::common::models::MeaningFault;
use memory_application::services::MeaningSearch;
use memory_domain::{MeaningVector, MemoryId, Query, Scope, query_text};
use tokio::runtime::Handle;
use tokio::sync::Mutex;
use tokio::time::timeout;

use super::meaning_host::{MeaningHost, MeaningStop, ModelInUse};

/// A search waits no longer for the model (0100/FR-003).
const SEARCH_LIMIT: Duration = Duration::from_millis(700);
/// A model that the program loads first needs longer than a search waits. A
/// request that is dropped would end the loading.
const REQUEST_LIMIT: Duration = Duration::from_mins(1);

/// Asks the model program where the query of an agent lies (0120). It runs on
/// a blocking thread of the server.
pub struct AgentMeaningSearch {
    host: Arc<MeaningHost>,
    /// Held by the one query that runs.
    turn: Arc<Mutex<()>>,
}

impl AgentMeaningSearch {
    #[must_use]
    pub fn new(host: Arc<MeaningHost>) -> Self {
        Self {
            host,
            turn: Arc::default(),
        }
    }

    /// `None` when the vector does not come in time; the request goes on.
    fn vector_of(&self, in_use: ModelInUse, query: &Query) -> Option<MeaningVector> {
        let turn = Arc::clone(&self.turn).try_lock_owned().ok()?;
        let text = query_text(&in_use.choice.model, query);
        let host = Arc::clone(&self.host);
        let (sender, receiver) = sync_channel(1);
        Handle::current().spawn(async move {
            let vector = ask(&host, &in_use, text).await;
            drop(turn);
            // The search can have answered by words already.
            let _ = sender.send(vector);
        });
        receiver.recv_timeout(SEARCH_LIMIT).ok()?
    }
}

impl MeaningSearch for AgentMeaningSearch {
    fn nearness(&self, query: &Query, scopes: &[Scope]) -> Option<HashMap<MemoryId, f32>> {
        let in_use = self.host.in_use().ok()?.filter(|model| model.is_prepared)?;
        let vector = self.vector_of(in_use, query)?;
        self.host.entries().nearness(&vector, scopes).ok()
    }
}

async fn ask(host: &Arc<MeaningHost>, in_use: &ModelInUse, text: String) -> Option<MeaningVector> {
    let mut generations = host.generations();
    if *generations.borrow_and_update() != in_use.generation {
        return None;
    }
    let texts = [text];
    let asked = tokio::select! {
        asked = timeout(REQUEST_LIMIT, host.vectors(in_use, &texts)) => asked,
        // The setting changed, so the answer is of no use.
        _ = generations.changed() => return None,
    };
    let (vector, fault) = match asked {
        Ok(Ok(vectors)) => (vectors.into_iter().next().flatten(), None),
        Ok(Err(MeaningStop::Fault(fault))) => (None, Some(fault)),
        Ok(Err(MeaningStop::Restarted | MeaningStop::Storage)) => return None,
        Err(_) => (None, Some(MeaningFault::ProgramUnreachable)),
    };
    if host.note(fault) {
        // The preparing looks when the program is back, and tells the windows.
        host.ask_for_work();
    }
    vector
}
