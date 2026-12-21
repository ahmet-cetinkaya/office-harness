// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, OnceLock};

use tokio::sync::broadcast;
use wire::Event;

use super::keep_awake_state::{KeepAwakeStates, fill_keep_awake_states};
use crate::bootstrap::{STORAGE_ERROR_EVENT, ServerLog, StorageAlert};

const EVENT_BACKLOG: usize = 256;

/// Fans server events out to every authenticated connection. A connection
/// that falls behind by more than the backlog is closed with 1011, so that
/// its client reconnects and reloads the current state.
#[derive(Clone)]
pub struct EventHub {
    sender: broadcast::Sender<Arc<str>>,
    /// The states that complete the agent object of an agent event with its
    /// `keep_awake_state` (0088/FR-005), set once the server has them.
    keep_awake_states: Arc<OnceLock<KeepAwakeStates>>,
}

/// The events that carry the agent object in their `agent` field.
const AGENT_OBJECT_EVENTS: [&str; 2] = ["agent.changed", "agent.definition.changed"];

impl EventHub {
    #[must_use]
    pub fn new() -> Self {
        let (sender, _) = broadcast::channel(EVENT_BACKLOG);
        Self {
            sender,
            keep_awake_states: Arc::default(),
        }
    }

    /// Lets the events that carry an agent object show its keep-awake state.
    pub fn connect_keep_awake_states(&self, states: KeepAwakeStates) {
        // A second connection keeps the first: the server connects once.
        let _ = self.keep_awake_states.set(states);
    }

    pub fn publish(&self, event: &Event) {
        // No subscriber is a normal state: nobody is connected.
        let frame = self
            .completed(event)
            .map_or_else(|| event.encode(), |completed| completed.encode());
        let _ = self.sender.send(Arc::from(frame));
    }

    /// The agent event with the `keep_awake_state` of the agent object it
    /// carries; `None` for any other event, which goes out as it is.
    fn completed(&self, event: &Event) -> Option<Event> {
        let states = self.keep_awake_states.get()?;
        if !AGENT_OBJECT_EVENTS.contains(&event.kind()) {
            return None;
        }
        let mut completed = event.clone();
        let agent = completed.field_mut("agent")?;
        fill_keep_awake_states(agent, &|agent_id| states.get(agent_id));
        Some(completed)
    }

    /// Receives each event from now on, as its JSON text frame.
    #[must_use]
    pub fn subscribe(&self) -> broadcast::Receiver<Arc<str>> {
        self.sender.subscribe()
    }

    /// Publishes each storage alert as a `storage.error` event until the
    /// alert source is dropped.
    pub fn forward_storage_alerts(
        &self,
        mut alerts: broadcast::Receiver<StorageAlert>,
        log: ServerLog,
    ) {
        let hub = self.clone();
        tokio::spawn(async move {
            loop {
                match alerts.recv().await {
                    Ok(alert) => hub.publish(&storage_error_event(alert)),
                    Err(broadcast::error::RecvError::Lagged(missed)) => {
                        log.error(&format!("{missed} storage alerts were not sent to clients"));
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
        });
    }
}

impl Default for EventHub {
    fn default() -> Self {
        Self::new()
    }
}

fn storage_error_event(alert: StorageAlert) -> Event {
    let mut fields = serde_json::Map::new();
    fields.insert("message".to_owned(), alert.message.into());
    Event::new(STORAGE_ERROR_EVENT, fields)
}
