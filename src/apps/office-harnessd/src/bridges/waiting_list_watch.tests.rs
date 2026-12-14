// SPDX-License-Identifier: AGPL-3.0-or-later

use hierarchy_application::commands::send_directive::{
    DisplaySender, EntryKind, ListedEntry, WaitingList,
};
use hierarchy_application::common::ports::WaitCause;
use kernel::{AgentId, Timestamp};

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
