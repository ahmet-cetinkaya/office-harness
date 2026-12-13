// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{AgentId, Timestamp};
use serde_json::json;
use usage_application::common::interfaces::{ContextReading, ReadingState, SessionUsage};

use super::*;

fn session(state: ReadingState, context: ContextReading) -> AgentSession {
    AgentSession {
        usage: SessionUsage {
            agent_id: AgentId::from_u128(1),
            session_id: "s".to_owned(),
            plan: None,
            started_at: Timestamp::from_unix_millis(10),
            counted: 7,
            cache_read: 3,
            state,
            read_at: Some(Timestamp::from_unix_millis(20)),
            context,
            context_reason: None,
        },
        reason: None,
    }
}

#[test]
fn a_row_with_a_number_has_no_reason_and_a_row_without_one_has_zeros_and_a_reason() {
    let list = UsageList {
        period_start: Timestamp::from_unix_millis(5),
        total_counted: 8,
        total_cache_read: 2,
        uncounted_agents: 1,
        rows: vec![
            UsageRow {
                agent_id: AgentId::from_u128(1),
                name: "Ana".to_owned(),
                deleted: false,
                plan: Some(PlanKey::claude("/plan")),
                reading: RowReading::Counted {
                    counted: 8,
                    cache_read: 2,
                    partial: true,
                },
                share_percent: 100.0,
            },
            UsageRow {
                agent_id: AgentId::from_u128(2),
                name: "Bo".to_owned(),
                deleted: true,
                plan: None,
                reading: RowReading::NoReading(ReasonRecord {
                    code: NoReading::CliUnsupported,
                    detail: None,
                }),
                share_percent: 0.0,
            },
        ],
    };

    let wire = usage_list_json(&list);

    assert_eq!(wire["period_start"], 5);
    assert_eq!(wire["total"], json!({"counted": 8, "cache_read": 2}));
    assert_eq!(wire["uncounted_agents"], 1);
    assert_eq!(
        wire["rows"][0]["plan"],
        json!({"cli": "claude", "folder": "/plan"})
    );
    assert_eq!(wire["rows"][0]["partial"], true);
    assert_eq!(wire["rows"][0]["reason"], json!(null));
    assert_eq!(wire["rows"][1]["plan"], json!(null));
    assert_eq!(wire["rows"][1]["deleted"], true);
    assert_eq!(wire["rows"][1]["counted"], 0);
    assert_eq!(
        wire["rows"][1]["reason"],
        json!({"code": "cli_unsupported", "detail": null})
    );
}

#[test]
fn a_session_names_its_state_and_its_context() {
    let counting = session(
        ReadingState::Counting,
        ContextReading::Share {
            percent: 42.5,
            at: Timestamp::from_unix_millis(30),
        },
    );
    let stale = session(
        ReadingState::Stale {
            reason: NoReading::UnknownForm,
        },
        ContextReading::None {
            reason: NoReading::NoStatusLineData,
        },
    );
    let stale = AgentSession {
        reason: Some(ReasonRecord {
            code: NoReading::UnknownForm,
            detail: None,
        }),
        ..stale
    };

    let wire_counting = session_json(&counting);
    let wire_stale = session_json(&stale);

    assert_eq!(wire_counting["state"], "counting");
    assert_eq!(wire_counting["context"], json!({"percent": 42.5, "at": 30}));
    assert_eq!(wire_counting["context_reason"], json!(null));
    assert_eq!(wire_counting["read_at"], 20);
    assert_eq!(wire_stale["state"], "stale");
    assert_eq!(wire_stale["reason"]["code"], "unknown_form");
    assert_eq!(wire_stale["context"], json!(null));
    assert_eq!(wire_stale["context_reason"]["code"], "no_status_line_data");
}

#[test]
fn a_day_is_written_as_year_month_day() {
    let usage = AgentUsage {
        session: None,
        days: vec![DayUsage {
            date: jiff::civil::date(2026, 3, 9),
            counted: 4,
            cache_read: 1,
        }],
    };

    let wire = agent_usage_json(&usage);

    assert_eq!(wire["session"], json!(null));
    assert_eq!(
        wire["days"][0],
        json!({"date": "2026-03-09", "counted": 4, "cache_read": 1})
    );
}
