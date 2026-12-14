// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use board_domain::CARD_CAP;

use super::*;
use crate::persistence::SCRIPTS;

fn migrated_connection() -> Connection {
    let connection = Connection::open_in_memory().expect("open");
    for script in SCRIPTS {
        connection.execute_batch(script).expect("migrate");
    }
    connection
}

fn card_id(number: u128) -> String {
    CardId::from_u128(number).to_string()
}

fn row(number: u128, status: &str, order: i64) -> CardBackupRow {
    CardBackupRow {
        id: card_id(number),
        title: format!("card {number}"),
        note: "a note".to_owned(),
        status: status.to_owned(),
        order,
        project_id: Some("project-1".to_owned()),
        assignee_id: Some("agent-1".to_owned()),
        kept_agent_name: None,
    }
}

fn write_all(
    connection: &mut Connection,
    cards: Vec<CardBackupRow>,
) -> Result<(), BoardApplicationError> {
    let transaction = connection.transaction().expect("transaction");
    write(&transaction, &BoardBackupRows { cards })?;
    transaction.commit().expect("commit");
    Ok(())
}

#[test]
fn cards_keep_column_order_title_note_project_and_assignee() {
    let mut connection = migrated_connection();
    let cards = vec![
        row(1, "doing", 0),
        row(2, "todo", 1),
        row(3, "todo", 0),
        row(4, "done", 0),
    ];
    write_all(&mut connection, cards.clone()).expect("write");

    let read_back = read(&connection).expect("read").cards;

    let places: Vec<_> = read_back
        .iter()
        .map(|card| (card.status.as_str(), card.order, card.title.as_str()))
        .collect();
    assert_eq!(
        places,
        [
            ("todo", 0, "card 3"),
            ("todo", 1, "card 2"),
            ("doing", 0, "card 1"),
            ("done", 0, "card 4"),
        ]
    );
    assert!(read_back.iter().all(|card| card.note == "a note"
        && card.project_id.as_deref() == Some("project-1")
        && card.assignee_id.as_deref() == Some("agent-1")));
}

#[test]
fn counters_and_history_are_reset_on_write() {
    let mut connection = migrated_connection();
    write_all(&mut connection, vec![row(1, "todo", 0)]).expect("write");

    let (version, revision, request_key, changed_by, changed_by_name): (
        i64,
        i64,
        Option<String>,
        String,
        Option<String>,
    ) = connection
        .query_row(
            "SELECT version, revision, request_key, changed_by, changed_by_name FROM board_cards",
            [],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            },
        )
        .expect("card");

    assert_eq!((version, revision), (1, 1));
    assert_eq!((request_key, changed_by_name), (None, None));
    assert_eq!(changed_by, "person");
}

#[test]
fn the_read_gives_the_name_a_card_kept_for_its_last_agent() {
    let connection = migrated_connection();
    connection
        .execute(
            "INSERT INTO board_cards (id, title, note, status, seq, version, request_key, \
             assignee_id, changed_by, changed_by_name, revision) \
             VALUES (?1, 't', '', 'todo', 1, 7, 'key', 'agent-1', 'agent', 'Ada', 9)",
            [card_id(1)],
        )
        .expect("insert");

    let cards = read(&connection).expect("read").cards;

    assert_eq!(cards[0].kept_agent_name.as_deref(), Some("Ada"));
}

#[test]
fn the_store_does_not_apply_the_card_cap() {
    let mut connection = migrated_connection();
    let over_cap = u128::from(CARD_CAP) + 1;
    let cards = (1..=over_cap)
        .map(|number| row(number, "todo", i64::try_from(number).expect("small")))
        .collect();

    write_all(&mut connection, cards).expect("write");

    assert_eq!(
        read(&connection).expect("read").cards.len() as u128,
        over_cap
    );
}

#[test]
fn a_failing_statement_leaves_the_database_as_it_was() {
    let mut connection = migrated_connection();
    let transaction = connection.transaction().expect("transaction");
    let rows = BoardBackupRows {
        cards: vec![row(1, "todo", 0), row(1, "todo", 1)],
    };

    let outcome = write(&transaction, &rows);
    drop(transaction);

    assert!(outcome.is_err(), "the second card repeats an id");
    assert_eq!(
        kinds_present(&connection).expect("kinds"),
        Vec::<&str>::new()
    );
}

#[test]
fn kinds_present_names_cards_only_when_one_is_stored() {
    let mut connection = migrated_connection();
    assert_eq!(
        kinds_present(&connection).expect("kinds"),
        Vec::<&str>::new()
    );

    write_all(&mut connection, vec![row(1, "todo", 0)]).expect("write");

    assert_eq!(kinds_present(&connection).expect("kinds"), ["cards"]);
}
