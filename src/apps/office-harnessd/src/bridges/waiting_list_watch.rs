// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use hierarchy_application::commands::send_directive::{
    ListedReason, SendDirectiveHandler, WaitingList,
};
use hierarchy_domain::EntryId;
use kernel::AgentId;
use serde_json::{Map, Value};
use wire::Event;

use crate::server::EventHub;

/// How often the waiting lists are compared with the last ones sent; well
/// inside the 2 seconds a window may take to show a change (0058/D9).
const WATCH_PASS: Duration = Duration::from_millis(500);

const WAITING_CHANGED_EVENT: &str = "directive.waiting.changed";

/// What a window sees of one entry that can change without its text: the
/// text itself is read again with the list, not compared.
#[derive(Debug, Clone, PartialEq, Eq)]
struct EntryDigest {
    entry_id: EntryId,
    version: u32,
    place: usize,
    is_being_typed: bool,
    reason: ListedReason,
    waits_for_wake: bool,
}

type ListDigest = Vec<EntryDigest>;

/// Hears of each target whose waiting list changed, after the windows were
/// told. It runs on the watch thread, never under the queue lock (0055/D9).
pub trait WaitingListListener: Send + Sync {
    fn changed(&self, agent: AgentId);
}

/// Starts the thread that tells every window when the waiting list of an
/// agent would read differently: an entry came, left, changed, or its reason
/// changed (0058/D9). Reasons change on time and status as well as on queue
/// changes, so a pass every 500 ms replaces a wake-up from the queue. The
/// thread holds the handler only during a pass and ends soon after the
/// handler is dropped. Each listener hears of every change that a pass sent.
pub fn spawn_waiting_list_watch(
    handler: &Arc<SendDirectiveHandler>,
    events: EventHub,
    listeners: Vec<Arc<dyn WaitingListListener>>,
) -> JoinHandle<()> {
    let handler = Arc::downgrade(handler);
    thread::spawn(move || {
        let mut sent: HashMap<AgentId, ListDigest> = HashMap::new();
        while let Some(handler) = handler.upgrade() {
            publish_changes(&handler, &events, &listeners, &mut sent);
            drop(handler);
            thread::sleep(WATCH_PASS);
        }
    })
}

/// One pass over the targets with entries and the targets that had entries at
/// the last pass, so the list that became empty is told as well. A list that
/// cannot be read keeps its last digest: a window that asks gets the error.
fn publish_changes(
    handler: &SendDirectiveHandler,
    events: &EventHub,
    listeners: &[Arc<dyn WaitingListListener>],
    sent: &mut HashMap<AgentId, ListDigest>,
) {
    let targets: HashSet<AgentId> = handler
        .waiting_targets()
        .into_iter()
        .chain(sent.keys().copied())
        .collect();
    let lists = targets
        .into_iter()
        .filter_map(|target| Some((target, handler.waiting_list(target).ok()?)));
    announce_changes(lists, events, listeners, sent);
}

/// Tells the windows and the listeners of each list whose digest differs from
/// the one sent, once per target.
fn announce_changes(
    lists: impl IntoIterator<Item = (AgentId, WaitingList)>,
    events: &EventHub,
    listeners: &[Arc<dyn WaitingListListener>],
    sent: &mut HashMap<AgentId, ListDigest>,
) {
    for (target, list) in lists {
        let digest = digest_of(list);
        if sent.get(&target).unwrap_or(&Vec::new()) == &digest {
            continue;
        }
        events.publish(&changed_event(target));
        if digest.is_empty() {
            sent.remove(&target);
        } else {
            sent.insert(target, digest);
        }
        for listener in listeners {
            listener.changed(target);
        }
    }
}

/// What a window sees of a list, entry by entry.
fn digest_of(list: WaitingList) -> ListDigest {
    list.entries
        .into_iter()
        .map(|entry| EntryDigest {
            entry_id: entry.entry_id,
            version: entry.version,
            place: entry.place,
            is_being_typed: entry.is_being_typed,
            reason: entry.reason,
            waits_for_wake: entry.waits_for_wake,
        })
        .collect()
}

fn changed_event(target: AgentId) -> Event {
    let mut fields = Map::new();
    fields.insert("agent_id".to_owned(), Value::String(target.to_string()));
    Event::new(WAITING_CHANGED_EVENT, fields)
}

#[cfg(test)]
#[path = "waiting_list_watch.tests.rs"]
mod tests;
