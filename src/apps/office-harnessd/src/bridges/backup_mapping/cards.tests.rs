// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use backup_domain::Link;
use board_infrastructure::persistence::SCRIPTS;
use board_infrastructure::persistence::backup_store;
use rusqlite::Connection;

use super::*;

const PROJECT_ID: &str = "project-old";
const AGENT_ID: &str = "agent-old";

fn migrated() -> Connection {
    let connection = Connection::open_in_memory().expect("open");
    for script in SCRIPTS {
        connection.execute_batch(script).expect("migrate");
    }
    connection
}

fn insert_card(connection: &Connection, number: u32, status: &str, assignee: &str, name: &str) {
    connection
        .execute(
            "INSERT INTO board_cards (id, title, note, status, seq, version, request_key, \
             project_id, assignee_id, changed_by, changed_by_name, revision) \
             VALUES (?1, ?2, 'note', ?3, ?4, 5, ?5, ?6, ?7, 'agent', ?8, 9)",
            rusqlite::params![
                format!("00000000-0000-0000-0000-{number:012}"),
                format!("card {number}"),
                status,
                number,
                format!("key-{number}"),
                PROJECT_ID,
                assignee,
                name,
            ],
        )
        .expect("insert");
}

fn export_refs() -> ExportRefs {
    let mut refs = ExportRefs::default();
    refs.projects.insert(PROJECT_ID.to_owned(), "p1".to_owned());
    refs.agents.insert(AGENT_ID.to_owned(), "a1".to_owned());
    refs
}

#[test]
fn cards_export_with_their_links_and_place() {
    let connection = migrated();
    insert_card(&connection, 1, "doing", AGENT_ID, "Ada");
    insert_card(&connection, 2, "todo", "gone-agent", "Grace");
    let rows = backup_store::read(&connection).expect("read");

    let records = export_cards(&rows, &export_refs());

    assert_eq!(records[0].column, CardColumn::Doing);
    assert_eq!(records[0].order, 0);
    assert_eq!(records[0].project.as_deref(), Some("p1"));
    assert_eq!(records[0].assignee, Link::Ref("a1".to_owned()));
    assert_eq!(records[1].assignee, Link::NotCarried("Grace".to_owned()));
}

#[test]
fn cards_import_with_new_ids_links_and_reset_counters() {
    let connection = migrated();
    insert_card(&connection, 1, "doing", AGENT_ID, "Ada");
    insert_card(&connection, 2, "doing", AGENT_ID, "Ada");
    let records = export_cards(
        &backup_store::read(&connection).expect("read"),
        &export_refs(),
    );
    let mut ids = ImportIds::default();
    ids.projects
        .insert("p1".to_owned(), "project-new".to_owned());
    ids.agents.insert("a1".to_owned(), "agent-new".to_owned());

    let rows = import_cards(&records, &ids);
    let mut target = migrated();
    let transaction = target.transaction().expect("transaction");
    backup_store::write(&transaction, &rows).expect("write");
    transaction.commit().expect("commit");

    let again = backup_store::read(&target).expect("read again").cards;
    assert_eq!(again.len(), 2);
    assert_eq!(again[0].title, "card 1");
    assert_eq!(again[1].order, 1);
    assert_eq!(again[0].project_id.as_deref(), Some("project-new"));
    assert_eq!(again[0].assignee_id.as_deref(), Some("agent-new"));
    let reset: (i64, i64, Option<String>) = target
        .query_row(
            "SELECT version, revision, request_key FROM board_cards LIMIT 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .expect("counters");
    assert_eq!(reset, (1, 1, None));
}

#[test]
fn a_not_carried_assignee_gets_an_id_that_matches_no_agent() {
    let record = Card {
        title: "t".to_owned(),
        note: String::new(),
        column: CardColumn::Todo,
        order: 0,
        project: Some("missing".to_owned()),
        assignee: Link::NotCarried("Grace".to_owned()),
    };

    let rows = import_cards(&[record], &ImportIds::default());

    assert!(rows.cards[0].assignee_id.is_some());
    assert_eq!(rows.cards[0].project_id, None);
}
