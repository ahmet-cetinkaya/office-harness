// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{AgentId, Timestamp};

use super::*;
use crate::enums::NotificationEvent;
use crate::value_objects::NotificationId;

fn unread(event: NotificationEvent, created_at: i64) -> Notification {
    Notification::new(
        NotificationId::generate(),
        Some(AgentId::generate()),
        "Ana".to_owned(),
        event,
        Timestamp::from_unix_millis(created_at),
    )
}

#[test]
fn a_new_notification_is_unread_and_reading_stamps_it_once() {
    let mut notification = unread(NotificationEvent::Exited, 10);

    assert!(notification.is_unread());
    notification.mark_read(Timestamp::from_unix_millis(20));
    assert_eq!(notification.read_at, Some(Timestamp::from_unix_millis(20)));
    // A second read leaves the first stamp, so the listing order is stable.
    notification.mark_read(Timestamp::from_unix_millis(30));
    assert_eq!(notification.read_at, Some(Timestamp::from_unix_millis(20)));
}

#[test]
fn the_wire_names_of_the_four_events_round_trip() {
    for event in NotificationEvent::ALL {
        let parsed: NotificationEvent = event.as_str().parse().expect("event text");
        assert_eq!(parsed, event);
    }
    assert!("urgent".parse::<NotificationEvent>().is_err());
}

#[test]
fn the_schedule_event_has_its_own_wire_name() {
    assert_eq!(NotificationEvent::Schedule.as_str(), "schedule");
    assert_eq!(
        "schedule".parse::<NotificationEvent>(),
        Ok(NotificationEvent::Schedule)
    );
}

#[test]
fn the_definition_changed_event_has_its_own_wire_name() {
    assert_eq!(
        NotificationEvent::DefinitionChanged.as_str(),
        "definition_changed"
    );
    assert_eq!(
        "definition_changed".parse::<NotificationEvent>(),
        Ok(NotificationEvent::DefinitionChanged)
    );
}

#[test]
fn the_structure_events_have_their_own_wire_names_and_close_the_list() {
    assert_eq!(
        NotificationEvent::StructureChanged.as_str(),
        "structure_changed"
    );
    assert_eq!(
        NotificationEvent::ConfirmationRequested.as_str(),
        "confirmation_requested"
    );
    assert_eq!(
        "structure_changed".parse::<NotificationEvent>(),
        Ok(NotificationEvent::StructureChanged)
    );
    assert_eq!(
        "confirmation_requested".parse::<NotificationEvent>(),
        Ok(NotificationEvent::ConfirmationRequested)
    );
    assert_eq!(NotificationEvent::ALL.len(), 16);
    assert_eq!(
        NotificationEvent::ALL[13..15],
        [
            NotificationEvent::StructureChanged,
            NotificationEvent::ConfirmationRequested
        ]
    );
}

#[test]
fn the_waiting_entries_lost_event_has_its_own_wire_name() {
    assert_eq!(
        NotificationEvent::WaitingEntriesLost.as_str(),
        "waiting_entries_lost"
    );
    assert_eq!(
        "waiting_entries_lost".parse::<NotificationEvent>(),
        Ok(NotificationEvent::WaitingEntriesLost)
    );
}

#[test]
fn the_keep_awake_waiting_event_has_its_own_wire_name_and_ends_the_list() {
    assert_eq!(
        NotificationEvent::KeepAwakeWaiting.as_str(),
        "keep_awake_waiting"
    );
    assert_eq!(
        "keep_awake_waiting".parse::<NotificationEvent>(),
        Ok(NotificationEvent::KeepAwakeWaiting)
    );
    assert_eq!(
        NotificationEvent::ALL[15],
        NotificationEvent::KeepAwakeWaiting
    );
}
