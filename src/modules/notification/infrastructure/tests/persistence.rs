// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use std::path::Path;
use std::sync::{Arc, Mutex};

use kernel::{AgentId, Timestamp};
use notification_application::common::interfaces::{
    ConfirmationStore, NeedsYouStore, StoredOpening,
};
use notification_application::queries::list_notifications::LIST_LIMIT;
use notification_domain::{
    AnswerState, AttentionEvent, AttentionKind, ConfirmationAction, ConfirmationItem,
    ConfirmationState, ConfirmationTargetKind, DocumentFormat, ItemAnswer, ItemDocument,
    ItemReport, NeedsYouItem, Notification, NotificationEvent, NotificationId,
};
use notification_infrastructure::persistence::{
    ConfirmationRepository, NeedsYouRepository, NotificationRepository, SCRIPTS,
};
use rusqlite::Connection;

const NOW: Timestamp = Timestamp::from_unix_millis(1_700_000_000_000);

/// Opens the database file like a server start does, with the script applied.
fn open_office(database: &Path) -> NotificationRepository {
    let connection = Connection::open(database).expect("open database");
    migrated(connection)
}

fn memory_office() -> NotificationRepository {
    migrated(Connection::open_in_memory().expect("open"))
}

fn migrated(connection: Connection) -> NotificationRepository {
    NotificationRepository::new(Arc::new(Mutex::new(migrated_connection(connection))))
}

fn migrated_connection(connection: Connection) -> Connection {
    for script in SCRIPTS {
        connection.execute_batch(script).expect("migrate");
    }
    connection
}

fn row(agent_id: AgentId, name: &str, event: NotificationEvent, created_at: i64) -> Notification {
    Notification::new(
        NotificationId::generate(),
        Some(agent_id),
        name.to_owned(),
        event,
        Timestamp::from_unix_millis(created_at),
    )
}

#[test]
fn a_stored_row_reads_back_with_its_copied_name_and_read_time() {
    let repository = memory_office();
    let stored = row(AgentId::generate(), "Ana", NotificationEvent::Exited, 10);
    repository.insert(&stored).expect("insert");

    let listed = repository.list().expect("list");

    assert_eq!(listed, vec![stored]);
}

#[test]
fn the_detail_of_an_auto_hold_reads_back_and_an_old_row_has_none() {
    let repository = memory_office();
    let agent = AgentId::generate();
    let held = row(agent, "Ana", NotificationEvent::AutoHold, 20)
        .with_detail("the limit \"x\"".to_owned());
    let plain = row(agent, "Ana", NotificationEvent::Exited, 10);
    repository.insert(&held).expect("insert");
    repository.insert(&plain).expect("insert");

    let listed = repository.list().expect("list");

    assert_eq!(listed, vec![held, plain]);
}

#[test]
fn the_listing_is_unread_first_then_newest_first() {
    let repository = memory_office();
    let agent = AgentId::generate();
    let mut read_row = row(agent, "Ana", NotificationEvent::Bell, 30);
    read_row.mark_read(Timestamp::from_unix_millis(40));
    repository
        .insert(&row(agent, "Ana", NotificationEvent::Exited, 10))
        .expect("insert");
    repository
        .insert(&row(agent, "Ana", NotificationEvent::Failed, 20))
        .expect("insert");
    repository.insert(&read_row).expect("insert");

    let listed = repository.list().expect("list");

    let times: Vec<i64> = listed
        .iter()
        .map(|notification| notification.created_at.as_unix_millis())
        .collect();
    assert_eq!(times, [20, 10, 30]);
}

#[test]
fn read_rows_of_one_agent_list_newest_created_first() {
    let repository = memory_office();
    let agent = AgentId::generate();
    for created_at in [10, 30, 20] {
        let mut stored = row(agent, "Ana", NotificationEvent::Exited, created_at);
        stored.mark_read(Timestamp::from_unix_millis(40));
        repository.insert(&stored).expect("insert");
    }

    let listed = repository.list().expect("list");

    let times: Vec<i64> = listed
        .iter()
        .map(|notification| notification.created_at.as_unix_millis())
        .collect();
    assert_eq!(times, [30, 20, 10]);
}

#[test]
fn rows_of_one_millisecond_keep_their_insertion_order_newest_first() {
    let repository = memory_office();
    let agent = AgentId::generate();
    // Three events in one millisecond, recorded in this order: the listing
    // repeats it backwards, so the order never depends on the random ids.
    for event in [
        NotificationEvent::Exited,
        NotificationEvent::Failed,
        NotificationEvent::Bell,
    ] {
        repository
            .insert(&row(agent, "Ana", event, 10))
            .expect("insert");
    }

    let listed = repository.list().expect("list");

    let events: Vec<NotificationEvent> = listed.iter().map(|row| row.event).collect();
    assert_eq!(
        events,
        [
            NotificationEvent::Bell,
            NotificationEvent::Failed,
            NotificationEvent::Exited
        ]
    );
}

#[test]
fn the_listing_caps_itself_in_sql_with_the_newest_kept() {
    let repository = memory_office();
    let agent = AgentId::generate();
    for created_at in 0..520 {
        repository
            .insert(&row(agent, "Ana", NotificationEvent::Exited, created_at))
            .expect("insert");
    }

    let listed = repository.list().expect("list");

    let times: Vec<i64> = listed
        .iter()
        .map(|notification| notification.created_at.as_unix_millis())
        .collect();
    assert_eq!(listed.len(), LIST_LIMIT);
    assert_eq!(times[0], 519);
    assert_eq!(times[LIST_LIMIT - 1], 20);
}

#[test]
fn the_unread_listing_filters_and_caps_in_sql() {
    let repository = memory_office();
    let agent = AgentId::generate();
    // 520 rows are stored, every second one already read, so only the 260
    // unread come back and the filter did its work in the query.
    for created_at in 0..520 {
        let mut stored = row(agent, "Ana", NotificationEvent::Exited, created_at);
        if created_at % 2 == 0 {
            stored.mark_read(Timestamp::from_unix_millis(1_000_000));
        }
        repository.insert(&stored).expect("insert");
    }

    let listed = repository.list_unread().expect("unread list");

    assert_eq!(listed.len(), 260);
    assert!(
        listed.iter().all(Notification::is_unread),
        "only unread rows come back"
    );
    // The newest unread of the 260 are the odd created times from 519 down.
    assert_eq!(listed[0].created_at.as_unix_millis(), 519);
}

#[test]
fn unread_rows_of_one_agent_come_alone_and_oldest_first() {
    let repository = memory_office();
    let ana = AgentId::generate();
    let raj = AgentId::generate();
    let mut read_row = row(ana, "Ana", NotificationEvent::Exited, 5);
    read_row.mark_read(NOW);
    repository.insert(&read_row).expect("insert");
    repository
        .insert(&row(ana, "Ana", NotificationEvent::Bell, 20))
        .expect("insert");
    repository
        .insert(&row(ana, "Ana", NotificationEvent::Failed, 10))
        .expect("insert");
    repository
        .insert(&row(raj, "Raj", NotificationEvent::Exited, 30))
        .expect("insert");

    let listed = repository
        .list_unread_for_agent(ana)
        .expect("unread of ana");

    let times: Vec<i64> = listed
        .iter()
        .map(|notification| notification.created_at.as_unix_millis())
        .collect();
    assert_eq!(times, [10, 20]);
}

#[test]
fn an_update_persists_the_read_time() {
    let database = tempfile::tempdir().expect("folder");
    let repository = open_office(&database.path().join("office.db"));
    let stored = row(AgentId::generate(), "Ana", NotificationEvent::Bell, 10);
    repository.insert(&stored).expect("insert");
    let mut read_row = repository.find(stored.id).expect("find").expect("stored");
    read_row.mark_read(NOW);

    repository.update(&read_row).expect("update");

    let reread = repository.find(stored.id).expect("find").expect("stored");
    assert_eq!(reread.read_at, Some(NOW));
}

#[test]
fn a_row_stays_listed_when_no_agent_row_exists_anywhere() {
    let repository = memory_office();
    // No agent module table exists in this database at all: the row carries
    // the agent name itself, so it lists regardless.
    let stored = row(
        AgentId::generate(),
        "Deleted Ana",
        NotificationEvent::Exited,
        10,
    );
    repository.insert(&stored).expect("insert");

    let listed = repository.list().expect("list");

    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].agent_name, "Deleted Ana");
}

fn waiting_item(agent_id: AgentId, first_event_at: i64) -> NeedsYouItem {
    NeedsYouItem {
        agent_id,
        first_event_at: Timestamp::from_unix_millis(first_event_at),
        latest: AttentionEvent {
            kind: AttentionKind::WaitingForInput,
            detail: Some("5000".to_owned()),
            at: Timestamp::from_unix_millis(first_event_at + 5),
        },
        origin: Some(NotificationId::generate()),
        report: None,
        waits_only: true,
        latest_id: NotificationId::generate().as_uuid_text(),
        latest_session: None,
        answer: None,
    }
}

#[test]
fn needs_you_items_survive_closing_and_reopening_the_database() {
    let database = tempfile::tempdir().expect("folder");
    let path = database.path().join("office.db");
    let stored = waiting_item(AgentId::generate(), 10);
    {
        let connection = Connection::open(&path).expect("open database");
        let repository =
            NeedsYouRepository::new(Arc::new(Mutex::new(migrated_connection(connection))));
        repository.save(&stored).expect("save");
    }

    let reopened = NeedsYouRepository::new(Arc::new(Mutex::new(
        Connection::open(&path).expect("reopen database"),
    )));

    assert_eq!(reopened.list().expect("list"), vec![stored]);
}

#[test]
fn saving_a_second_item_of_one_agent_replaces_the_first() {
    let connection = migrated_connection(Connection::open_in_memory().expect("open"));
    let repository = NeedsYouRepository::new(Arc::new(Mutex::new(connection)));
    let agent = AgentId::generate();
    repository.save(&waiting_item(agent, 10)).expect("save");
    let replacement = waiting_item(agent, 20);
    repository.save(&replacement).expect("save again");

    assert_eq!(repository.list().expect("list"), vec![replacement]);
}

#[test]
fn an_item_is_removed_by_agent_and_by_origin() {
    let connection = migrated_connection(Connection::open_in_memory().expect("open"));
    let repository = NeedsYouRepository::new(Arc::new(Mutex::new(connection)));
    let by_agent = waiting_item(AgentId::generate(), 10);
    let by_origin = waiting_item(AgentId::generate(), 20);
    repository.save(&by_agent).expect("save");
    repository.save(&by_origin).expect("save");
    let origin = by_origin.origin.expect("origin");

    assert!(repository.remove(by_agent.agent_id).expect("remove"));
    assert!(!repository.remove(by_agent.agent_id).expect("remove again"));
    assert!(
        repository
            .remove_by_origin(origin)
            .expect("remove by origin")
    );
    assert_eq!(repository.list().expect("list"), []);
}

#[test]
fn a_database_at_notification_0002_upgrades_with_every_row_intact() {
    let handle = Arc::new(Mutex::new(Connection::open_in_memory().expect("open")));
    let (up_to_0002, from_0003) = SCRIPTS.split_at(2);
    for script in up_to_0002 {
        handle
            .lock()
            .expect("lock")
            .execute_batch(script)
            .expect("migrate to 0002");
    }
    let repository = NotificationRepository::new(Arc::clone(&handle));
    let mut read_row = row(AgentId::generate(), "Ana", NotificationEvent::Failed, 10);
    read_row.mark_read(NOW);
    let held = row(AgentId::generate(), "Raj", NotificationEvent::AutoHold, 20)
        .with_detail("the limit".to_owned());
    repository.insert(&read_row).expect("insert");
    repository.insert(&held).expect("insert");

    for script in from_0003 {
        handle
            .lock()
            .expect("lock")
            .execute_batch(script)
            .expect("migrate to 0003");
    }

    assert_eq!(repository.list().expect("list"), vec![held, read_row]);
}

#[test]
fn a_report_on_an_item_reads_back_and_a_0003_item_has_none() {
    let handle = Arc::new(Mutex::new(Connection::open_in_memory().expect("open")));
    let (up_to_0003, from_0004) = SCRIPTS.split_at(3);
    for script in up_to_0003 {
        handle
            .lock()
            .expect("lock")
            .execute_batch(script)
            .expect("migrate to 0003");
    }
    let old_agent = AgentId::generate();
    handle
        .lock()
        .expect("lock")
        .execute(
            "INSERT INTO notification_needs_you \
             (agent_id, first_event_at, latest_kind, latest_detail, latest_at, origin) \
             VALUES (?1, 5, 'bell', NULL, 5, NULL)",
            [old_agent.to_string()],
        )
        .expect("old row");
    for script in from_0004 {
        handle
            .lock()
            .expect("lock")
            .execute_batch(script)
            .expect("migrate to 0004");
    }
    let repository = NeedsYouRepository::new(Arc::clone(&handle));
    let mut reported = waiting_item(AgentId::generate(), 10);
    reported.report = Some(ItemReport::new(
        "question".to_owned(),
        "which branch? \u{241b}[31m".to_owned(),
        Timestamp::from_unix_millis(12),
    ));
    repository.save(&reported).expect("save");

    let old = repository.find(old_agent).expect("find").expect("old item");
    let read = repository.find(reported.agent_id).expect("find");

    assert_eq!(old.report, None);
    assert_eq!(read, Some(reported));
}

#[test]
fn the_waits_only_flag_round_trips_and_a_row_from_before_0022_reads_false() {
    let handle = Arc::new(Mutex::new(Connection::open_in_memory().expect("open")));
    let (up_to_0004, from_0005) = SCRIPTS.split_at(4);
    for script in up_to_0004 {
        handle
            .lock()
            .expect("lock")
            .execute_batch(script)
            .expect("migrate to 0004");
    }
    let old_agent = AgentId::generate();
    handle
        .lock()
        .expect("lock")
        .execute(
            "INSERT INTO notification_needs_you \
             (agent_id, first_event_at, latest_kind, latest_detail, latest_at, origin) \
             VALUES (?1, 5, 'waiting_for_input', NULL, 5, NULL)",
            [old_agent.to_string()],
        )
        .expect("old row");
    for script in from_0005 {
        handle
            .lock()
            .expect("lock")
            .execute_batch(script)
            .expect("migrate to 0005");
    }
    let repository = NeedsYouRepository::new(Arc::clone(&handle));
    let plain = waiting_item(AgentId::generate(), 10);
    let mut mixed = waiting_item(AgentId::generate(), 20);
    mixed.waits_only = false;
    repository.save(&plain).expect("save");
    repository.save(&mixed).expect("save");

    let old = repository.find(old_agent).expect("find").expect("old item");

    assert!(!old.waits_only);
    assert_eq!(repository.find(plain.agent_id).expect("find"), Some(plain));
    assert_eq!(repository.find(mixed.agent_id).expect("find"), Some(mixed));
}

#[test]
fn a_row_without_an_agent_round_trips_lists_and_reads() {
    let repository = memory_office();
    let mut orphan = row(
        AgentId::generate(),
        "Nightly report",
        NotificationEvent::Schedule,
        10,
    )
    .with_detail("missed 2 runs".to_owned());
    orphan.agent_id = None;
    let with_agent = row(AgentId::generate(), "Ana", NotificationEvent::Bell, 20);
    repository.insert(&orphan).expect("insert");
    repository.insert(&with_agent).expect("insert");

    assert_eq!(
        repository.find(orphan.id).expect("find"),
        Some(orphan.clone())
    );
    assert_eq!(repository.list_unread().expect("unread").len(), 2);
    let mut read_row = orphan.clone();
    read_row.mark_read(NOW);
    repository.update(&read_row).expect("update");
    assert_eq!(repository.list_unread().expect("unread"), vec![with_agent]);
    assert_eq!(repository.find(orphan.id).expect("find"), Some(read_row));
}

#[test]
fn the_agent_optional_migration_keeps_every_event_kind_with_its_id_and_read_state() {
    let handle = Arc::new(Mutex::new(Connection::open_in_memory().expect("open")));
    let (before, last) = SCRIPTS.split_at(SCRIPTS.len() - 1);
    for script in before {
        handle
            .lock()
            .expect("lock")
            .execute_batch(script)
            .expect("migrate to the old schema");
    }
    let repository = NotificationRepository::new(Arc::clone(&handle));
    let mut expected = Vec::new();
    for (created_at, event) in (100..).zip(
        NotificationEvent::ALL
            .into_iter()
            .filter(|event| *event != NotificationEvent::Schedule),
    ) {
        let mut stored = row(AgentId::generate(), "Ana", event, created_at);
        if created_at % 2 == 0 {
            stored.mark_read(NOW);
        }
        repository.insert(&stored).expect("insert");
        expected.push(stored);
    }
    let before_listing = repository.list().expect("list before");

    handle
        .lock()
        .expect("lock")
        .execute_batch(last[0])
        .expect("migrate");

    assert_eq!(repository.list().expect("list after"), before_listing);
    for stored in &expected {
        assert_eq!(
            repository.find(stored.id).expect("find"),
            Some(stored.clone())
        );
    }
    let unread = expected.iter().filter(|stored| stored.is_unread()).count();
    assert_eq!(repository.list_unread().expect("unread").len(), unread);
}

fn is_uuid_v4_text(text: &str) -> bool {
    let digits = text.as_bytes();
    text.len() == 36
        && [8, 13, 18, 23].iter().all(|at| digits[*at] == b'-')
        && digits[14] == b'4'
        && matches!(digits[19], b'8' | b'9' | b'a' | b'b')
        && text
            .chars()
            .all(|digit| digit == '-' || matches!(digit, '0'..='9' | 'a'..='f'))
}

#[test]
fn a_0006_database_migrates_to_no_answer_with_distinct_event_ids_and_a_read_writes_nothing() {
    let handle = Arc::new(Mutex::new(Connection::open_in_memory().expect("open")));
    let (up_to_0006, from_0007) = SCRIPTS.split_at(6);
    for script in up_to_0006 {
        handle
            .lock()
            .expect("lock")
            .execute_batch(script)
            .expect("migrate to 0006");
    }
    let old_agents = [
        AgentId::generate(),
        AgentId::generate(),
        AgentId::generate(),
    ];
    for agent in old_agents {
        handle
            .lock()
            .expect("lock")
            .execute(
                "INSERT INTO notification_needs_you \
                 (agent_id, first_event_at, latest_kind, latest_detail, latest_at, origin, \
                 report_kind, report_text, report_at) \
                 VALUES (?1, 5, 'report', 'done', 5, NULL, 'done', 'text', 5)",
                [agent.to_string()],
            )
            .expect("old row");
    }
    for script in from_0007 {
        handle
            .lock()
            .expect("lock")
            .execute_batch(script)
            .expect("migrate to 0007");
    }
    let repository = NeedsYouRepository::new(Arc::clone(&handle));
    let changes_before = handle.lock().expect("lock").total_changes();

    let items = repository.list().expect("list");
    let found = repository.find(old_agents[0]).expect("find");

    assert_eq!(handle.lock().expect("lock").total_changes(), changes_before);
    assert_eq!(items.len(), 3);
    assert!(found.is_some());
    let mut event_ids: Vec<&str> = items.iter().map(|item| item.latest_id.as_str()).collect();
    assert!(event_ids.iter().all(|id| is_uuid_v4_text(id)));
    event_ids.sort_unstable();
    event_ids.dedup();
    assert_eq!(event_ids.len(), 3);
    for item in &items {
        assert_eq!(item.answer, None);
        assert_eq!(item.latest_session, None);
        let report = item.report.as_ref().expect("report");
        assert!(is_uuid_v4_text(&report.id));
        assert_eq!(report.session, None);
    }
}

#[test]
fn the_answer_and_the_ids_round_trip_through_a_save() {
    let repository = memory_office_items();
    let mut item = waiting_item(AgentId::generate(), 10);
    item.latest_session = Some("root-1".to_owned());
    item.report = Some(ItemReport {
        id: "00000000-0000-4000-8000-000000000001".to_owned(),
        kind: "question".to_owned(),
        text: "which?".to_owned(),
        at: Timestamp::from_unix_millis(12),
        session: Some("root-1".to_owned()),
        choices: vec!["Keep, \"all\"".to_owned(), "Remove".to_owned()],
        document: Some(document()),
    });
    item.answer = Some(ItemAnswer {
        entry: "entry-1".to_owned(),
        state: AnswerState::NotDelivered,
        reason: Some("lost at the start".to_owned()),
        text: Some("my own text".to_owned()),
        report_id: Some("00000000-0000-4000-8000-000000000001".to_owned()),
        quoted_kind: Some("question".to_owned()),
        quoted_at: Some(Timestamp::from_unix_millis(12)),
    });

    repository.save(&item).expect("save");

    assert_eq!(repository.find(item.agent_id).expect("find"), Some(item));
}

fn document() -> ItemDocument {
    ItemDocument::new(
        "plan.md".to_owned(),
        DocumentFormat::Markdown,
        12,
        "a".repeat(64),
        Timestamp::from_unix_millis(11),
    )
}

fn memory_office_items() -> NeedsYouRepository {
    NeedsYouRepository::new(Arc::new(Mutex::new(migrated_connection(
        Connection::open_in_memory().expect("open"),
    ))))
}

const REPLACED: &str = "a newer request replaced it";
const MAX_OPEN: usize = 10;

fn confirmations() -> ConfirmationRepository {
    let connection = migrated_connection(Connection::open_in_memory().expect("open"));
    ConfirmationRepository::new(Arc::new(Mutex::new(connection)))
}

fn confirmation(asker: AgentId, action: ConfirmationAction, target: &str) -> ConfirmationItem {
    ConfirmationItem::request(
        asker,
        "Ana".to_owned(),
        action,
        ConfirmationTargetKind::Agent,
        target.to_owned(),
        "Bo".to_owned(),
        NOW,
    )
}

fn open_item(repository: &ConfirmationRepository, item: &ConfirmationItem) -> StoredOpening {
    repository.open(item, REPLACED, MAX_OPEN).expect("open")
}

#[test]
fn a_confirmation_reads_back_with_every_field() {
    let repository = confirmations();
    let mut item = confirmation(AgentId::generate(), ConfirmationAction::OwnChange, "t");
    item.expected_agent_ids = vec!["a".to_owned(), "b".to_owned()];
    item.expected_team_id = Some("team".to_owned());
    item.target_fingerprint = Some("abc".to_owned());
    item.current_command = Some("old".to_owned());
    item.new_command = Some("new".to_owned());
    item.raw_new_command = Some("raw".to_owned());
    item.command_mark = Some("none".to_owned());
    item.document = Some(document());
    open_item(&repository, &item);

    let read = repository.get(&item.id).expect("get");

    assert_eq!(read, Some(item));
}

#[test]
fn a_request_of_the_same_key_makes_the_open_item_stale_in_the_same_write() {
    let repository = confirmations();
    let asker = AgentId::generate();
    let first = confirmation(asker, ConfirmationAction::ArchiveAgent, "t");
    let second = confirmation(asker, ConfirmationAction::ArchiveAgent, "t");
    open_item(&repository, &first);

    let opening = open_item(&repository, &second);

    let StoredOpening::Opened { replaced } = opening else {
        panic!("the cap was not reached");
    };
    let replaced = *replaced.expect("the first item came back");
    assert_eq!(replaced.id, first.id);
    assert_eq!(replaced.state, ConfirmationState::Stale);
    assert_eq!(replaced.reason.as_deref(), Some(REPLACED));
    assert_eq!(repository.list_open().expect("list"), vec![second]);
    assert_eq!(repository.claim(&first.id).expect("claim"), None);
}

#[test]
fn two_grants_of_different_secrets_both_stay_open() {
    let repository = confirmations();
    let asker = AgentId::generate();
    let mut token = confirmation(asker, ConfirmationAction::GrantSecret, "t");
    token.secret_name = Some("TOKEN".to_owned());
    let mut key = confirmation(asker, ConfirmationAction::GrantSecret, "t");
    key.secret_name = Some("KEY".to_owned());
    open_item(&repository, &token);
    open_item(&repository, &key);

    assert_eq!(repository.list_open().expect("list").len(), 2);
}

#[test]
fn the_eleventh_open_item_of_an_asker_is_not_stored_and_a_replacement_is_undone() {
    let repository = confirmations();
    let asker = AgentId::generate();
    let items: Vec<_> = (0..MAX_OPEN)
        .map(|index| {
            confirmation(
                asker,
                ConfirmationAction::ArchiveAgent,
                &format!("t{index}"),
            )
        })
        .collect();
    for item in &items {
        open_item(&repository, item);
    }

    let refused = open_item(
        &repository,
        &confirmation(asker, ConfirmationAction::ArchiveAgent, "extra"),
    );
    let other_asker = open_item(
        &repository,
        &confirmation(
            AgentId::generate(),
            ConfirmationAction::ArchiveAgent,
            "extra",
        ),
    );
    let replacement = open_item(
        &repository,
        &confirmation(asker, ConfirmationAction::ArchiveAgent, "t0"),
    );

    assert_eq!(refused, StoredOpening::CapReached);
    assert!(matches!(other_asker, StoredOpening::Opened { .. }));
    assert!(matches!(
        replacement,
        StoredOpening::Opened { replaced: Some(_) }
    ));
    assert_eq!(repository.list_open().expect("list").len(), MAX_OPEN + 1);
}

#[test]
fn an_open_item_is_claimed_once() {
    let repository = confirmations();
    let item = confirmation(AgentId::generate(), ConfirmationAction::DeleteAgent, "t");
    open_item(&repository, &item);

    let first = repository.claim(&item.id).expect("claim");
    let second = repository.claim(&item.id).expect("claim again");

    assert_eq!(first.expect("claimed").state, ConfirmationState::Deciding);
    assert_eq!(second, None);
    assert_eq!(repository.list_open().expect("list"), vec![]);
}

#[test]
fn a_claimed_item_finishes_once() {
    let repository = confirmations();
    let item = confirmation(AgentId::generate(), ConfirmationAction::DeleteAgent, "t");
    open_item(&repository, &item);
    let at = Timestamp::from_unix_millis(2_000);

    let from_open = repository
        .finish(&item.id, ConfirmationState::Accepted, None, at)
        .expect("finish");
    repository.claim(&item.id).expect("claim");
    let finished = repository
        .finish(&item.id, ConfirmationState::Refused, Some("gone"), at)
        .expect("finish");
    let again = repository
        .finish(&item.id, ConfirmationState::Accepted, None, at)
        .expect("finish again");

    let stored = repository.get(&item.id).expect("get").expect("kept");
    assert!(!from_open);
    assert!(finished);
    assert!(!again);
    assert_eq!(stored.state, ConfirmationState::Refused);
    assert_eq!(stored.reason.as_deref(), Some("gone"));
    assert_eq!(stored.decided_at, Some(at));
}

#[test]
fn a_decline_works_on_an_open_item_only() {
    let repository = confirmations();
    let item = confirmation(AgentId::generate(), ConfirmationAction::DeleteTeam, "t");
    open_item(&repository, &item);

    let declined = repository.decline(&item.id, NOW).expect("decline");
    let again = repository.decline(&item.id, NOW).expect("decline again");

    let declined = declined.expect("declined");
    assert_eq!(declined.state, ConfirmationState::Declined);
    assert_eq!(declined.decided_at, Some(NOW));
    assert_eq!(again, None);
    assert_eq!(repository.claim(&item.id).expect("claim"), None);
}

#[test]
fn an_agent_removal_makes_open_items_stale_as_asker_and_as_agent_target() {
    let repository = confirmations();
    let removed = AgentId::generate();
    let bystander = AgentId::generate();
    let asked_by = confirmation(removed, ConfirmationAction::ArchiveAgent, "t");
    let aimed_at = confirmation(
        bystander,
        ConfirmationAction::DeleteAgent,
        &removed.to_string(),
    );
    let mut team_target = confirmation(
        bystander,
        ConfirmationAction::DeleteTeam,
        &removed.to_string(),
    );
    team_target.target_kind = ConfirmationTargetKind::Team;
    let unrelated = confirmation(bystander, ConfirmationAction::ArchiveAgent, "other");
    for item in [&asked_by, &aimed_at, &team_target, &unrelated] {
        open_item(&repository, item);
    }

    let stale = repository
        .make_stale_for(removed, "the agent was archived", NOW)
        .expect("stale");

    let mut ids: Vec<_> = stale.iter().map(|item| item.id.clone()).collect();
    ids.sort();
    let mut expected = vec![asked_by.id.clone(), aimed_at.id.clone()];
    expected.sort();
    assert_eq!(ids, expected);
    assert!(
        stale
            .iter()
            .all(|item| item.state == ConfirmationState::Stale
                && item.reason.as_deref() == Some("the agent was archived"))
    );
    assert_eq!(repository.list_open().expect("list").len(), 2);
}

#[test]
fn a_deleted_team_or_project_makes_the_open_items_of_its_id_stale() {
    let repository = confirmations();
    let asker = AgentId::generate();
    let mut team_item = confirmation(asker, ConfirmationAction::DeleteTeam, "team-1");
    team_item.target_kind = ConfirmationTargetKind::Team;
    let mut project_item = confirmation(asker, ConfirmationAction::DeleteProject, "project-1");
    project_item.target_kind = ConfirmationTargetKind::Project;
    for item in [&team_item, &project_item] {
        open_item(&repository, item);
    }

    let stale = repository
        .make_stale_of_target("team-1", "the team was deleted", NOW)
        .expect("stale");

    assert_eq!(stale.len(), 1);
    assert_eq!(stale[0].id, team_item.id);
    assert_eq!(repository.list_open().expect("list").len(), 1);
}

#[test]
fn an_item_left_deciding_becomes_stale_and_an_open_one_stays() {
    let repository = confirmations();
    let asker = AgentId::generate();
    let claimed = confirmation(asker, ConfirmationAction::ArchiveAgent, "one");
    let waiting = confirmation(asker, ConfirmationAction::ArchiveAgent, "two");
    for item in [&claimed, &waiting] {
        open_item(&repository, item);
    }
    repository.claim(&claimed.id).expect("claim");

    let stale = repository
        .make_deciding_stale("the office stopped", NOW)
        .expect("stale");

    assert_eq!(stale.len(), 1);
    assert_eq!(stale[0].id, claimed.id);
    assert_eq!(
        repository
            .get(&claimed.id)
            .expect("get")
            .map(|item| item.state),
        Some(ConfirmationState::Stale)
    );
    assert_eq!(repository.list_open().expect("list").len(), 1);
}

#[test]
fn an_own_change_replaces_only_an_open_own_change_of_the_same_field() {
    let repository = confirmations();
    let asker = AgentId::generate();
    let own = |command: Option<&str>, folder: Option<&str>| {
        let mut item = confirmation(asker, ConfirmationAction::OwnChange, &asker.to_string());
        item.raw_new_command = command.map(str::to_owned);
        item.raw_new_folder = folder.map(str::to_owned);
        item
    };
    let first_command = own(Some("one"), None);
    let folder = own(None, Some("/one"));
    for item in [&first_command, &folder] {
        open_item(&repository, item);
    }

    let opened = open_item(&repository, &own(Some("two"), None));

    let StoredOpening::Opened { replaced } = opened else {
        panic!("the item opens");
    };
    assert_eq!(replaced.map(|item| item.id), Some(first_command.id));
    assert_eq!(repository.list_open().expect("list").len(), 2);
}

#[test]
fn a_target_change_makes_only_its_open_grant_items_stale() {
    let repository = confirmations();
    let asker = AgentId::generate();
    let target = AgentId::generate();
    let grant = confirmation(asker, ConfirmationAction::GrantSecret, &target.to_string());
    let archive = confirmation(asker, ConfirmationAction::ArchiveAgent, &target.to_string());
    let other_grant = confirmation(asker, ConfirmationAction::GrantSecret, "other");
    for item in [&grant, &archive, &other_grant] {
        open_item(&repository, item);
    }

    let stale = repository
        .make_grant_items_stale(target, "the command changed", NOW)
        .expect("stale");

    assert_eq!(stale.len(), 1);
    assert_eq!(stale[0].id, grant.id);
    assert_eq!(repository.list_open().expect("list").len(), 2);
}

#[test]
fn an_asker_lists_its_open_items_and_the_ones_created_since() {
    let repository = confirmations();
    let asker = AgentId::generate();
    let mut old = confirmation(asker, ConfirmationAction::ArchiveAgent, "old");
    old.created_at = Timestamp::from_unix_millis(100);
    let mut recent = confirmation(asker, ConfirmationAction::ArchiveAgent, "recent");
    recent.created_at = Timestamp::from_unix_millis(300);
    let mut open_old = confirmation(asker, ConfirmationAction::ArchiveAgent, "open_old");
    open_old.created_at = Timestamp::from_unix_millis(50);
    let other = confirmation(
        AgentId::generate(),
        ConfirmationAction::ArchiveAgent,
        "other",
    );
    for item in [&old, &recent, &open_old, &other] {
        open_item(&repository, item);
    }
    repository.claim(&old.id).expect("claim");
    repository.claim(&recent.id).expect("claim");
    repository
        .finish(&old.id, ConfirmationState::Accepted, None, NOW)
        .expect("finish");
    repository
        .finish(&recent.id, ConfirmationState::Accepted, None, NOW)
        .expect("finish");

    let listed = repository
        .list_for_asker(asker, Timestamp::from_unix_millis(200))
        .expect("list");

    let ids: Vec<_> = listed.iter().map(|item| item.id.as_str()).collect();
    assert_eq!(ids, [open_old.id.as_str(), recent.id.as_str()]);
}

#[test]
fn a_prune_deletes_decided_items_before_the_cutoff_and_keeps_open_ones() {
    let repository = confirmations();
    let asker = AgentId::generate();
    let old = confirmation(asker, ConfirmationAction::ArchiveAgent, "old");
    let recent = confirmation(asker, ConfirmationAction::ArchiveAgent, "recent");
    let open = confirmation(asker, ConfirmationAction::ArchiveAgent, "open");
    for item in [&old, &recent, &open] {
        open_item(&repository, item);
    }
    repository
        .decline(&old.id, Timestamp::from_unix_millis(100))
        .expect("decline");
    repository
        .decline(&recent.id, Timestamp::from_unix_millis(900))
        .expect("decline");

    let removed = repository
        .prune(Timestamp::from_unix_millis(500))
        .expect("prune");

    assert_eq!(removed, 1);
    assert_eq!(repository.get(&old.id).expect("get"), None);
    assert!(repository.get(&recent.id).expect("get").is_some());
    assert!(repository.get(&open.id).expect("get").is_some());
}

#[test]
fn a_row_from_before_the_documents_has_no_choice_and_no_document() {
    let connection = Connection::open_in_memory().expect("open");
    for script in &SCRIPTS[..8] {
        connection.execute_batch(script).expect("migrate");
    }
    let agent = AgentId::generate();
    connection
        .execute(
            "INSERT INTO notification_needs_you \
             (agent_id, first_event_at, latest_kind, latest_at, report_kind, report_text, \
              report_at, waits_only, latest_id, report_id, answer_state) \
             VALUES (?1, 1, 'report', 1, 'question', 'which?', 1, 0, ?2, ?2, 'none')",
            [agent.to_string(), NotificationId::generate().as_uuid_text()],
        )
        .expect("old row");
    connection.execute_batch(SCRIPTS[8]).expect("migrate");
    let repository = NeedsYouRepository::new(Arc::new(Mutex::new(connection)));

    let report = repository
        .find(agent)
        .expect("find")
        .and_then(|item| item.report)
        .expect("report");

    assert_eq!(report.choices, Vec::<String>::new());
    assert_eq!(report.document, None);
}
