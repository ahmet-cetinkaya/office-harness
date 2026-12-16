// SPDX-License-Identifier: AGPL-3.0-or-later

use hierarchy_application::commands::send_directive::{Origin, Sender};
use hierarchy_domain::EntryId;
use kernel::Timestamp;
use notification_domain::{AttentionEvent, AttentionKind, NeedsYouItem, record_event};

use super::*;

const WAITING_ENTRY: &str = "11111111-1111-4111-8111-111111111111";

fn item_with(entry: &str, state: AnswerState) -> NeedsYouItem {
    let event = AttentionEvent {
        kind: AttentionKind::Bell,
        detail: None,
        at: Timestamp::from_unix_millis(1),
    };
    let mut item = record_event(None, AgentId::generate(), event, None);
    item.answer_accepted(entry.to_owned(), None, None, None);
    if let Some(answer) = item.answer.as_mut() {
        answer.state = state;
    }
    item
}

fn present(entries: &[&str]) -> HashSet<String> {
    entries.iter().map(|entry| (*entry).to_owned()).collect()
}

#[test]
fn an_item_that_waits_for_an_entry_with_no_row_is_unmatched() {
    let items = [item_with(WAITING_ENTRY, AnswerState::Waits)];

    let none = present(&[]);

    let unmatched: Vec<_> = unmatched_waiting(&items, &none).collect();

    assert_eq!(unmatched, [(items[0].agent_id, WAITING_ENTRY)]);
}

#[test]
fn an_item_whose_entry_has_a_row_or_was_settled_is_never_unmatched() {
    let items = [item_with(WAITING_ENTRY, AnswerState::Waits)];

    let kept = present(&[WAITING_ENTRY]);

    assert_eq!(unmatched_waiting(&items, &kept).count(), 0);
}

#[test]
fn an_item_that_waits_for_nothing_is_never_unmatched() {
    let items = [
        item_with(WAITING_ENTRY, AnswerState::TypedNotSent),
        item_with(WAITING_ENTRY, AnswerState::NotDelivered),
        item_with(WAITING_ENTRY, AnswerState::Settled),
    ];

    let none = present(&[]);

    assert_eq!(unmatched_waiting(&items, &none).count(), 0);
}

#[test]
fn only_an_answer_is_noted_as_settled() {
    let directive = WaitingDirective {
        entry_id: EntryId::generate(),
        version: 1,
        sender: Sender::Agent(AgentId::generate()),
        sender_name: String::new(),
        target: AgentId::generate(),
        text: "hello".to_owned(),
        counted: std::time::Duration::ZERO,
        count_from: None,
        kept_since: None,
        accepted_wall: Timestamp::from_unix_millis(1),
        origin: Origin::Directive,
        from_temp: false,
        typing_begun: false,
    };
    let mut settled = SettledAnswers::default();

    settled.note(&directive);

    assert!(settled.0.is_empty());
}
