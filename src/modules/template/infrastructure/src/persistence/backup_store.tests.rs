// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use serde_json::Value;
use template_domain::{AdditionsBody, EnvVariable, MemberEntry, NamePattern, TeamBody};

use super::*;
use crate::persistence::SCRIPTS;

const UPDATED_AT: i64 = 1_700_000_000_000;

fn migrated_connection() -> Connection {
    let connection = Connection::open_in_memory().expect("open");
    for script in SCRIPTS {
        connection.execute_batch(script).expect("migrate");
    }
    connection
}

fn agent_with_values(values: &[(&str, Option<&str>)]) -> AgentBody {
    AgentBody {
        name_pattern: NamePattern::new("worker-{n}"),
        command: "claude".to_owned(),
        working_folder: None,
        additions: AdditionsBody {
            flags: Vec::new(),
            env: values
                .iter()
                .map(|(name, value)| EnvVariable {
                    name: (*name).to_owned(),
                    value: value.map(str::to_owned),
                })
                .collect(),
            startup_prompt: None,
        },
        role: None,
        own_worktree: false,
    }
}

fn insert_raw(connection: &Connection, name: &str, kind: TemplateKind, body: &TemplateBody) {
    connection
        .execute(
            INSERT_TEMPLATE,
            params![
                format!("id-{name}"),
                name,
                name.to_lowercase(),
                kind.as_str(),
                body_to_json(body).to_string(),
                UPDATED_AT
            ],
        )
        .expect("insert");
}

fn team_body() -> TemplateBody {
    TemplateBody::Team(TeamBody {
        lead: agent_with_values(&[("TOKEN", Some("secret-lead"))]),
        members: vec![MemberEntry {
            entry: agent_with_values(&[("A", Some("1")), ("B", None), ("C", Some(""))]),
            count: 2,
        }],
    })
}

fn has_no_value(body: &Value) -> bool {
    let text = body.to_string();
    !text.contains("secret-lead") && !text.contains("\"1\"")
}

#[test]
fn reading_empties_every_environment_value_and_counts_them() {
    let connection = migrated_connection();
    insert_raw(&connection, "Squad", TemplateKind::Team, &team_body());
    insert_raw(
        &connection,
        "Solo",
        TemplateKind::Agent,
        &TemplateBody::Agent(agent_with_values(&[("K", Some("v"))])),
    );

    let rows = read(&connection).expect("read");

    assert_eq!(rows.environment_values_emptied, 4);
    assert_eq!(rows.templates.len(), 2);
    assert!(has_no_value(&rows.templates[0].body), "a value was kept");
    let solo = parse_body(TemplateKind::Agent, &rows.templates[1].body).expect("parse");
    let TemplateBody::Agent(solo) = solo else {
        panic!("not an agent body");
    };
    assert_eq!(solo.additions.env[0].value, None);
}

#[test]
fn a_round_trip_keeps_name_kind_and_order() {
    let source = migrated_connection();
    insert_raw(&source, "Squad", TemplateKind::Team, &team_body());
    insert_raw(
        &source,
        "Solo",
        TemplateKind::Agent,
        &TemplateBody::Agent(agent_with_values(&[])),
    );
    let mut rows = read(&source).expect("read");
    for (number, row) in rows.templates.iter_mut().enumerate() {
        row.id = format!("new-{number}");
    }

    let mut target = migrated_connection();
    let transaction = target.transaction().expect("transaction");
    write(&transaction, &rows).expect("write");
    transaction.commit().expect("commit");

    let again = read(&target).expect("read again");
    assert_eq!(again.environment_values_emptied, 0);
    let names: Vec<_> = again
        .templates
        .iter()
        .map(|row| row.name.as_str())
        .collect();
    assert_eq!(names, ["Squad", "Solo"]);
    assert_eq!(again.templates[0].kind, TemplateKind::Team);
    assert_eq!(again.templates[0].body, rows.templates[0].body);
    assert_eq!(again.templates[0].updated_at, UPDATED_AT);
}

#[test]
fn writing_drops_an_environment_value_a_row_still_holds() {
    let mut connection = migrated_connection();
    let rows = TemplateBackupRows {
        templates: vec![TemplateBackupRow {
            id: "new-1".to_owned(),
            name: "Solo".to_owned(),
            kind: TemplateKind::Agent,
            body: body_to_json(&TemplateBody::Agent(agent_with_values(&[(
                "K",
                Some("secret-lead"),
            )]))),
            updated_at: UPDATED_AT,
        }],
        environment_values_emptied: 0,
    };
    let transaction = connection.transaction().expect("transaction");
    write(&transaction, &rows).expect("write");
    transaction.commit().expect("commit");

    let stored: String = connection
        .query_row("SELECT body FROM template_templates", [], |row| row.get(0))
        .expect("body");
    assert!(!stored.contains("secret-lead"), "a value was stored");
}

#[test]
fn a_failing_statement_leaves_the_database_as_it_was() {
    let mut connection = migrated_connection();
    let row = |id: &str, name: &str| TemplateBackupRow {
        id: id.to_owned(),
        name: name.to_owned(),
        kind: TemplateKind::Agent,
        body: body_to_json(&TemplateBody::Agent(agent_with_values(&[]))),
        updated_at: UPDATED_AT,
    };
    let rows = TemplateBackupRows {
        templates: vec![row("new-1", "Solo"), row("new-2", "SOLO")],
        environment_values_emptied: 0,
    };

    let transaction = connection.transaction().expect("transaction");
    let outcome = write(&transaction, &rows);
    drop(transaction);

    assert!(outcome.is_err(), "the second name must collide");
    assert_eq!(
        kinds_present(&connection).expect("kinds"),
        Vec::<&str>::new()
    );
}

#[test]
fn kinds_present_names_templates_only_when_one_is_stored() {
    let connection = migrated_connection();
    assert_eq!(
        kinds_present(&connection).expect("kinds"),
        Vec::<&str>::new()
    );

    insert_raw(
        &connection,
        "Solo",
        TemplateKind::Agent,
        &TemplateBody::Agent(agent_with_values(&[])),
    );

    assert_eq!(kinds_present(&connection).expect("kinds"), ["templates"]);
}
