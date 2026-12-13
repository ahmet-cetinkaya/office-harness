// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;

use super::*;
use crate::queries::fakes::{FakeNames, FakeReadings, FakeStore, agent, running_session};

const NOW: i64 = 1_800_000_000_000;

fn period_row(number: u128, counted: u64, with: u32, without: u32) -> AgentPeriodUsage {
    AgentPeriodUsage {
        agent_id: agent(number),
        counted,
        cache_read: counted / 2,
        sessions_with_reading: with,
        sessions_without_reading: without,
        latest_session_id: format!("session-{}", agent(number)),
        latest_session_is_open: false,
        latest_plan: None,
        latest_reason: None,
    }
}

fn list(
    period: Vec<AgentPeriodUsage>,
    names: &[(u128, &str)],
    readings: FakeReadings,
) -> UsageList {
    let store = FakeStore {
        period,
        ..FakeStore::default()
    };
    let names = FakeNames(
        names
            .iter()
            .map(|(number, name)| (agent(*number), (*name).to_owned()))
            .collect::<HashMap<_, _>>(),
    );
    ListUsageHandler::new(Arc::new(store), Arc::new(names), Arc::new(readings))
        .handle(
            Period::Days7,
            Timestamp::from_unix_millis(NOW),
            &TimeZone::UTC,
        )
        .expect("list")
}

fn names_of(list: &UsageList) -> Vec<&str> {
    list.rows.iter().map(|row| row.name.as_str()).collect()
}

#[test]
fn rows_go_by_counted_tokens_then_rows_without_a_number_and_ties_by_name() {
    let mut without_number = period_row(4, 0, 0, 1);
    without_number.latest_reason = Some(ReasonRecord {
        code: NoReading::CliUnsupported,
        detail: None,
    });
    let result = list(
        vec![
            period_row(1, 100, 1, 0),
            without_number,
            period_row(2, 300, 1, 0),
            period_row(3, 100, 1, 0),
        ],
        &[(1, "Zed"), (2, "Mid"), (3, "Abe"), (4, "Aaa")],
        FakeReadings::default(),
    );

    assert_eq!(names_of(&result), ["Mid", "Abe", "Zed", "Aaa"]);
    assert_eq!(result.uncounted_agents, 1);
    assert_eq!(result.total_counted, 500);
}

#[test]
fn ties_go_by_name_without_case() {
    let result = list(
        vec![period_row(1, 100, 1, 0), period_row(2, 100, 1, 0)],
        &[(1, "beta"), (2, "Zeta")],
        FakeReadings::default(),
    );

    assert_eq!(names_of(&result), ["beta", "Zeta"]);
}

#[test]
fn a_failed_name_lookup_fails_the_list_instead_of_showing_a_deleted_agent() {
    struct BrokenNames;
    impl AgentNames for BrokenNames {
        fn name_of(&self, _: AgentId) -> Result<Option<String>, UsageApplicationError> {
            Err(UsageApplicationError::Storage {
                message: "down".to_owned(),
                is_disk_failure: false,
            })
        }
    }
    let store = FakeStore {
        period: vec![period_row(1, 100, 1, 0)],
        ..FakeStore::default()
    };

    let result = ListUsageHandler::new(
        Arc::new(store),
        Arc::new(BrokenNames),
        Arc::new(FakeReadings::default()),
    )
    .handle(
        Period::Days7,
        Timestamp::from_unix_millis(NOW),
        &TimeZone::UTC,
    );

    assert!(matches!(result, Err(UsageApplicationError::Storage { .. })));
}

#[test]
fn shares_have_one_decimal_and_are_zero_while_the_total_is_zero() {
    let result = list(
        vec![period_row(1, 1, 1, 0), period_row(2, 2, 1, 0)],
        &[(1, "A"), (2, "B")],
        FakeReadings::default(),
    );
    assert_eq!(result.rows[0].share_percent, 66.7);
    assert_eq!(result.rows[1].share_percent, 33.3);

    let zero = list(
        vec![period_row(1, 0, 1, 0)],
        &[(1, "A")],
        FakeReadings::default(),
    );
    assert_eq!(zero.rows[0].share_percent, 0.0);
}

#[test]
fn a_partial_row_keeps_its_numbers_and_says_so() {
    let result = list(
        vec![period_row(1, 40, 1, 2)],
        &[(1, "A")],
        FakeReadings::default(),
    );

    assert_eq!(
        result.rows[0].reading,
        RowReading::Counted {
            counted: 40,
            cache_read: 20,
            partial: true
        }
    );
    assert_eq!(result.uncounted_agents, 0);
}

#[test]
fn a_running_session_without_a_stored_reason_gives_the_reason_of_its_state() {
    let mut running = period_row(1, 0, 0, 1);
    running.latest_session_is_open = true;
    running.latest_session_id = format!("session-{}", agent(1));
    let readings = FakeReadings(HashMap::from([(
        agent(1),
        running_session(
            agent(1),
            ReadingState::Stale {
                reason: NoReading::UnknownForm,
            },
        ),
    )]));

    let result = list(vec![running], &[(1, "A")], readings);

    assert_eq!(
        result.rows[0].reading,
        RowReading::NoReading(ReasonRecord {
            code: NoReading::UnknownForm,
            detail: None
        })
    );
}

#[test]
fn an_ended_session_without_a_stored_reason_says_not_yet() {
    let result = list(
        vec![period_row(1, 0, 0, 1)],
        &[(1, "A")],
        FakeReadings::default(),
    );

    assert_eq!(
        result.rows[0].reading,
        RowReading::NoReading(ReasonRecord {
            code: NoReading::NotYet,
            detail: None
        })
    );
}

#[test]
fn an_agent_that_no_longer_exists_shows_its_kept_name_with_the_mark_deleted() {
    let store = FakeStore {
        period: vec![period_row(1, 10, 1, 0), period_row(2, 5, 1, 0)],
        deleted: vec![(agent(1), "Gone".to_owned())],
        ..FakeStore::default()
    };
    let handler = ListUsageHandler::new(
        Arc::new(store),
        Arc::new(FakeNames::default()),
        Arc::new(FakeReadings::default()),
    );

    let result = handler
        .handle(
            Period::Days30,
            Timestamp::from_unix_millis(NOW),
            &TimeZone::UTC,
        )
        .expect("list");

    assert_eq!(result.rows[0].name, "Gone");
    assert!(result.rows[0].deleted);
    assert_eq!(result.rows[1].name, agent(2).to_string());
    assert!(result.rows[1].deleted);
}
