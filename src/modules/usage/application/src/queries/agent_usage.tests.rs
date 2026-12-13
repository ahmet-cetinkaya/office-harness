// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;

use jiff::civil::date;
use usage_domain::NoReading;

use super::*;
use crate::queries::fakes::{FakeReadings, FakeStore, agent, running_session};

fn handle(store: FakeStore, readings: FakeReadings) -> AgentUsage {
    AgentUsageHandler::new(Arc::new(store), Arc::new(readings))
        .handle(agent(1), Timestamp::from_unix_millis(0), &TimeZone::UTC)
        .expect("agent usage")
}

#[test]
fn an_agent_without_a_running_session_has_the_days_and_no_session() {
    let days = vec![DayUsage {
        date: date(2026, 5, 2),
        counted: 7,
        cache_read: 3,
    }];
    let store = FakeStore {
        days: days.clone(),
        ..FakeStore::default()
    };

    let usage = handle(store, FakeReadings::default());

    assert_eq!(usage.session, None);
    assert_eq!(usage.days, days);
}

#[test]
fn a_counting_session_has_no_reason() {
    let readings = FakeReadings(HashMap::from([(
        agent(1),
        running_session(agent(1), ReadingState::Counting),
    )]));

    let usage = handle(FakeStore::default(), readings);

    assert_eq!(usage.session.expect("session").reason, None);
}

#[test]
fn a_session_without_a_source_carries_the_stored_text_of_its_reason() {
    let session = running_session(
        agent(1),
        ReadingState::NoSource {
            reason: NoReading::NoSettingsFile,
        },
    );
    let stored = ReasonRecord {
        code: NoReading::NoSettingsFile,
        detail: Some("a fixed office text".to_owned()),
    };
    let store = FakeStore {
        reasons: HashMap::from([(session.session_id.clone(), stored.clone())]),
        ..FakeStore::default()
    };

    let usage = handle(store, FakeReadings(HashMap::from([(agent(1), session)])));

    assert_eq!(usage.session.expect("session").reason, Some(stored));
}

#[test]
fn a_stored_text_of_another_reason_is_not_used() {
    let session = running_session(
        agent(1),
        ReadingState::Stale {
            reason: NoReading::UnknownForm,
        },
    );
    let store = FakeStore {
        reasons: HashMap::from([(
            session.session_id.clone(),
            ReasonRecord {
                code: NoReading::NoSettingsFile,
                detail: Some("old".to_owned()),
            },
        )]),
        ..FakeStore::default()
    };

    let usage = handle(store, FakeReadings(HashMap::from([(agent(1), session)])));

    assert_eq!(
        usage.session.expect("session").reason,
        Some(ReasonRecord {
            code: NoReading::UnknownForm,
            detail: None
        })
    );
}
