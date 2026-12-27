// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use std::sync::Arc;
use std::time::Duration;

use backup_application::{BackupError, ImportResult, OfficeSnapshot, OfficeWriter, SLOT_LIFETIME};
use backup_domain::{
    Agent, Card, CardColumn, Link, Maker, NewTemp, OfficeDocument, Target, Task, TaskSession, write,
};
use hierarchy_domain::AgentAction;
use hierarchy_infrastructure::persistence::backup_store as hierarchy_store;
use hierarchy_infrastructure::persistence::{HierarchyBackupRows, TeamBackupRow};
use kernel::{AgentId, NoRedaction};
use rusqlite::types::Value;
use rusqlite::{Connection, params};

use crate::bridges::office_backup_bridge::OfficeChange;
use crate::bridges::office_backup_fixtures::{
    AGENT_COUNT, Harness, IMPORTED_AT, ManualClock, expected_after_import, golden_document,
    memory_document, schedule, us1_document,
};
use crate::bridges::office_import_plan::ImportPlan;

const SEVEN_KINDS: [&str; 7] = [
    "agents",
    "projects",
    "teams",
    "templates",
    "schedules",
    "cards",
    "tasks",
];

/// Every table that an import writes into, for the failure seam.
const WRITTEN_TABLES: [&str; 16] = [
    "agent_projects",
    "agent_agents",
    "agent_office_additions",
    "agent_tasks",
    "agent_task_sessions",
    "agent_settings",
    "hierarchy_teams",
    "hierarchy_team_members",
    "hierarchy_holds",
    "template_templates",
    "board_cards",
    "schedule_schedules",
    "memory_entries",
    "memory_versions",
    "memory_proposals",
    "audit_actions",
];

fn lone_agent() -> Agent {
    let mut agent = us1_document().agents.remove(0);
    agent.holds.clear();
    agent
}

fn small_document() -> OfficeDocument {
    let mut document = OfficeDocument::empty();
    document.agents.push(lone_agent());
    document.refresh_counts();
    document
}

/// Makes the office hold exactly one record of `kind`.
fn seed_one(harness: &Harness, kind: &str) {
    let mut document = OfficeDocument::empty();
    match kind {
        "agents" => document.agents.push(lone_agent()),
        "projects" => document.projects.push(us1_document().projects.remove(0)),
        "templates" => document
            .templates
            .push(golden_document().templates.remove(0)),
        "schedules" => document.schedules.push(schedule(
            "Lone",
            Target::Agent(Link::NotCarried("Gone".to_owned())),
            Maker::Person(true),
        )),
        "cards" => document.cards.push(Card {
            title: "Lone".to_owned(),
            note: String::new(),
            column: CardColumn::Todo,
            order: 0,
            project: None,
            assignee: Link::None,
        }),
        "tasks" => document.tasks.push(Task {
            task_id: "T-1".to_owned(),
            name: "Lone".to_owned(),
            first_sent_at: 1,
        }),
        "teams" => return seed_team(harness),
        other => panic!("no such kind: {other}"),
    }
    let plan = ImportPlan::of(&document, IMPORTED_AT, &NoRedaction).expect("plan");
    let mut connection = harness.lock();
    let transaction = connection.transaction().expect("transaction");
    plan.write_into(&transaction).expect("seed");
    transaction.commit().expect("commit");
}

/// The product has no team without a lead, so the team is seeded directly.
fn seed_team(harness: &Harness) {
    let rows = HierarchyBackupRows {
        teams: vec![TeamBackupRow {
            id: hierarchy_domain::TeamId::generate().as_uuid_text(),
            name: "Lone".to_owned(),
            project_id: None,
            lead_agent_id: Some(AgentId::generate().to_string()),
            created_at: 1,
        }],
        ..HierarchyBackupRows::default()
    };
    let mut connection = harness.lock();
    let transaction = connection.transaction().expect("transaction");
    hierarchy_store::write(&transaction, &rows).expect("team");
    transaction.commit().expect("commit");
}

fn dump(connection: &Connection, query: &str) -> Vec<Vec<Value>> {
    let mut statement = connection.prepare(query).expect("prepare");
    let columns = statement.column_count();
    statement
        .query_map([], |row| {
            (0..columns)
                .map(|index| row.get::<_, Value>(index))
                .collect()
        })
        .expect("query")
        .collect::<rusqlite::Result<_>>()
        .expect("rows")
}

type KeptRows = (Vec<Vec<Value>>, Vec<Vec<Value>>, Vec<Vec<Value>>);

/// The three dumps under one hold of the lock; a second `lock()` in one
/// statement would wait for the first.
fn kept_rows(harness: &Harness, queries: (&str, &str, &str)) -> KeptRows {
    let connection = harness.lock();
    (
        dump(&connection, queries.0),
        dump(&connection, queries.1),
        dump(&connection, queries.2),
    )
}

fn audit_entries(connection: &Connection) -> Vec<(String, String, String, Option<String>)> {
    let mut statement = connection
        .prepare("SELECT action, result, actor, detail FROM audit_actions ORDER BY id")
        .expect("prepare");
    statement
        .query_map([], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })
        .expect("query")
        .collect::<rusqlite::Result<_>>()
        .expect("rows")
}

fn imported(document: &OfficeDocument) -> Harness {
    let harness = Harness::new();
    harness.bridge.write(document, IMPORTED_AT).expect("import");
    harness
}

fn off_reasons(harness: &Harness) -> Vec<(String, Option<String>)> {
    let connection = harness.lock();
    let mut statement = connection
        .prepare("SELECT name, off_reason FROM schedule_schedules ORDER BY rowid")
        .expect("prepare");
    statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .expect("query")
        .collect::<rusqlite::Result<_>>()
        .expect("rows")
}

#[test]
fn an_office_with_exactly_one_kind_is_refused_naming_that_kind_and_writes_nothing() {
    for kind in SEVEN_KINDS {
        let harness = Harness::new();
        seed_one(&harness, kind);
        let before = harness.row_counts();

        let refused = harness.bridge.write(&small_document(), IMPORTED_AT);

        assert_eq!(
            refused.expect_err("refused"),
            BackupError::OfficeNotEmpty(vec![kind]),
            "kind {kind}"
        );
        assert_eq!(harness.row_counts(), before, "kind {kind}");
    }
}

#[test]
fn an_office_with_only_secrets_settings_a_hold_and_actions_accepts_the_import() {
    let harness = Harness::new();
    {
        let connection = harness.lock();
        connection
            .execute_batch(
                "INSERT INTO secret_secrets (id, name, version, sealed, created_at, updated_at) \
                 VALUES ('s1', 'TOKEN', 1, x'0102', 1, 1); \
                 INSERT INTO secret_grants (secret_id, agent_id) VALUES ('s1', 'someone'); \
                 INSERT INTO secret_store (id, custody) VALUES (1, 'file'); \
                 INSERT INTO agent_settings (key, value) VALUES ('last_view', 'board'); \
                 INSERT INTO hierarchy_holds (scope, set_by, reason, since) \
                 VALUES ('office', 'user', 'pause', 5); \
                 INSERT INTO audit_actions (actor, action, result, at) \
                 VALUES ('user', 'hold', 'ok', 5);",
            )
            .expect("seed");
    }
    let secrets = "SELECT * FROM secret_secrets, secret_grants, secret_store";
    let office_hold = "SELECT * FROM hierarchy_holds WHERE scope = 'office'";
    let kept = (
        "SELECT * FROM agent_settings WHERE key = 'last_view'",
        secrets,
        office_hold,
    );
    let before = kept_rows(&harness, kept);

    harness
        .bridge
        .write(&us1_document(), IMPORTED_AT)
        .expect("accepted");

    let after = kept_rows(&harness, kept);
    assert_eq!(before, after);
    assert_eq!(before.1.len(), 1, "the seeded secret is there");
}

#[test]
fn a_project_made_between_preview_and_confirm_refuses_and_writes_nothing() {
    let harness = Harness::new();
    let service = harness.import_service(Arc::new(ManualClock::default()));
    let text = write(&us1_document()).expect("text");
    let checked = service
        .preview(text.as_bytes(), IMPORTED_AT)
        .expect("the file passes while the office is empty");
    let import_id = service.keep(checked);
    seed_one(&harness, "projects");
    let before = harness.row_counts();

    let refused = service.confirm(&import_id, IMPORTED_AT);

    assert_eq!(
        refused.expect_err("refused"),
        BackupError::OfficeNotEmpty(vec!["projects"])
    );
    assert_eq!(harness.row_counts(), before);
    assert_eq!(
        harness.publisher.changes().len(),
        0,
        "a refused import published a change"
    );
}

#[test]
fn the_office_of_the_first_story_comes_back_equal_except_ids_and_the_worktree() {
    let document = us1_document();
    let harness = imported(&document);

    let exported = harness.bridge.read().expect("read").document;

    assert_eq!(exported, expected_after_import(&document));
    assert_eq!(exported.agents.len(), AGENT_COUNT);
}

#[test]
fn the_import_makes_new_ids_for_agents_projects_and_teams() {
    let document = us1_document();
    let first = imported(&document);
    let second = imported(&document);

    let ids = |harness: &Harness| {
        dump(
            &harness.lock(),
            "SELECT id FROM agent_projects UNION ALL SELECT id FROM agent_agents \
             UNION ALL SELECT id FROM hierarchy_teams",
        )
    };

    let first_ids = ids(&first);
    assert_eq!(first_ids.len(), 3 + AGENT_COUNT + 2);
    assert!(ids(&second).iter().all(|id| !first_ids.contains(id)));
}

#[test]
fn every_agent_is_stopped_every_schedule_off_and_no_cli_session_comes() {
    let harness = imported(&us1_document());

    assert_eq!(
        harness.count_where("agent_agents", "status <> 'stopped'"),
        0
    );
    assert_eq!(
        harness.count_where("agent_agents", "machine_id <> 'machine-1'"),
        0
    );
    assert_eq!(
        harness.count_where("schedule_schedules", "switched_on <> 0"),
        0
    );
    assert_eq!(harness.count_where("agent_sessions", "1 = 1"), 0);
    assert_eq!(harness.count_where("agent_session_processes", "1 = 1"), 0);
    assert_eq!(harness.count_where("agent_task_sessions", "1 = 1"), 3);
    assert_eq!(
        harness.count_where(
            "agent_task_sessions",
            "can_reopen <> 0 OR cli_session_id IS NOT NULL"
        ),
        0
    );
}

#[test]
fn the_off_reasons_follow_what_came_with_the_file() {
    let mut document = OfficeDocument::empty();
    document.agents.push(lone_agent());
    let gone_target = || Target::Agent(Link::NotCarried("Gone".to_owned()));
    let kept_target = || Target::Agent(Link::Ref("a1".to_owned()));
    let gone_maker = || Maker::Agent(Link::NotCarried("Gone maker".to_owned()));
    document.schedules = vec![
        schedule("kept", kept_target(), Maker::Person(true)),
        schedule("target deleted", gone_target(), Maker::Person(true)),
        schedule(
            "parent removed",
            Target::NewTemp(NewTemp {
                parent: Link::NotCarried("Gone lead".to_owned()),
                command: "claude".to_owned(),
                working_folder: Some("/work".to_owned()),
                own_worktree: false,
            }),
            Maker::Person(true),
        ),
        schedule("maker gone", kept_target(), gone_maker()),
        schedule("both gone", gone_target(), gone_maker()),
        schedule(
            "agent made",
            kept_target(),
            Maker::Agent(Link::Ref("a1".to_owned())),
        ),
    ];
    let harness = Harness::new();

    let outcome = harness
        .bridge
        .write(&document, IMPORTED_AT)
        .expect("import");

    let reasons: Vec<(&str, &str)> = [
        ("kept", "imported"),
        ("target deleted", "target_deleted"),
        ("parent removed", "parent_removed"),
        ("maker gone", "maker_gone"),
        ("both gone", "target_deleted"),
        ("agent made", "imported"),
    ]
    .to_vec();
    let stored: Vec<(String, Option<String>)> = off_reasons(&harness);
    assert_eq!(
        stored,
        reasons
            .iter()
            .map(|(name, reason)| ((*name).to_owned(), Some((*reason).to_owned())))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        outcome.schedule_off_reasons,
        reasons
            .iter()
            .map(|(_, reason)| (*reason).to_owned())
            .collect::<Vec<_>>()
    );
}

#[test]
fn holds_of_the_person_and_of_the_office_come_in_marked_and_the_office_hold_stays_out() {
    let harness = imported(&us1_document());

    let holds = dump(
        &harness.lock(),
        "SELECT set_by, reason, since FROM hierarchy_holds ORDER BY since",
    );

    assert_eq!(
        holds,
        vec![
            vec![
                Value::Text("user".to_owned()),
                Value::Text("Waiting for review".to_owned()),
                Value::Integer(1_700_000_100_000)
            ],
            vec![
                Value::Text("office".to_owned()),
                Value::Text("The plan limit was reached".to_owned()),
                Value::Integer(1_700_000_200_000)
            ],
        ]
    );
    assert_eq!(
        harness.count_where("hierarchy_holds", "scope = 'office'"),
        0
    );
}

#[test]
fn a_card_and_a_task_session_of_a_temp_come_in_without_the_link() {
    let mut document = us1_document();
    document.cards[0].assignee = Link::NotCarried("Tempy".to_owned());
    document.task_sessions.push(TaskSession {
        agent: Link::NotCarried("Tempy".to_owned()),
        task_id: "T-1".to_owned(),
        session_name: "of a temp".to_owned(),
        name_in_cli: false,
        started_at: 1,
        last_used_at: 2,
        last_text: None,
    });
    document.refresh_counts();

    let harness = Harness::new();
    let outcome = harness
        .bridge
        .write(&document, IMPORTED_AT)
        .expect("import");

    assert_eq!(
        harness.count_where("board_cards", "assignee_id IS NULL AND title = 'Card 0'"),
        1
    );
    assert_eq!(outcome.counts.cards, 30);
    assert_eq!(outcome.counts.task_sessions, 3);
    assert_eq!(harness.count_where("agent_task_sessions", "1 = 1"), 3);
    assert_eq!(harness.count_where("agent_tasks", "1 = 1"), 2);
}

#[test]
fn an_agent_whose_parent_is_not_carried_has_no_place_and_no_column_names_a_missing_row() {
    let mut document = us1_document();
    document.agents[3].parent = Link::NotCarried("Gone lead".to_owned());
    document.agents[3].role = Some(backup_domain::AgentRole::Member);
    document.agents[1].parent = Link::NotCarried("Gone ceo".to_owned());
    document.refresh_counts();

    let harness = imported(&document);

    assert_eq!(
        harness.count_where(
            "agent_agents",
            "name IN ('Agent 4', 'Agent 2') AND role IS NULL AND parent_agent_id IS NULL \
             AND team_id IS NULL"
        ),
        2
    );
    assert_eq!(
        harness.count_where(
            "agent_agents",
            "parent_agent_id IS NOT NULL AND parent_agent_id NOT IN (SELECT id FROM agent_agents)"
        ),
        0
    );
    assert_eq!(
        harness.count_where(
            "hierarchy_teams",
            "lead_agent_id NOT IN (SELECT id FROM agent_agents)"
        ),
        0
    );
    assert_eq!(
        harness.count_where(
            "hierarchy_team_members",
            "agent_id NOT IN (SELECT id FROM agent_agents)"
        ),
        0
    );
}

#[test]
fn the_action_record_holds_one_import_and_one_create_for_each_agent_with_counts_only() {
    let harness = imported(&us1_document());

    let entries = audit_entries(&harness.lock());

    assert_eq!(entries.len(), 1 + AGENT_COUNT);
    let (action, result, actor, detail) = &entries[0];
    assert_eq!(
        (action.as_str(), result.as_str(), actor.as_str()),
        ("import", "ok", "user")
    );
    assert_eq!(
        detail.as_deref(),
        Some(
            "projects 3, agents 12, teams 2, templates 4, schedules 5, cards 30, tasks 2, \
             task sessions 3, memory entries 0"
        )
    );
    assert!(entries[1..].iter().all(|(action, result, actor, detail)| {
        action == "create" && result == "ok" && actor == "user" && detail.is_none()
    }));
    assert_eq!(
        harness.count_where(
            "audit_actions",
            "action = 'create' AND target_agent_id IS NOT NULL"
        ),
        i64::try_from(AGENT_COUNT).expect("small")
    );
}

#[test]
fn a_failure_at_any_write_rolls_everything_back() {
    let harness = Harness::new();
    {
        let connection = harness.lock();
        connection
            .execute_batch(
                "CREATE TABLE write_count (n INTEGER); \
                 CREATE TABLE fail_at (n INTEGER); \
                 INSERT INTO fail_at VALUES (0);",
            )
            .expect("scaffolding");
        for table in WRITTEN_TABLES {
            connection
                .execute_batch(&format!(
                    "CREATE TRIGGER fail_{table} BEFORE INSERT ON {table} BEGIN \
                     INSERT INTO write_count VALUES (1); \
                     SELECT RAISE(ABORT, 'injected failure') \
                     WHERE (SELECT COUNT(*) FROM write_count) > (SELECT n FROM fail_at); \
                     END;"
                ))
                .expect("trigger");
        }
    }
    let before = harness.row_counts();
    let mut document = us1_document();
    document.memory_entries = memory_document().memory_entries;

    let mut failures = 0;
    loop {
        harness
            .lock()
            .execute("UPDATE fail_at SET n = ?1", params![failures])
            .expect("seam");
        match harness.bridge.write(&document, IMPORTED_AT) {
            Err(error) => {
                assert!(
                    matches!(error, BackupError::Storage(_)),
                    "write {failures}: {error:?}"
                );
                assert_eq!(harness.row_counts(), before, "failure at write {failures}");
                assert!(harness.publisher.changes().is_empty(), "write {failures}");
                failures += 1;
            }
            Ok(_) => break,
        }
    }

    assert!(failures > 90, "only {failures} writes were tried");
    assert_eq!(harness.count_where("agent_agents", "1 = 1"), 12);
}

#[test]
fn after_the_commit_the_holds_the_idle_time_and_the_events_are_in_force() {
    let harness = Harness::new();
    assert!(
        harness.holds.list().agents.is_empty(),
        "the office held a hold before the import"
    );

    harness
        .bridge
        .write(&us1_document(), IMPORTED_AT)
        .expect("import");

    let listed = harness.holds.list();
    assert_eq!(listed.agents.len(), 2);
    let held_id: String = harness
        .lock()
        .query_row(
            "SELECT id FROM agent_agents WHERE name = 'Agent 1'",
            [],
            |row| row.get(0),
        )
        .expect("held agent");
    let held = AgentId::from_uuid_text(&held_id).expect("id");
    assert!(
        harness
            .holds
            .guard_scheduled(AgentAction::Lifecycle, held, &[])
            .is_err(),
        "a held agent was not refused"
    );
    assert_eq!(harness.idle_time.applied(), [15]);
    let publisher = &harness.publisher;
    for once in [
        OfficeChange::Hierarchy,
        OfficeChange::Holds,
        OfficeChange::Schedules,
        OfficeChange::Cards,
        OfficeChange::Templates,
        OfficeChange::OfficeReplaced,
    ] {
        assert_eq!(publisher.count_of(&once), 1, "{once:?}");
    }
    assert_eq!(publisher.action_recorded_count(), 1);
}

#[test]
fn a_second_confirm_of_one_import_writes_nothing_and_a_cancel_changes_nothing() {
    let harness = Harness::new();
    let service = harness.import_service(Arc::new(ManualClock::default()));
    let text = write(&us1_document()).expect("text");
    let cancelled = service.keep(
        service
            .preview(text.as_bytes(), IMPORTED_AT)
            .expect("passes"),
    );
    let before_cancel = harness.row_counts();
    service.cancel(&cancelled);
    assert_eq!(harness.row_counts(), before_cancel);

    let import_id = service.keep(
        service
            .preview(text.as_bytes(), IMPORTED_AT)
            .expect("passes"),
    );
    service.confirm(&import_id, IMPORTED_AT).expect("confirmed");
    let after_first = harness.row_counts();
    let second = service.confirm(&import_id, IMPORTED_AT);

    assert_eq!(second.expect_err("refused"), BackupError::UnknownImport);
    assert_eq!(harness.row_counts(), after_first);
    assert_eq!(harness.count_where("audit_actions", "action = 'import'"), 1);
    assert!(service.result_text(&import_id).is_ok());
}

#[test]
fn the_result_text_stays_until_the_slot_lifetime_is_over() {
    let harness = Harness::new();
    let clock = Arc::new(ManualClock::default());
    let service = harness.import_service(Arc::clone(&clock));
    let text = write(&us1_document()).expect("text");
    let import_id = service.keep(
        service
            .preview(text.as_bytes(), IMPORTED_AT)
            .expect("passes"),
    );
    let text = service.confirm(&import_id, IMPORTED_AT).expect("confirmed");
    let result: ImportResult = serde_json::from_str(&text).expect("the answer parses");

    clock.advance(SLOT_LIFETIME.saturating_sub(Duration::from_secs(1)));
    assert!(service.result_text(&import_id).is_ok());
    clock.advance(Duration::from_secs(1));

    assert_eq!(
        service.result_text(&import_id),
        Err(BackupError::UnknownImport)
    );
    assert_eq!(result.counts.agents, 12);
    assert_eq!(result.agents_held.len(), 2);
}

/// 0100/FR-008: scopes, states, pins, changes, the kinds of the authors, and
/// the word of the person come back; earlier versions do not.
#[test]
fn the_memory_comes_back_as_the_file_holds_it() {
    let document = memory_document();
    let harness = imported(&document);

    let read = harness.bridge.read().expect("read");

    assert_eq!(read.document.memory_entries, document.memory_entries);
    assert_eq!(read.document.version, document.version);
    assert_eq!(harness.count_where("memory_entries", "version <> 1"), 0);
    assert_eq!(
        harness.count_where("memory_versions", "1 = 1"),
        harness.count_where("memory_entries", "1 = 1")
    );
    // A replace by an agent waits for the person where it did before.
    assert_eq!(
        harness.count_where("memory_entries", "has_person_word = 1 AND pinned_at > 0"),
        1
    );
    let entries = audit_entries(&harness.lock());
    let detail = entries[0].3.as_deref().expect("detail");
    assert!(
        detail.ends_with("memory entries 5; pinned: \"Dates are stored in UTC\""),
        "{detail}"
    );
}
