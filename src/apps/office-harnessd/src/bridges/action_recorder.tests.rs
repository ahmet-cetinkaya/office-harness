// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_application::common::models::AnswerEvent;

use super::*;
use crate::server::{EventHub, recorded_and_published};

#[test]
fn each_task_session_action_maps_to_its_kind() {
    let mapped = [
        (AgentAction::TaskSessionOpened, "task_session_opened"),
        (AgentAction::TaskSessionNamed, "task_session_named"),
        (AgentAction::TaskNameInOffice, "task_name_in_office"),
        (AgentAction::TaskSessionReopened, "task_session_reopened"),
        (AgentAction::TaskCutOff, "task_cut_off"),
        (AgentAction::EntryWithdrawn, "entry_withdrawn"),
    ];
    for (action, wire) in mapped {
        assert_eq!(action_kind(action).as_str(), wire);
    }
}

#[test]
fn each_answer_event_maps_to_the_answer_kind() {
    let events = [
        AnswerEvent::Accepted,
        AnswerEvent::Refused,
        AnswerEvent::Submitted,
        AnswerEvent::Unsubmitted,
        AnswerEvent::Withdrawn,
        AnswerEvent::CutOff,
        AnswerEvent::Lost,
    ];
    for event in events {
        assert_eq!(action_kind(AgentAction::Answer(event)).as_str(), "answer");
    }
}

#[test]
fn the_kept_and_lost_actions_map_to_their_kinds_and_say_their_counts_when_no_detail_is_given() {
    let mapped = [
        (
            AgentAction::EntriesKept { count: 3 },
            "entries_kept",
            "kept across the server restart: 3 waiting entries",
        ),
        (
            AgentAction::EntriesKept { count: 1 },
            "entries_kept",
            "kept across the server restart: 1 waiting entry",
        ),
        (
            AgentAction::EntriesLost { count: 2 },
            "entries_lost",
            "lost at the server start: 2 waiting entries could not be read",
        ),
        (
            AgentAction::EntriesLost { count: 1 },
            "entries_lost",
            "lost at the server start: 1 waiting entry could not be read",
        ),
    ];
    for (action, wire, detail) in mapped {
        assert_eq!(action_kind(action).as_str(), wire);
        assert_eq!(action.standing_detail().as_deref(), Some(detail));
    }
    assert_eq!(AgentAction::Directive.standing_detail(), None);
}

#[test]
fn an_unknown_count_of_lost_entries_has_its_own_words() {
    assert_eq!(
        agent_application::common::models::entries_lost_detail(None),
        "lost at the server start: an unknown number of waiting entries could not be read"
    );
}

#[test]
fn each_structure_action_maps_to_its_kind() {
    let mapped = [
        (AgentAction::StructureChange, "structure_change"),
        (AgentAction::ConfirmationRequested, "confirmation_requested"),
        (AgentAction::ConfirmationDecided, "confirmation_decided"),
        (AgentAction::PendingChangeDropped, "pending_change_dropped"),
        (AgentAction::GuideChange, "guide_change"),
        (AgentAction::References, "references"),
    ];
    for (action, wire) in mapped {
        assert_eq!(action_kind(action).as_str(), wire);
    }
}

#[test]
fn the_records_before_a_panic_reach_the_clients() {
    let hub = EventHub::new();
    let mut events = hub.subscribe();

    let work = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        recorded_and_published(&hub, || {
            RECORDED.with(|recorded| {
                let record = Event::new("action.recorded", serde_json::Map::new());
                recorded.borrow_mut().push(record);
            });
            panic!("the work broke");
        })
    }));

    assert!(work.is_err());
    assert!(
        events
            .try_recv()
            .expect("an event")
            .contains("action.recorded")
    );
}
