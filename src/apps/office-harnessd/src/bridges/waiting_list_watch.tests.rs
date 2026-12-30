// SPDX-License-Identifier: AGPL-3.0-or-later

use hierarchy_application::commands::send_directive::{
    DisplaySender, EntryKind, ListedEntry, WaitingList,
};
use hierarchy_application::common::ports::WaitCause;
use kernel::{AgentId, Timestamp};

use std::sync::Mutex;

use super::*;

fn list_with(reason: ListedReason) -> WaitingList {
    WaitingList {
        entries: vec![ListedEntry {
            entry_id: EntryId::from_u128(1),
            version: 1,
            place: 1,
            kind: EntryKind::TempObjective,
            report_kind: None,
            quoted_at: None,
            task: None,
            sender: DisplaySender::Agent {
                id: AgentId::generate(),
                name: "Lead".to_owned(),
            },
            accepted_at: Timestamp::from_unix_millis(1),
            text: "objective".to_owned(),
            is_being_typed: false,
            is_editable: true,
            reason,
            waits_for_wake: false,
        }],
    }
}

fn not_running(status_word: &str, drains: bool) -> ListedReason {
    ListedReason::Cause(WaitCause::NotRunning {
        status_word: status_word.to_owned(),
        drains,
    })
}

#[test]
fn a_status_word_change_from_interrupted_to_starting_changes_the_digest() {
    let interrupted = digest_of(list_with(not_running("interrupted", true)));
    let starting = digest_of(list_with(not_running("starting", false)));

    assert_ne!(interrupted, starting);
}

#[test]
fn the_same_list_gives_the_same_digest_whatever_its_text() {
    let mut other = list_with(not_running("starting", false));
    let first = digest_of(list_with(not_running("starting", false)));
    other.entries[0].text = "another objective".to_owned();

    assert_eq!(first, digest_of(other));
}

/// 0058/SC-001: a change waits for the next pass, and that pass comes in a
/// quarter of the time that a window may take to show it.
#[test]
fn the_next_pass_tells_a_push_an_edit_and_a_withdraw_well_inside_two_seconds() {
    const SEEN_WITHIN: Duration = Duration::from_secs(2);
    let target = AgentId::from_u128(1);
    let pushed = list_with(not_running("starting", false));
    let mut edited = list_with(not_running("starting", false));
    edited.entries[0].version += 1;
    let withdrawn = WaitingList {
        entries: Vec::new(),
    };
    let events = EventHub::new();
    let mut window = events.subscribe();
    let mut sent = HashMap::new();

    for list in [pushed, edited, withdrawn] {
        announce_changes([(target, list)], &events, &[], &mut sent);

        let event = window.try_recv().expect("the event of this pass");
        assert!(event.contains(&target.to_string()), "{event}");
        assert!(window.try_recv().is_err(), "one event for one change");
    }
    assert!(WATCH_PASS * 4 <= SEEN_WITHIN, "{WATCH_PASS:?}");
}

#[derive(Default)]
struct Hearing {
    heard: Mutex<Vec<AgentId>>,
}

impl WaitingListListener for Hearing {
    fn changed(&self, agent: AgentId) {
        self.heard.lock().expect("heard").push(agent);
    }
}

#[test]
fn a_listener_hears_each_changed_target_once() {
    let hearing = Arc::new(Hearing::default());
    let listeners: Vec<Arc<dyn WaitingListListener>> = vec![hearing.clone()];
    let events = EventHub::new();
    let mut sent = HashMap::new();
    let changed = AgentId::from_u128(1);
    let unchanged = AgentId::from_u128(2);
    let lists = || {
        [
            (changed, list_with(not_running("starting", false))),
            (
                unchanged,
                WaitingList {
                    entries: Vec::new(),
                },
            ),
        ]
    };

    announce_changes(lists(), &events, &listeners, &mut sent);
    announce_changes(lists(), &events, &listeners, &mut sent);

    assert_eq!(*hearing.heard.lock().expect("heard"), [changed]);
}
