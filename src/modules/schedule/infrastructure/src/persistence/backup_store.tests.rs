// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use std::sync::{Arc, Mutex};

use kernel::{AgentId, ScheduleId};
use schedule_application::common::errors::ScheduleApplicationError;
use schedule_application::common::interfaces::ScheduleStore;
use schedule_domain::{Actor, Changer, ScheduleCap, Target};

use super::*;
use crate::persistence::{SCRIPTS, ScheduleRepository};

const IMPORTED_AT: i64 = 1_800_000_000_000;
const SC016_SCHEDULES: usize = 5;
const LOWERED_CAP: i64 = 3;

fn migrated_connection() -> Connection {
    let connection = Connection::open_in_memory().expect("open");
    for script in SCRIPTS {
        connection.execute_batch(script).expect("migrate");
    }
    connection
}

fn id_text(number: u128) -> String {
    ScheduleId::from_u128(number).to_string()
}

fn agent_text(number: u128) -> String {
    AgentId::from_u128(number).to_string()
}

fn daily_repeat() -> ScheduleBackupRepeat {
    ScheduleBackupRepeat {
        kind: "daily".to_owned(),
        date: None,
        time: Some("08:00".to_owned()),
        days: None,
        hours: None,
    }
}

fn row(number: u128, name: &str) -> ScheduleBackupRow {
    ScheduleBackupRow {
        id: id_text(number),
        name: name.to_owned(),
        text: "ship the report".to_owned(),
        target: ScheduleBackupTarget::Agent {
            agent_id: agent_text(100 + number),
        },
        repeat: daily_repeat(),
        maker: ScheduleBackupMaker::Person,
        off_reason: Some(OffReason::Imported),
        reviewed_scope: None,
    }
}

fn write_rows(connection: &mut Connection, schedules: Vec<ScheduleBackupRow>) {
    let transaction = connection.transaction().expect("transaction");
    write(&transaction, &ScheduleBackupRows { schedules }, IMPORTED_AT).expect("write");
    transaction.commit().expect("commit");
}

#[test]
fn a_written_schedule_is_off_with_its_reason_no_due_time_and_the_import_anchor() {
    let mut connection = migrated_connection();
    let mut agent_made = row(2, "Agent made");
    agent_made.maker = ScheduleBackupMaker::Agent {
        agent_id: agent_text(7),
        name: "Lead".to_owned(),
    };
    agent_made.off_reason = Some(OffReason::MakerGone);
    write_rows(&mut connection, vec![row(1, "Nightly"), agent_made]);

    let history_rows = count_rows(&connection, "schedule_runs");
    let change_rows = count_rows(&connection, "schedule_changes");
    let repository = ScheduleRepository::new(Arc::new(Mutex::new(connection)));
    let listed = repository.list().expect("list");

    assert_eq!(listed.len(), 2);
    let nightly = &listed[1];
    assert!(!nightly.switched_on);
    assert_eq!(nightly.off_reason, Some(OffReason::Imported));
    assert_eq!(nightly.next_due, None);
    assert_eq!(nightly.anchor.as_unix_millis(), IMPORTED_AT);
    assert_eq!(nightly.last_changer, Changer::Office);
    assert_eq!(nightly.maker, Actor::Person);
    assert_eq!(listed[0].off_reason, Some(OffReason::MakerGone));
    assert_eq!(
        listed[0].maker,
        Actor::Agent {
            id: AgentId::from_u128(7),
            name: "Lead".to_owned()
        }
    );
    assert_eq!((history_rows, change_rows), (0, 0));
}

fn count_rows(connection: &Connection, table: &str) -> i64 {
    connection
        .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |stored| {
            stored.get(0)
        })
        .expect("count")
}

#[test]
fn a_read_gives_every_field_back_in_rowid_order() {
    let mut connection = migrated_connection();
    let mut new_temp = row(2, "Temp");
    new_temp.target = ScheduleBackupTarget::NewTemp {
        parent_id: agent_text(5),
        cli_command: "claude".to_owned(),
        working_folder: "/work".to_owned(),
        own_worktree: true,
    };
    new_temp.repeat = ScheduleBackupRepeat {
        kind: "every_hours".to_owned(),
        date: None,
        time: None,
        days: None,
        hours: Some(6),
    };
    new_temp.maker = ScheduleBackupMaker::Agent {
        agent_id: agent_text(9),
        name: "Lead".to_owned(),
    };
    write_rows(&mut connection, vec![row(1, "First"), new_temp.clone()]);

    let read_back = read(&connection).expect("read");

    let mut expected_first = row(1, "First");
    expected_first.off_reason = None;
    new_temp.off_reason = None;
    assert_eq!(read_back.schedules, [expected_first, new_temp]);
}

#[test]
fn five_schedules_are_written_under_a_lowered_cap_and_per_agent_cap_and_none_is_refused() {
    let mut connection = migrated_connection();
    let schedules = (1..=SC016_SCHEDULES as u128)
        .map(|number| {
            let mut made = row(number, &format!("Schedule {number}"));
            made.maker = ScheduleBackupMaker::Agent {
                agent_id: agent_text(7),
                name: "Lead".to_owned(),
            };
            made
        })
        .collect();
    write_rows(&mut connection, schedules);

    let repository = ScheduleRepository::new(Arc::new(Mutex::new(connection)));
    let listed = repository.list().expect("list");

    assert_eq!(listed.len(), SC016_SCHEDULES);
    assert!(listed.iter().all(|schedule| !schedule.switched_on));
    // The caps still bind a make through the service; the write applies none.
    let mut made = listed[0].clone();
    made.id = ScheduleId::from_u128(50);
    made.name = "One more".to_owned();
    assert_eq!(
        repository.save(&made, ScheduleCap::new(LOWERED_CAP).expect("cap")),
        Err(ScheduleApplicationError::CapReached { cap: 3 })
    );
}

#[test]
fn a_name_that_differs_only_in_case_from_a_written_one_is_taken() {
    let mut connection = migrated_connection();
    write_rows(&mut connection, vec![row(1, "Nightly")]);
    let repository = ScheduleRepository::new(Arc::new(Mutex::new(connection)));
    let mut created = repository.list().expect("list").remove(0);
    created.id = ScheduleId::from_u128(50);
    created.name = "NIGHTLY".to_owned();
    created.target = Target::Agent(AgentId::from_u128(1));

    let refused = repository.save(&created, ScheduleCap::default());

    assert!(
        matches!(refused, Err(ScheduleApplicationError::NameTaken { .. })),
        "{refused:?}"
    );
}

#[test]
fn a_name_is_stored_trimmed_and_composed_so_the_key_matches_a_made_one() {
    let mut connection = migrated_connection();
    write_rows(&mut connection, vec![row(1, "  Caf\u{65}\u{301}  ")]);

    let key: String = connection
        .query_row("SELECT name_key FROM schedule_schedules", [], |stored| {
            stored.get(0)
        })
        .expect("key");

    assert_eq!(key, "caf\u{e9}");
}

#[test]
fn kinds_present_names_schedules_only_when_one_is_stored() {
    let mut connection = migrated_connection();
    assert_eq!(kinds_present(&connection), Ok(Vec::new()));
    write_rows(&mut connection, vec![row(1, "Nightly")]);
    assert_eq!(kinds_present(&connection), Ok(vec!["schedules"]));
}

#[test]
fn a_write_that_breaks_the_table_checks_fails_and_rolls_back() {
    let mut connection = migrated_connection();
    let mut broken = row(2, "Broken");
    broken.repeat.kind = "hourly".to_owned();
    let transaction = connection.transaction().expect("transaction");
    let rows = ScheduleBackupRows {
        schedules: vec![row(1, "Fine"), broken],
    };

    assert!(write(&transaction, &rows, IMPORTED_AT).is_err());
    drop(transaction);

    assert_eq!(kinds_present(&connection), Ok(Vec::new()));
}
