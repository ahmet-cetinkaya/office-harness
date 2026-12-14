// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use rusqlite::Connection;
use serde_json::json;
use template_infrastructure::persistence::SCRIPTS;
use template_infrastructure::persistence::backup_store;

use super::*;

const IMPORTED_AT: i64 = 1_800_000_000_000;

fn office_with_env_values() -> Connection {
    let connection = Connection::open_in_memory().expect("open");
    for script in SCRIPTS {
        connection.execute_batch(script).expect("migrate");
    }
    let body = json!({
        "body_version": 1,
        "name_pattern": "worker-{n}",
        "command": "claude",
        "working_folder": null,
        "additions": {
            "flags": [],
            "env": [{"name": "TOKEN", "value": "hunter2"}],
            "startup_prompt": null
        },
        "role": null,
        "own_worktree": false
    });
    connection
        .execute(
            "INSERT INTO template_templates (id, name, name_key, kind, body, updated_at) \
             VALUES ('t1', 'Solo', 'solo', 'agent', ?1, 1)",
            [body.to_string()],
        )
        .expect("insert");
    connection
}

#[test]
fn the_export_carries_no_environment_value() {
    let rows = backup_store::read(&office_with_env_values()).expect("read");

    let records = export_templates(&rows);

    assert_eq!(rows.environment_values_emptied, 1);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].kind, RecordKind::Agent);
    assert_eq!(records[0].name, "Solo");
    assert!(
        !records[0].body.to_string().contains("hunter2"),
        "the body kept an environment value"
    );
}

#[test]
fn a_round_trip_writes_the_same_templates_with_empty_values() {
    let rows = backup_store::read(&office_with_env_values()).expect("read");
    let records = export_templates(&rows);

    let imported = import_templates(&records, IMPORTED_AT);
    let mut target = Connection::open_in_memory().expect("open");
    for script in SCRIPTS {
        target.execute_batch(script).expect("migrate");
    }
    let transaction = target.transaction().expect("transaction");
    backup_store::write(&transaction, &imported).expect("write");
    transaction.commit().expect("commit");

    let again = backup_store::read(&target).expect("read again");
    assert_eq!(again.environment_values_emptied, 0);
    assert_eq!(export_templates(&again), records);
    assert_eq!(again.templates[0].updated_at, IMPORTED_AT);
    assert_ne!(imported.templates[0].id, "t1");
}
