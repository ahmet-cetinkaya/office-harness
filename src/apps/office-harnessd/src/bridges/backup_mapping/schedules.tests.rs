// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use rusqlite::Connection;
use schedule_infrastructure::persistence::SCRIPTS;
use schedule_infrastructure::persistence::backup_store;

use super::*;

const LEAD_ID: &str = "00000000-0000-0000-0000-000000000007";
const TEMP_ID: &str = "00000000-0000-0000-0000-000000000008";
const IMPORTED_AT: i64 = 1_800_000_000_000;

fn export_refs() -> ExportRefs {
    let mut refs = ExportRefs::default();
    refs.agents.insert(LEAD_ID.to_owned(), "a1".to_owned());
    refs.not_carried_agent_names
        .insert(TEMP_ID.to_owned(), "Helper".to_owned());
    refs
}

fn import_ids() -> ImportIds {
    let mut ids = ImportIds::default();
    ids.agents.insert("a1".to_owned(), "new-lead".to_owned());
    ids
}

fn record(target: Target, maker: Maker) -> Schedule {
    Schedule {
        name: "Nightly".to_owned(),
        text: "ship the report".to_owned(),
        target,
        repeat: Repeat {
            kind: RepeatKind::EveryHours,
            date: None,
            time: None,
            days: None,
            hours: Some(4),
        },
        maker,
    }
}

fn carried() -> Link {
    Link::Ref("a1".to_owned())
}

fn missing() -> Link {
    Link::NotCarried("Gone".to_owned())
}

fn new_temp(parent: Link) -> Target {
    Target::NewTemp(NewTemp {
        parent,
        command: "claude".to_owned(),
        working_folder: Some("/work".to_owned()),
        own_worktree: false,
    })
}

fn reason_of(target: Target, maker: Maker) -> Option<OffReason> {
    let rows = import_schedules(&[record(target, maker)], &import_ids(), &HashMap::new());
    rows.schedules[0].off_reason
}

#[test]
fn the_off_reason_follows_what_the_file_carries() {
    let agent_maker = || Maker::Agent(carried());
    let cases = [
        (
            Target::Agent(carried()),
            Maker::Person(true),
            OffReason::Imported,
        ),
        (Target::Agent(carried()), agent_maker(), OffReason::Imported),
        (new_temp(carried()), agent_maker(), OffReason::Imported),
        (
            Target::Agent(missing()),
            Maker::Person(true),
            OffReason::TargetDeleted,
        ),
        (
            new_temp(missing()),
            Maker::Person(true),
            OffReason::ParentRemoved,
        ),
        (
            Target::Agent(carried()),
            Maker::Agent(missing()),
            OffReason::MakerGone,
        ),
        (
            new_temp(carried()),
            Maker::Agent(missing()),
            OffReason::MakerGone,
        ),
        (
            Target::Agent(missing()),
            Maker::Agent(missing()),
            OffReason::TargetDeleted,
        ),
        (
            new_temp(missing()),
            Maker::Agent(missing()),
            OffReason::ParentRemoved,
        ),
    ];
    for (target, maker, expected) in cases {
        assert_eq!(
            reason_of(target.clone(), maker.clone()),
            Some(expected),
            "{target:?} {maker:?}"
        );
    }
}

#[test]
fn a_not_carried_link_gets_a_fresh_id_and_a_carried_one_its_new_id() {
    let names = HashMap::from([("a1".to_owned(), "Lead".to_owned())]);
    let rows = import_schedules(
        &[
            record(Target::Agent(missing()), Maker::Agent(missing())),
            record(Target::Agent(carried()), Maker::Agent(carried())),
        ],
        &import_ids(),
        &names,
    );
    let ScheduleBackupTarget::Agent { agent_id: fresh } = &rows.schedules[0].target else {
        panic!("agent target");
    };
    assert_ne!(fresh, "new-lead");
    assert_ne!(fresh, "");
    let ScheduleBackupMaker::Agent {
        agent_id: maker_id,
        name: maker_name,
    } = &rows.schedules[0].maker
    else {
        panic!("agent maker");
    };
    assert_ne!(maker_id, fresh);
    assert_eq!(maker_name, "Gone");
    assert_eq!(
        rows.schedules[1].target,
        ScheduleBackupTarget::Agent {
            agent_id: "new-lead".to_owned()
        }
    );
    assert_eq!(
        rows.schedules[1].maker,
        ScheduleBackupMaker::Agent {
            agent_id: "new-lead".to_owned(),
            name: "Lead".to_owned()
        }
    );
}

#[test]
fn a_stored_schedule_exports_and_imports_back_with_links_and_maker_name() {
    let mut connection = Connection::open_in_memory().expect("open");
    for script in SCRIPTS {
        connection.execute_batch(script).expect("migrate");
    }
    let stored = ScheduleBackupRows {
        schedules: vec![ScheduleBackupRow {
            id: ScheduleId::generate().to_string(),
            name: "Agent made".to_owned(),
            text: "go".to_owned(),
            target: ScheduleBackupTarget::NewTemp {
                parent_id: LEAD_ID.to_owned(),
                cli_command: "claude".to_owned(),
                working_folder: "/work".to_owned(),
                own_worktree: true,
            },
            repeat: ScheduleBackupRepeat {
                kind: "daily".to_owned(),
                date: None,
                time: Some("08:00".to_owned()),
                days: None,
                hours: None,
            },
            maker: ScheduleBackupMaker::Agent {
                agent_id: TEMP_ID.to_owned(),
                name: "Helper".to_owned(),
            },
            off_reason: None,
        }],
    };
    let transaction = connection.transaction().expect("transaction");
    backup_store::write(&transaction, &stored, IMPORTED_AT).expect("write");
    transaction.commit().expect("commit");

    let records = export_schedules(
        &backup_store::read(&connection).expect("read"),
        &export_refs(),
    );

    assert_eq!(
        records[0].target,
        Target::NewTemp(NewTemp {
            parent: carried(),
            command: "claude".to_owned(),
            working_folder: Some("/work".to_owned()),
            own_worktree: true,
        })
    );
    assert_eq!(
        records[0].maker,
        Maker::Agent(Link::NotCarried("Helper".to_owned()))
    );
    assert_eq!(records[0].repeat.kind, RepeatKind::Daily);
    let names = HashMap::new();
    let imported = import_schedules(&records, &import_ids(), &names);
    assert_eq!(imported.schedules[0].repeat.time.as_deref(), Some("08:00"));
    assert_eq!(imported.schedules[0].off_reason, Some(OffReason::MakerGone));
}
