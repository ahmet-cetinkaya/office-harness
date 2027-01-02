// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex};

use hierarchy_application::commands::send_directive::{
    AnswerEntry, AnswerItemState, Origin, QueuedRename, QueuedTask, QuotedAnswer, Sender,
    WaitingDirective,
};
use hierarchy_application::common::ports::{KeptEntryStore, KeptLoad, KeptRowKey};
use hierarchy_domain::{EntryId, ReportKind};
use kernel::{Actor, AgentId, ScheduleId, Timestamp};
use rusqlite::{Connection, params};

use super::kept_entry_repository::KeptEntryRepository;
use crate::persistence::migrations::SCRIPTS;

const FIRST_TARGET: u128 = 1;
const SECOND_TARGET: u128 = 2;
const SENDER: u128 = 9;
const WALL_MILLIS: i64 = 1_700_000_000_000;
const GOOD_TEXT: &str = "write the report";
const OVER_THE_CAP: usize = 21;

struct Fixture {
    repository: KeptEntryRepository,
    connection: Arc<Mutex<Connection>>,
}

impl Fixture {
    fn new() -> Self {
        Self::on(Connection::open_in_memory().expect("database"))
    }

    fn on(connection: Connection) -> Self {
        connection.execute_batch(&SCRIPTS.concat()).expect("schema");
        Self::on_migrated(connection)
    }

    fn on_migrated(connection: Connection) -> Self {
        let connection = Arc::new(Mutex::new(connection));
        Self {
            repository: KeptEntryRepository::new(Arc::clone(&connection)),
            connection,
        }
    }

    fn execute(&self, sql: &str) {
        self.connection
            .lock()
            .expect("lock")
            .execute_batch(sql)
            .expect("statement");
    }

    /// The stored body of the row of entry `entry`.
    fn body_of(&self, entry: u128) -> String {
        self.connection
            .lock()
            .expect("lock")
            .query_row(
                "SELECT body FROM hierarchy_kept_entries WHERE entry_id = ?1",
                [EntryId::from_u128(entry).as_uuid_text()],
                |row| row.get(0),
            )
            .expect("body")
    }

    fn count(&self) -> i64 {
        self.connection
            .lock()
            .expect("lock")
            .query_row("SELECT COUNT(*) FROM hierarchy_kept_entries", [], |row| {
                row.get(0)
            })
            .expect("count")
    }

    fn insert_raw(&self, columns: &RawRow<'_>) {
        self.connection
            .lock()
            .expect("lock")
            .execute(
                "INSERT INTO hierarchy_kept_entries \
                 (entry_id, target_id, seq, run_id, delivery_id, body) \
                 VALUES (?1, ?2, 1, ?3, ?4, ?5)",
                params![
                    columns.entry_id,
                    columns.target_id,
                    columns.run_id,
                    columns.delivery_id,
                    columns.body
                ],
            )
            .expect("raw row");
    }
}

struct RawRow<'a> {
    entry_id: String,
    target_id: String,
    run_id: Option<i64>,
    delivery_id: Option<&'a str>,
    body: String,
}

fn agent(value: u128) -> AgentId {
    AgentId::from_u128(value)
}

fn entry(target: u128, entry: u128, origin: Origin) -> WaitingDirective {
    WaitingDirective {
        entry_id: EntryId::from_u128(entry),
        version: 3,
        sender: Sender::Agent(agent(SENDER)),
        sender_name: "Ana".to_owned(),
        target: agent(target),
        text: GOOD_TEXT.to_owned(),
        accepted_wall: Timestamp::from_unix_millis(WALL_MILLIS),
        origin,
        from_temp: true,
        typing_begun: false,
    }
}

fn directive(target: u128, id: u128) -> WaitingDirective {
    entry(target, id, Origin::Directive)
}

fn load(fixture: &Fixture) -> KeptLoad {
    fixture.repository.load().expect("load")
}

fn loaded_ids(fixture: &Fixture) -> Vec<EntryId> {
    load(fixture)
        .readable
        .iter()
        .map(|row| row.entry.entry_id)
        .collect()
}

/// A row that reads, as a baseline that every broken row is compared with.
fn good_raw(entry_id: u128) -> RawRow<'static> {
    RawRow {
        entry_id: EntryId::from_u128(entry_id).as_uuid_text(),
        target_id: agent(FIRST_TARGET).as_uuid_text(),
        run_id: None,
        delivery_id: None,
        body: good_body(r#"{"kind":"directive"}"#),
    }
}

fn good_body(origin: &str) -> String {
    format!(
        r#"{{"v":1,"version":1,"sender":{{"kind":"agent","id":"{}"}},"sender_name":"","text":"{GOOD_TEXT}","accepted_wall":{WALL_MILLIS},"from_temp":false,"origin":{origin}}}"#,
        agent(SENDER).as_uuid_text()
    )
}

fn every_origin() -> Vec<Origin> {
    vec![
        Origin::Directive,
        Origin::Report {
            text: "done: it works".to_owned(),
            kind: ReportKind::Done,
        },
        Origin::Report {
            text: "question: which one".to_owned(),
            kind: ReportKind::Question,
        },
        Origin::Objective { by: Actor::User },
        Origin::Objective { by: Actor::Office },
        Origin::Objective {
            by: Actor::Agent(agent(SENDER)),
        },
        Origin::Objective {
            by: Actor::Schedule(ScheduleId::from_u128(5)),
        },
        Origin::EndNotice {
            text: "the temp ended".to_owned(),
        },
        Origin::Scheduled {
            run_id: 7,
            objective: false,
        },
        Origin::Scheduled {
            run_id: 8,
            objective: true,
        },
        Origin::TaskDirective(QueuedTask {
            task_id: "t-1".to_owned(),
            name: "Fix it".to_owned(),
            delivery_id: "delivery-1".to_owned(),
        }),
        Origin::Answer(answer_entry(true)),
        Origin::Answer(answer_entry(false)),
        Origin::References,
    ]
}

fn answer_entry(quoted: bool) -> AnswerEntry {
    AnswerEntry {
        quoted: quoted.then(|| QuotedAnswer {
            report_id: "report-1".to_owned(),
            kind: ReportKind::Blocked,
            at: Timestamp::from_unix_millis(WALL_MILLIS),
            quote: "needs \"make\" ünï".to_owned(),
        }),
        session: "session-1".to_owned(),
        item_state: AnswerItemState {
            report_id: quoted.then(|| "report-1".to_owned()),
            event_id: "event-1".to_owned(),
        },
    }
}

/// A body whose sender is the person, with the origin text that follows.
fn person_body(origin: &str) -> String {
    format!(
        r#"{{"v":1,"version":1,"sender":{{"kind":"person"}},"sender_name":"","text":"{GOOD_TEXT}","accepted_wall":{WALL_MILLIS},"from_temp":false,"origin":{origin}}}"#
    )
}

const GOOD_ANSWER_ORIGIN: &str = r#"{"kind":"answer","quoted":{"report_id":"r","kind":"done","at":5,"quote":"q"},"session":"s","item_state":{"report_id":null,"event_id":"e"}}"#;

#[test]
fn every_origin_kind_and_every_field_round_trips() {
    let fixture = Fixture::new();
    let mut expected = Vec::new();
    for (index, origin) in every_origin().into_iter().enumerate() {
        let mut waiting = entry(FIRST_TARGET, 100 + index as u128, origin);
        waiting.text = format!("line {index}: ünïcode \"quoted\" {{braces}}");
        waiting.sender = match (&waiting.origin, index % 2) {
            (Origin::Answer(_) | Origin::References, _) => Sender::Person,
            (_, 0) => Sender::Agent(agent(SENDER)),
            _ => Sender::Schedule(ScheduleId::from_u128(6)),
        };
        fixture.repository.insert(&waiting).expect("insert");
        expected.push(waiting);
    }

    let loaded = load(&fixture);

    assert_eq!(loaded.unreadable.len(), 0);
    let entries: Vec<_> = loaded
        .readable
        .iter()
        .map(|row| row.entry.clone())
        .collect();
    assert_eq!(entries, expected);
}

/// 0088 D7: a restart drops the startup report and keeps the other rows.
#[test]
fn a_startup_report_is_dropped_at_the_load_and_its_row_goes() {
    let fixture = Fixture::new();
    fixture
        .repository
        .insert(&directive(FIRST_TARGET, 1))
        .expect("insert");
    let report = entry(
        FIRST_TARGET,
        2,
        Origin::StartupReport {
            text: "the report".to_owned(),
        },
    );
    fixture.repository.insert(&report).expect("insert");

    assert_eq!(loaded_ids(&fixture), [EntryId::from_u128(1)]);
    assert_eq!(fixture.count(), 1);
}

/// 0102/FR-003: the start reads the name command, so it can record its end;
/// the person and an agent both send one.
#[test]
fn a_name_command_reads_back_for_the_person_and_for_an_agent() {
    let fixture = Fixture::new();
    let rename = |id| {
        entry(
            FIRST_TARGET,
            id,
            Origin::SessionRename(QueuedRename {
                run_id: "run-1".to_owned(),
                is_second_try: true,
            }),
        )
    };
    let by_agent = rename(1);
    let mut by_person = rename(2);
    by_person.sender = Sender::Person;
    fixture.repository.insert(&by_agent).expect("insert");
    fixture.repository.insert(&by_person).expect("insert");

    let entries: Vec<_> = load(&fixture)
        .readable
        .into_iter()
        .map(|row| row.entry)
        .collect();

    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].origin, by_agent.origin);
    assert_eq!(entries[1].sender, Sender::Person);
}

#[test]
fn a_new_row_has_no_typing_and_keeps_its_accept_time() {
    let fixture = Fixture::new();
    fixture
        .repository
        .insert(&directive(FIRST_TARGET, 1))
        .expect("insert");

    let row = &load(&fixture).readable[0];

    assert!(!row.typing_begun && !row.entry.typing_begun);
    assert_eq!(
        row.entry.accepted_wall,
        Timestamp::from_unix_millis(WALL_MILLIS)
    );
}

#[test]
fn the_row_columns_follow_the_writes() {
    let fixture = Fixture::new();
    let first = directive(FIRST_TARGET, 1);
    let second = directive(SECOND_TARGET, 2);
    fixture.repository.insert(&first).expect("insert");
    fixture.repository.insert(&second).expect("insert");

    fixture
        .repository
        .mark_typing(first.entry_id, true)
        .expect("mark");
    let rows = load(&fixture).readable;
    assert!(rows[0].typing_begun && rows[0].entry.typing_begun);
    assert!(!rows[1].typing_begun);

    fixture
        .repository
        .mark_typing(first.entry_id, false)
        .expect("clear mark");
    assert!(!load(&fixture).readable[0].typing_begun);
}

#[test]
fn update_body_writes_the_new_text_and_version() {
    let fixture = Fixture::new();
    let mut waiting = directive(FIRST_TARGET, 1);
    fixture.repository.insert(&waiting).expect("insert");
    waiting.text = "the edited text".to_owned();
    waiting.version = 4;

    fixture.repository.update_body(&waiting).expect("update");

    assert_eq!(load(&fixture).readable[0].entry, waiting);
}

#[test]
fn a_change_of_a_missing_row_is_an_error_and_a_removal_is_not() {
    let fixture = Fixture::new();
    let missing = directive(FIRST_TARGET, 1);

    assert!(
        fixture
            .repository
            .mark_typing(missing.entry_id, true)
            .is_err()
    );
    assert!(fixture.repository.update_body(&missing).is_err());
    assert!(
        fixture
            .repository
            .replace(missing.entry_id, &missing)
            .is_err()
    );
    assert!(fixture.repository.remove(missing.entry_id).is_ok());
    assert_eq!(fixture.count(), 0);
}

#[test]
fn rows_load_by_target_then_seq_with_one_office_wide_counter() {
    let fixture = Fixture::new();
    for (target, id) in [
        (SECOND_TARGET, 21),
        (FIRST_TARGET, 11),
        (SECOND_TARGET, 22),
        (FIRST_TARGET, 12),
    ] {
        fixture
            .repository
            .insert(&directive(target, id))
            .expect("insert");
    }

    let ids: Vec<_> = loaded_ids(&fixture);

    let expected: Vec<_> = [11, 12, 21, 22].map(EntryId::from_u128).to_vec();
    assert_eq!(ids, expected);
    let seqs: Vec<i64> = fixture
        .connection
        .lock()
        .expect("lock")
        .prepare("SELECT seq FROM hierarchy_kept_entries ORDER BY rowid")
        .expect("prepare")
        .query_map([], |row| row.get(0))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("seqs");
    assert_eq!(seqs, vec![1, 2, 3, 4]);
}

#[test]
fn a_head_insert_loads_before_the_waiting_rows_of_its_target_only() {
    let fixture = Fixture::new();
    for (target, id) in [(FIRST_TARGET, 11), (SECOND_TARGET, 21), (FIRST_TARGET, 12)] {
        fixture
            .repository
            .insert(&directive(target, id))
            .expect("insert");
    }

    fixture
        .repository
        .insert_at_head(&directive(FIRST_TARGET, 13))
        .expect("insert at head");

    let expected: Vec<_> = [13, 11, 12, 21].map(EntryId::from_u128).to_vec();
    assert_eq!(loaded_ids(&fixture), expected);
    fixture
        .repository
        .insert(&directive(FIRST_TARGET, 14))
        .expect("insert");
    let expected: Vec<_> = [13, 11, 12, 14, 21].map(EntryId::from_u128).to_vec();
    assert_eq!(loaded_ids(&fixture), expected);
}

#[test]
fn a_head_insert_loads_after_the_rows_whose_typing_began() {
    let fixture = Fixture::new();
    for id in [11, 12, 13] {
        fixture
            .repository
            .insert(&directive(FIRST_TARGET, id))
            .expect("insert");
    }
    fixture
        .repository
        .mark_typing(EntryId::from_u128(11), true)
        .expect("typing");

    fixture
        .repository
        .insert_at_head(&directive(FIRST_TARGET, 14))
        .expect("insert at head");

    let expected: Vec<_> = [11, 14, 12, 13].map(EntryId::from_u128).to_vec();
    assert_eq!(loaded_ids(&fixture), expected);
}

#[test]
fn a_head_insert_into_an_empty_queue_or_one_of_begun_rows_goes_last() {
    let fixture = Fixture::new();
    fixture
        .repository
        .insert_at_head(&directive(FIRST_TARGET, 11))
        .expect("insert at head");
    fixture
        .repository
        .mark_typing(EntryId::from_u128(11), true)
        .expect("typing");

    fixture
        .repository
        .insert_at_head(&directive(FIRST_TARGET, 12))
        .expect("insert at head");

    let expected: Vec<_> = [11, 12].map(EntryId::from_u128).to_vec();
    assert_eq!(loaded_ids(&fixture), expected);
}

/// The ids of the loaded rows and whether their typing began.
fn loaded_marks(fixture: &Fixture) -> Vec<(EntryId, bool)> {
    load(fixture)
        .readable
        .iter()
        .map(|row| (row.entry.entry_id, row.entry.typing_begun))
        .collect()
}

/// The store calls of the queue, in its order: a push, `take_head` marking
/// the front, `begin_steps` marking the next front, `end_typing_begun`
/// clearing it, and `push_at_head`, which the queue puts after the entries
/// at the front whose typing began. A reload gives the queue's order at
/// every step, and the rows whose typing began stay at the front.
#[test]
fn marks_clears_and_head_inserts_reload_in_the_order_of_the_queue() {
    let fixture = Fixture::new();
    let expected = |rows: &[(u128, bool)]| -> Vec<(EntryId, bool)> {
        rows.iter()
            .map(|&(id, begun)| (EntryId::from_u128(id), begun))
            .collect()
    };
    for id in [11, 12, 13] {
        fixture
            .repository
            .insert(&directive(FIRST_TARGET, id))
            .expect("push");
    }
    let mark = |id: u128, begun: bool| {
        fixture
            .repository
            .mark_typing(EntryId::from_u128(id), begun)
            .expect("mark");
    };
    let insert_at_head = |id: u128| {
        fixture
            .repository
            .insert_at_head(&directive(FIRST_TARGET, id))
            .expect("push at head");
    };

    mark(11, true);
    mark(12, true);
    mark(12, false);
    insert_at_head(14);
    assert_eq!(
        loaded_marks(&fixture),
        expected(&[(11, true), (14, false), (12, false), (13, false)])
    );

    mark(14, true);
    insert_at_head(15);
    assert_eq!(
        loaded_marks(&fixture),
        expected(&[
            (11, true),
            (14, true),
            (15, false),
            (12, false),
            (13, false)
        ])
    );
}

#[test]
fn a_replaced_report_keeps_the_place_of_the_report_it_replaces() {
    let fixture = Fixture::new();
    let report = |id| {
        entry(
            FIRST_TARGET,
            id,
            Origin::Report {
                text: "info: x".to_owned(),
                kind: ReportKind::Info,
            },
        )
    };
    fixture
        .repository
        .insert(&directive(FIRST_TARGET, 1))
        .expect("insert");
    fixture.repository.insert(&report(2)).expect("insert");
    fixture
        .repository
        .insert(&directive(FIRST_TARGET, 3))
        .expect("insert");

    fixture
        .repository
        .replace(EntryId::from_u128(2), &report(4))
        .expect("replace");

    let expected: Vec<_> = [1, 4, 3].map(EntryId::from_u128).to_vec();
    assert_eq!(loaded_ids(&fixture), expected);
    fixture
        .repository
        .insert(&directive(FIRST_TARGET, 5))
        .expect("insert");
    assert_eq!(loaded_ids(&fixture).last(), Some(&EntryId::from_u128(5)));
}

#[test]
fn a_failed_replace_leaves_the_old_row() {
    let fixture = Fixture::new();
    let old = directive(FIRST_TARGET, 1);
    let other = directive(FIRST_TARGET, 2);
    fixture.repository.insert(&old).expect("insert");
    fixture.repository.insert(&other).expect("insert");

    // The new id is taken by another row, so the insert half fails.
    assert!(fixture.repository.replace(old.entry_id, &other).is_err());

    let expected: Vec<_> = [1, 2].map(EntryId::from_u128).to_vec();
    assert_eq!(loaded_ids(&fixture), expected);
}

#[test]
fn the_repository_applies_no_cap() {
    let fixture = Fixture::new();
    for id in 0..OVER_THE_CAP {
        fixture
            .repository
            .insert(&directive(FIRST_TARGET, 1 + id as u128))
            .expect("insert");
    }

    assert_eq!(load(&fixture).readable.len(), OVER_THE_CAP);
}

/// One row for each rule of 0063 data-model "unreadable".
fn broken_rows() -> Vec<(&'static str, RawRow<'static>)> {
    let wrong_run = RawRow {
        run_id: Some(99),
        body: good_body(r#"{"kind":"scheduled","run_id":7,"objective":false}"#),
        ..good_raw(0)
    };
    let missing_run = RawRow {
        run_id: None,
        body: good_body(r#"{"kind":"scheduled","run_id":7,"objective":false}"#),
        ..good_raw(0)
    };
    let wrong_delivery = RawRow {
        delivery_id: Some("other"),
        body: good_body(r#"{"kind":"task_directive","task_id":"t","name":"n","delivery_id":"d"}"#),
        ..good_raw(0)
    };
    let stray_delivery = RawRow {
        delivery_id: Some("d"),
        ..good_raw(0)
    };
    let bodies = [
        ("not json", "this is not json".to_owned()),
        ("empty body", String::new()),
        (
            "other version",
            good_body(r#"{"kind":"directive"}"#).replace(r#""v":1"#, r#""v":2"#),
        ),
        (
            "missing field",
            good_body(r#"{"kind":"directive"}"#).replace(r#""version":1,"#, ""),
        ),
        (
            "wrong type",
            good_body(r#"{"kind":"directive"}"#)
                .replace(r#""from_temp":false"#, r#""from_temp":"no""#),
        ),
        (
            "bad sender id",
            good_body(r#"{"kind":"directive"}"#).replace(&agent(SENDER).as_uuid_text(), "nobody"),
        ),
        ("unknown origin", good_body(r#"{"kind":"from_the_future"}"#)),
        (
            "no report kind",
            good_body(r#"{"kind":"report","text":"x"}"#),
        ),
        (
            "unknown report kind",
            good_body(r#"{"kind":"report","text":"x","report_kind":"loud"}"#),
        ),
        (
            "bad actor",
            good_body(r#"{"kind":"objective","by":"somebody"}"#),
        ),
        (
            "empty text",
            good_body(r#"{"kind":"directive"}"#).replace(GOOD_TEXT, "  "),
        ),
        (
            "control character",
            good_body(r#"{"kind":"directive"}"#).replace(GOOD_TEXT, "a\\u0007b"),
        ),
    ];
    let mut cases: Vec<(&'static str, RawRow<'static>)> = bodies
        .iter()
        .map(|(name, body)| {
            (
                *name,
                RawRow {
                    body: body.clone(),
                    ..good_raw(0)
                },
            )
        })
        .collect();
    cases.push(("run id disagrees", wrong_run));
    cases.push(("run id missing", missing_run));
    cases.push(("delivery id disagrees", wrong_delivery));
    cases.push(("delivery id on a directive", stray_delivery));
    cases.push((
        "bad entry id",
        RawRow {
            entry_id: "not-an-id".to_owned(),
            ..good_raw(0)
        },
    ));
    cases.push((
        "bad target id",
        RawRow {
            target_id: "not-an-id".to_owned(),
            ..good_raw(0)
        },
    ));
    cases
}

#[test]
fn each_unreadable_rule_gives_a_lost_row_and_the_other_rows_stay_readable() {
    for (name, mut case) in broken_rows() {
        let fixture = Fixture::new();
        fixture
            .repository
            .insert(&directive(FIRST_TARGET, 1))
            .expect("good row");
        if case.entry_id != "not-an-id" {
            case.entry_id = EntryId::from_u128(50).as_uuid_text();
        }
        let expected_entry = Some(case.entry_id.clone());
        let expected_target = AgentId::from_uuid_text(&case.target_id);
        let (run_id, delivery_id) = (case.run_id, case.delivery_id.map(str::to_owned));
        fixture.insert_raw(&case);

        let loaded = load(&fixture);

        assert_eq!(
            loaded.readable.len(),
            1,
            "{name}: the good row stays readable"
        );
        assert_eq!(loaded.unreadable.len(), 1, "{name}: one lost row");
        let lost = &loaded.unreadable[0];
        assert_eq!(lost.entry_id, expected_entry, "{name}: entry id");
        assert_eq!(lost.target, expected_target, "{name}: target");
        assert_eq!(lost.run_id, run_id, "{name}: run id");
        assert_eq!(lost.delivery_id, delivery_id, "{name}: delivery id");
    }
}

#[test]
fn a_row_with_a_column_of_the_wrong_type_is_lost_and_the_readable_columns_are_kept() {
    let fixture = Fixture::new();
    fixture.execute(&format!(
        "INSERT INTO hierarchy_kept_entries (entry_id, target_id, seq, run_id, delivery_id, body) \
         VALUES ('{}', '{}', 1, 'seven', 'd-1', 'x')",
        EntryId::from_u128(1).as_uuid_text(),
        agent(FIRST_TARGET).as_uuid_text(),
    ));

    let loaded = load(&fixture);

    assert_eq!(loaded.readable.len(), 0);
    let lost = &loaded.unreadable[0];
    assert_eq!(lost.run_id, None);
    assert_eq!(lost.delivery_id.as_deref(), Some("d-1"));
    assert_eq!(lost.target, Some(agent(FIRST_TARGET)));
}

#[test]
fn remove_all_is_one_transaction() {
    let fixture = Fixture::new();
    for id in 1..=3 {
        fixture
            .repository
            .insert(&directive(FIRST_TARGET, id))
            .expect("insert");
    }
    fixture.execute(&refuse_delete_of(EntryId::from_u128(3)));
    let all: Vec<_> = [1, 2, 3].map(EntryId::from_u128).to_vec();

    assert!(fixture.repository.remove_all(&all).is_err());
    assert_eq!(fixture.count(), 3);

    fixture.execute("DROP TRIGGER refuse_delete");
    fixture.repository.remove_all(&all).expect("remove all");
    assert_eq!(fixture.count(), 0);
}

#[test]
fn clear_is_one_transaction() {
    let fixture = Fixture::new();
    for id in 1..=3 {
        fixture
            .repository
            .insert(&directive(FIRST_TARGET, id))
            .expect("insert");
    }
    fixture.execute(&refuse_delete_of(EntryId::from_u128(3)));

    assert!(fixture.repository.clear().is_err());
    assert_eq!(fixture.count(), 3);

    fixture.execute("DROP TRIGGER refuse_delete");
    fixture.repository.clear().expect("clear");
    assert_eq!(fixture.count(), 0);
}

fn refuse_delete_of(entry_id: EntryId) -> String {
    format!(
        "CREATE TRIGGER refuse_delete BEFORE DELETE ON hierarchy_kept_entries \
         WHEN old.entry_id = '{}' BEGIN SELECT RAISE(ABORT, 'refused'); END",
        entry_id.as_uuid_text()
    )
}

#[test]
fn load_fails_when_the_table_cannot_be_read_and_clear_still_empties_it() {
    let fixture = Fixture::new();
    for id in 1..=2 {
        fixture
            .repository
            .insert(&directive(FIRST_TARGET, id))
            .expect("insert");
    }
    fixture.execute("ALTER TABLE hierarchy_kept_entries DROP COLUMN typing_begun");

    assert!(fixture.repository.load().is_err());

    fixture.repository.clear().expect("clear");
    assert_eq!(fixture.count(), 0);
}

/// 0121/SC-011: the waiting rows of the version before, for a target that did
/// not run, keep their order and the time the 24 hours count from.
#[test]
fn the_rows_of_version_5_load_after_the_step_that_drops_the_counts() {
    let connection = Connection::open_in_memory().expect("database");
    connection
        .execute_batch(&SCRIPTS[..5].concat())
        .expect("version 5");
    for place in (1..=5).rev() {
        connection
            .execute(
                "INSERT INTO hierarchy_kept_entries \
                 (entry_id, target_id, seq, counted_ms, kept_since, body) \
                 VALUES (?1, ?2, ?3, 480000, 42, ?4)",
                params![
                    EntryId::from_u128(place).as_uuid_text(),
                    agent(FIRST_TARGET).as_uuid_text(),
                    i64::try_from(place).expect("place"),
                    good_body(r#"{"kind":"directive"}"#),
                ],
            )
            .expect("old row");
    }

    connection
        .execute_batch(&SCRIPTS[5..].concat())
        .expect("the steps after version 5");

    let loaded = load(&Fixture::on_migrated(connection));
    assert_eq!(loaded.unreadable.len(), 0);
    let ids: Vec<_> = loaded
        .readable
        .iter()
        .map(|row| row.entry.entry_id)
        .collect();
    assert_eq!(ids, [1, 2, 3, 4, 5].map(EntryId::from_u128));
    assert!(
        loaded
            .readable
            .iter()
            .all(|row| row.entry.accepted_wall == Timestamp::from_unix_millis(WALL_MILLIS))
    );
}

#[test]
fn checkpoint_log_leaves_the_write_log_empty_when_no_reader_is_open() {
    let directory = tempfile::tempdir().expect("directory");
    let path = directory.path().join("office.db");
    let connection = Connection::open(&path).expect("database");
    connection
        .query_row("PRAGMA journal_mode = WAL", [], |row| {
            row.get::<_, String>(0)
        })
        .expect("wal mode");
    let fixture = Fixture::on(connection);
    fixture
        .repository
        .insert(&directive(FIRST_TARGET, 1))
        .expect("insert");
    let log = directory.path().join("office.db-wal");
    assert!(std::fs::metadata(&log).expect("log").len() > 0);

    fixture.repository.checkpoint_log().expect("checkpoint");

    assert_eq!(std::fs::metadata(&log).expect("log").len(), 0);
}

#[test]
fn checkpoint_log_fails_when_a_reader_keeps_the_log() {
    let directory = tempfile::tempdir().expect("directory");
    let path = directory.path().join("office.db");
    let connection = Connection::open(&path).expect("database");
    connection
        .query_row("PRAGMA journal_mode = WAL", [], |row| {
            row.get::<_, String>(0)
        })
        .expect("wal mode");
    let fixture = Fixture::on(connection);
    fixture
        .repository
        .insert(&directive(FIRST_TARGET, 1))
        .expect("insert");
    let reader = Connection::open(&path).expect("reader");
    reader.execute_batch("BEGIN").expect("begin");
    reader
        .query_row("SELECT COUNT(*) FROM hierarchy_kept_entries", [], |row| {
            row.get::<_, i64>(0)
        })
        .expect("read");
    fixture
        .repository
        .insert(&directive(FIRST_TARGET, 2))
        .expect("insert");

    assert!(fixture.repository.checkpoint_log().is_err());
}

#[test]
fn a_database_at_version_three_gains_the_table_and_keeps_its_holds() {
    let directory = tempfile::tempdir().expect("directory");
    let path = directory.path().join("office.db");
    {
        let connection = Connection::open(&path).expect("database");
        connection
            .execute_batch(&SCRIPTS[..3].concat())
            .expect("version 3");
        connection
            .execute(
                "INSERT INTO hierarchy_holds (scope, set_by, reason, since) VALUES ('office', 'user', 'pause', 1)",
                [],
            )
            .expect("hold");
    }

    let connection = Connection::open(&path).expect("reopen");
    connection.execute_batch(SCRIPTS[3]).expect("version 4");
    let fixture = Fixture::on_migrated(connection);

    fixture
        .repository
        .insert(&directive(FIRST_TARGET, 1))
        .expect("insert");
    assert_eq!(fixture.count(), 1);
    let holds: i64 = fixture
        .connection
        .lock()
        .expect("lock")
        .query_row("SELECT COUNT(*) FROM hierarchy_holds", [], |row| row.get(0))
        .expect("holds");
    assert_eq!(holds, 1);
}

#[test]
fn remove_raw_deletes_a_row_whose_id_is_no_entry_id_and_nothing_else() {
    let fixture = Fixture::new();
    fixture
        .repository
        .insert(&directive(FIRST_TARGET, 1))
        .expect("insert");
    fixture.execute(&format!(
        "INSERT INTO hierarchy_kept_entries (entry_id, target_id, seq, body) \
         VALUES ('not an id', '{}', 2, 'x')",
        agent(FIRST_TARGET).as_uuid_text(),
    ));
    let loaded = load(&fixture);
    assert_eq!(loaded.unreadable[0].entry_id.as_deref(), Some("not an id"));

    fixture
        .repository
        .remove_raw(&[KeptRowKey::EntryId("not an id".to_owned())])
        .expect("remove raw");

    assert_eq!(fixture.count(), 1);
    assert_eq!(load(&fixture).readable.len(), 1);
}

#[test]
fn an_answer_is_kept_with_a_person_sender_with_no_id_and_every_attribute() {
    let fixture = Fixture::new();
    let mut waiting = entry(FIRST_TARGET, 1, Origin::Answer(answer_entry(true)));
    waiting.sender = Sender::Person;
    waiting.sender_name = String::new();
    fixture.repository.insert(&waiting).expect("insert");

    let body: serde_json::Value = serde_json::from_str(&fixture.body_of(1)).expect("json");

    assert_eq!(body["sender"], serde_json::json!({ "kind": "person" }));
    assert_eq!(
        body["origin"],
        serde_json::json!({
            "kind": "answer",
            "quoted": {
                "report_id": "report-1",
                "kind": "blocked",
                "at": WALL_MILLIS,
                "quote": "needs \"make\" ünï",
            },
            "session": "session-1",
            "item_state": { "report_id": "report-1", "event_id": "event-1" },
        })
    );
}

#[test]
fn a_person_sender_on_any_other_origin_is_unreadable() {
    let origins = [
        r#"{"kind":"directive"}"#,
        r#"{"kind":"report","text":"x","report_kind":"done"}"#,
        r#"{"kind":"objective","by":"user"}"#,
        r#"{"kind":"end_notice","text":"x"}"#,
    ];
    for origin in origins {
        let fixture = Fixture::new();
        fixture.insert_raw(&RawRow {
            body: person_body(origin),
            ..good_raw(1)
        });

        let loaded = load(&fixture);

        assert_eq!(loaded.readable.len(), 0, "{origin}");
        assert_eq!(loaded.unreadable.len(), 1, "{origin}");
    }
}

#[test]
fn a_references_row_is_kept_with_a_person_sender_and_reads_back() {
    let fixture = Fixture::new();
    let mut waiting = entry(FIRST_TARGET, 1, Origin::References);
    waiting.sender = Sender::Person;
    waiting.sender_name = String::new();
    fixture.repository.insert(&waiting).expect("insert");

    let body: serde_json::Value = serde_json::from_str(&fixture.body_of(1)).expect("json");
    let loaded = load(&fixture);

    assert_eq!(body["origin"], serde_json::json!({ "kind": "references" }));
    assert_eq!(body["sender"], serde_json::json!({ "kind": "person" }));
    assert_eq!(loaded.unreadable.len(), 0);
    assert_eq!(loaded.readable[0].entry, waiting);
}

#[test]
fn a_references_row_from_an_agent_is_unreadable() {
    let fixture = Fixture::new();
    fixture.insert_raw(&RawRow {
        body: good_body(r#"{"kind":"references"}"#),
        ..good_raw(1)
    });

    let loaded = load(&fixture);

    assert_eq!(loaded.readable.len(), 0);
    assert_eq!(loaded.unreadable.len(), 1);
}

#[test]
fn an_answer_from_an_agent_or_a_schedule_is_unreadable() {
    let fixture = Fixture::new();
    fixture.insert_raw(&RawRow {
        body: good_body(GOOD_ANSWER_ORIGIN),
        ..good_raw(1)
    });

    let loaded = load(&fixture);

    assert_eq!(loaded.readable.len(), 0);
    assert_eq!(loaded.unreadable.len(), 1);
}

#[test]
fn an_answer_row_that_lacks_or_breaks_a_field_is_unreadable() {
    let control = Fixture::new();
    control.insert_raw(&RawRow {
        body: person_body(GOOD_ANSWER_ORIGIN),
        ..good_raw(1)
    });
    assert_eq!(load(&control).readable.len(), 1, "the whole row reads");
    let cases = [
        (
            "quoted missing",
            GOOD_ANSWER_ORIGIN.replace(
                r#""quoted":{"report_id":"r","kind":"done","at":5,"quote":"q"},"#,
                "",
            ),
        ),
        (
            "session missing",
            GOOD_ANSWER_ORIGIN.replace(r#""session":"s","#, ""),
        ),
        (
            "item state missing",
            GOOD_ANSWER_ORIGIN.replace(r#","item_state":{"report_id":null,"event_id":"e"}"#, ""),
        ),
        (
            "item report id missing",
            GOOD_ANSWER_ORIGIN.replace(r#""report_id":null,"#, ""),
        ),
        (
            "event id missing",
            GOOD_ANSWER_ORIGIN.replace(r#","event_id":"e""#, ""),
        ),
        (
            "unknown quoted kind",
            GOOD_ANSWER_ORIGIN.replace(r#""kind":"done""#, r#""kind":"loud""#),
        ),
        (
            "quoted time not a number",
            GOOD_ANSWER_ORIGIN.replace(r#""at":5"#, r#""at":"soon""#),
        ),
    ];
    for (name, origin) in cases {
        let fixture = Fixture::new();
        fixture.insert_raw(&RawRow {
            body: person_body(&origin),
            ..good_raw(1)
        });

        let loaded = load(&fixture);

        assert_eq!(loaded.readable.len(), 0, "{name}");
        assert_eq!(loaded.unreadable.len(), 1, "{name}");
    }
}

#[test]
fn an_answer_row_with_a_null_quote_and_a_null_report_id_is_readable() {
    let fixture = Fixture::new();
    let origin = r#"{"kind":"answer","quoted":null,"session":"s","item_state":{"report_id":null,"event_id":"e"}}"#;
    fixture.insert_raw(&RawRow {
        body: person_body(origin),
        ..good_raw(1)
    });

    assert_eq!(load(&fixture).readable.len(), 1);
}
