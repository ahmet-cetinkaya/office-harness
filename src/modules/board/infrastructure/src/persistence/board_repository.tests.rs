// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;

use board_domain::{
    ACTIVITY_CAP, ActivityKind, AttachmentKind, AttachmentName, CARD_CAP, CommentAuthor,
    CommentText, NOTE_MAX_CHARS, TITLE_MAX_CHARS,
};

use board_application::common::models::NewAttachment;
use board_domain::AttachmentId;

use super::*;
use crate::persistence::{LEDGER_TABLE, SCRIPTS};

/// Script four, `0004_card_comments_activity.sql`, starts the history.
const HISTORY_SCRIPT_INDEX: usize = 3;

fn open(path: &Path) -> Connection {
    let connection = Connection::open(path).expect("open");
    let has_table: bool = connection
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE name = 'board_cards')",
            [],
            |row| row.get(0),
        )
        .expect("probe");
    if !has_table {
        for script in SCRIPTS {
            connection.execute_batch(script).expect("migrate");
        }
    }
    connection
}

fn repository_at(path: &Path) -> BoardRepository {
    BoardRepository::new(Arc::new(Mutex::new(open(path))))
}

fn new_card(number: u128, status: CardStatus) -> NewCard {
    NewCard {
        id: CardId::from_u128(number),
        title: CardTitle::parse(&format!("card {number}")).expect("title"),
        note: CardNote::parse("a note\nwith\ttabs").expect("note"),
        status,
        project_id: None,
        assignee_id: None,
        changer: Changer::Person,
        request_key: format!("key-{number}"),
    }
}

fn status_patch(status: CardStatus) -> CardPatch {
    CardPatch {
        status: Some(status),
        ..CardPatch::default()
    }
}

fn memory_repository() -> BoardRepository {
    let connection = Connection::open_in_memory().expect("open");
    for script in SCRIPTS {
        connection.execute_batch(script).expect("migrate");
    }
    BoardRepository::new(Arc::new(Mutex::new(connection)))
}

#[test]
fn the_ledger_has_its_own_name_and_six_scripts() {
    assert_eq!(LEDGER_TABLE, "board_schema_version");
    assert_eq!(SCRIPTS.len(), 6);
}

#[test]
fn insert_keeps_version_one_and_the_next_seq() {
    let repository = memory_repository();
    let first = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("first");
    let second = repository
        .insert(&new_card(2, CardStatus::Done))
        .expect("second");
    assert_eq!((first.seq, first.version, first.revision), (1, 1, 1));
    assert_eq!(second.seq, 2);
    assert_eq!(first.note.as_str(), "a note\nwith\ttabs");
}

#[test]
fn a_status_change_takes_the_next_seq_and_raises_only_this_version() {
    let repository = memory_repository();
    let first = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("first");
    let second = repository
        .insert(&new_card(2, CardStatus::Todo))
        .expect("second");
    let moved = repository
        .update(first.id, &status_patch(CardStatus::Doing), &Changer::Person)
        .expect("move")
        .expect("card");
    assert_eq!(moved.status, CardStatus::Doing);
    assert_eq!((moved.seq, moved.version, moved.revision), (3, 2, 2));
    let untouched = repository.get(second.id).expect("get").expect("card");
    assert_eq!((untouched.seq, untouched.version), (2, 1));
}

#[test]
fn an_update_of_a_missing_card_changes_nothing() {
    let repository = memory_repository();
    let moved = repository
        .update(
            CardId::from_u128(9),
            &status_patch(CardStatus::Done),
            &Changer::Person,
        )
        .expect("move");
    assert_eq!(moved, None);
    assert_eq!(repository.count(), Ok(0));
}

#[test]
fn a_repeated_request_key_is_refused_and_keeps_one_card() {
    let repository = memory_repository();
    repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("first");
    let repeat = NewCard {
        id: CardId::from_u128(2),
        ..new_card(1, CardStatus::Todo)
    };
    let error = repository.insert(&repeat).expect_err("unique key");
    assert!(matches!(
        error,
        BoardApplicationError::Storage {
            is_disk_failure: false,
            ..
        }
    ));
    assert_eq!(repository.count(), Ok(1));
    let found = repository.find_by_key("key-1").expect("find");
    assert_eq!(found.map(|card| card.id), Some(CardId::from_u128(1)));
}

#[test]
fn a_status_outside_the_four_is_refused_by_the_table() {
    let repository = memory_repository();
    let result = repository.connection().execute(
        "INSERT INTO board_cards (id, title, note, status, seq, version) \
         VALUES ('x', 't', '', 'later', 1, 1)",
        [],
    );
    assert!(result.is_err());
}

/// A long note of characters of one, two, three, and four bytes keeps its
/// first `BODY_START_CHARACTERS` characters, whole, in the list.
#[test]
fn the_list_carries_the_start_of_a_long_multi_byte_note() {
    let repository = memory_repository();
    let note: String = "a\u{e9}\u{20ac}\u{1f600}".repeat(NOTE_MAX_CHARS / 4);
    let card = NewCard {
        note: CardNote::parse(&note).expect("note"),
        ..new_card(1, CardStatus::Todo)
    };
    repository.insert(&card).expect("insert");

    let listed = repository.list().expect("list");

    let expected: String = note.chars().take(BODY_START_CHARACTERS).collect();
    assert_eq!(listed[0].body_start, expected);
    assert_eq!(listed[0].body_start.chars().count(), BODY_START_CHARACTERS);
}

#[test]
fn the_list_has_no_notes_and_follows_seq() {
    let repository = memory_repository();
    let first = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("first");
    repository
        .insert(&new_card(2, CardStatus::Todo))
        .expect("second");
    repository
        .update(first.id, &status_patch(CardStatus::Done), &Changer::Person)
        .expect("move");
    let ids: Vec<_> = repository
        .list()
        .expect("list")
        .into_iter()
        .map(|card| card.id)
        .collect();
    assert_eq!(ids, [CardId::from_u128(2), CardId::from_u128(1)]);
}

#[test]
fn a_full_board_with_long_notes_reads_back_the_same_after_a_reopen() {
    let directory = tempfile::tempdir().expect("directory");
    let path = directory.path().join("office.db");
    let title = "t".repeat(TITLE_MAX_CHARS);
    let note = "n".repeat(NOTE_MAX_CHARS);
    let first = repository_at(&path);
    let mut kept = Vec::new();
    for number in 0..u128::from(CARD_CAP) {
        let card = NewCard {
            title: CardTitle::parse(&title).expect("title"),
            note: CardNote::parse(&note).expect("note"),
            ..new_card(
                number + 1,
                CardStatus::ALL[usize::try_from(number % 4).expect("column")],
            )
        };
        kept.push(first.insert(&card).expect("insert"));
    }
    first
        .update(
            kept[0].id,
            &status_patch(CardStatus::Done),
            &Changer::Person,
        )
        .expect("move");
    kept[0] = first.get(kept[0].id).expect("get").expect("card");
    let expected_order: Vec<_> = kept.iter().map(|card| card.seq).collect();
    drop(first);

    let reopened = repository_at(&path);
    assert_eq!(reopened.count(), Ok(CARD_CAP));
    for card in &kept {
        assert_eq!(reopened.get(card.id).expect("get").as_ref(), Some(card));
    }
    let listed: Vec<_> = reopened.list().expect("list");
    let listed_seqs: Vec<_> = listed.iter().map(|card| card.seq).collect();
    let mut sorted = expected_order;
    sorted.sort_unstable();
    assert_eq!(listed_seqs, sorted);
}

fn linked_card(number: u128, project: Option<&str>, agent: Option<&str>) -> NewCard {
    NewCard {
        project_id: project.map(str::to_owned),
        assignee_id: agent.map(str::to_owned),
        changer: Changer::Agent {
            name: "Lead".to_owned(),
        },
        ..new_card(number, CardStatus::Doing)
    }
}

fn ids(items: &[&str]) -> HashSet<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

#[test]
fn links_and_the_changer_are_kept_and_read_back() {
    let repository = memory_repository();
    let kept = repository
        .insert(&linked_card(1, Some("project-1"), Some("agent-1")))
        .expect("insert");
    assert_eq!(kept.project_id.as_deref(), Some("project-1"));
    assert_eq!(kept.assignee_id.as_deref(), Some("agent-1"));
    assert_eq!(kept.changer.name(), Some("Lead"));
    let summary = repository.list().expect("list").remove(0);
    assert_eq!(summary.project_id, kept.project_id);
    assert_eq!(summary.changer, kept.changer);
}

#[test]
fn a_patch_changes_only_its_fields_and_sets_the_changer() {
    let repository = memory_repository();
    let kept = repository
        .insert(&linked_card(1, Some("project-1"), Some("agent-1")))
        .expect("insert");
    let patch = CardPatch {
        title: Some(CardTitle::parse("renamed").expect("title")),
        assignee_id: Some(None),
        ..CardPatch::default()
    };
    let changed = repository
        .update(kept.id, &patch, &Changer::Person)
        .expect("update")
        .expect("card");
    assert_eq!(changed.title.as_str(), "renamed");
    assert_eq!(changed.note, kept.note);
    assert_eq!(changed.project_id.as_deref(), Some("project-1"));
    assert_eq!(changed.assignee_id, None);
    assert_eq!(changed.status, kept.status);
    assert_eq!(changed.seq, kept.seq);
    assert_eq!(changed.changer, Changer::Person);
    assert_eq!((changed.version, changed.revision), (2, 2));
}

#[test]
fn a_delete_removes_the_card_and_a_second_delete_finds_nothing() {
    let repository = memory_repository();
    let kept = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("insert");
    assert_eq!(repository.delete(kept.id), Ok(true));
    assert_eq!(repository.delete(kept.id), Ok(false));
    assert_eq!(repository.get(kept.id), Ok(None));
    assert_eq!(repository.find_by_key("key-1"), Ok(None));
}

#[test]
fn the_clear_drops_only_gone_links_and_keeps_version_and_seq() {
    let repository = memory_repository();
    let both = repository
        .insert(&linked_card(1, Some("project-1"), Some("agent-1")))
        .expect("both");
    let live = repository
        .insert(&linked_card(2, Some("project-1"), Some("agent-2")))
        .expect("live");
    let cleared = repository
        .clear_gone_links(&ids(&["agent-2"]), &ids(&["project-1"]))
        .expect("clear");
    assert_eq!(cleared.len(), 1);
    let after = repository.get(both.id).expect("get").expect("card");
    assert_eq!(after.assignee_id, None);
    assert_eq!(after.project_id.as_deref(), Some("project-1"));
    assert_eq!(after.changer, Changer::Office);
    assert_eq!((after.seq, after.version), (both.seq, both.version));
    assert_eq!(after.revision, both.revision + 1);
    assert_eq!(repository.get(live.id), Ok(Some(live)));
    assert_eq!(
        repository.clear_gone_links(&ids(&["agent-2"]), &ids(&["project-1"])),
        Ok(Vec::new())
    );
}

#[test]
fn a_database_at_script_one_upgrades_with_the_person_as_changer() {
    let connection = Connection::open_in_memory().expect("open");
    connection.execute_batch(SCRIPTS[0]).expect("script one");
    connection
        .execute(
            "INSERT INTO board_cards (id, title, note, status, seq, version, request_key) \
             VALUES ('00000000-0000-0000-0000-000000000001', 'old', 'n', 'doing', 1, 3, 'k')",
            [],
        )
        .expect("old card");
    connection.execute_batch(SCRIPTS[1]).expect("script two");
    connection.execute_batch(SCRIPTS[2]).expect("script three");
    for script in &SCRIPTS[3..] {
        connection.execute_batch(script).expect("later script");
    }
    let repository = BoardRepository::new(Arc::new(Mutex::new(connection)));
    let card = repository
        .get(CardId::from_u128(1))
        .expect("get")
        .expect("card");
    assert_eq!(card.changer, Changer::Person);
    assert_eq!((card.project_id, card.assignee_id), (None, None));
    assert_eq!((card.version, card.revision), (3, 3));
}

#[test]
fn a_changer_kind_outside_the_three_is_refused_by_the_table() {
    let repository = memory_repository();
    let result = repository.connection().execute(
        "INSERT INTO board_cards (id, title, note, status, seq, version, changed_by) \
         VALUES ('x', 't', '', 'todo', 1, 1, 'robot')",
        [],
    );
    assert!(result.is_err());
}

const EARLIER_THAN_ANY_WRITE: i64 = 1;

fn stamp_created_at(repository: &BoardRepository, id: CardId) {
    repository
        .connection()
        .execute(
            "UPDATE board_cards SET created_at = ?1, changed_at = ?1 WHERE id = ?2",
            params![EARLIER_THAN_ANY_WRITE, id.to_string()],
        )
        .expect("stamp");
}

fn assert_changed_and_kept_creation(card: &Card) {
    assert_eq!(card.created_at, Some(EARLIER_THAN_ANY_WRITE));
    assert!(card.changed_at > Some(EARLIER_THAN_ANY_WRITE), "{card:?}");
}

#[test]
fn insert_sets_both_times_to_one_moment() {
    let repository = memory_repository();
    let card = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("insert");
    assert!(card.created_at > Some(EARLIER_THAN_ANY_WRITE), "{card:?}");
    assert_eq!(card.changed_at, card.created_at);
    assert_eq!(repository.get(card.id), Ok(Some(card)));
}

#[test]
fn an_update_and_a_move_set_changed_at_and_keep_created_at() {
    let repository = memory_repository();
    let card = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("insert");
    stamp_created_at(&repository, card.id);
    let renamed = CardPatch {
        title: Some(CardTitle::parse("renamed").expect("title")),
        ..CardPatch::default()
    };
    let updated = repository
        .update(card.id, &renamed, &Changer::Person)
        .expect("update")
        .expect("card");
    assert_changed_and_kept_creation(&updated);

    stamp_created_at(&repository, card.id);
    let moved = repository
        .update(card.id, &status_patch(CardStatus::Done), &Changer::Person)
        .expect("move")
        .expect("card");
    assert_changed_and_kept_creation(&moved);
}

#[test]
fn the_clear_of_a_gone_link_sets_changed_at_and_keeps_created_at() {
    let repository = memory_repository();
    let card = repository
        .insert(&linked_card(1, None, Some("agent-1")))
        .expect("insert");
    stamp_created_at(&repository, card.id);
    let cleared = repository
        .clear_gone_links(&ids(&[]), &ids(&[]))
        .expect("clear");
    assert_changed_and_kept_creation(&cleared[0]);
}

#[test]
fn a_card_stored_without_times_reads_both_as_none() {
    let repository = memory_repository();
    repository
        .connection()
        .execute(
            "INSERT INTO board_cards (id, title, note, status, seq, version, request_key) \
             VALUES (?1, 'old', '', 'todo', 1, 1, 'key-old')",
            params![CardId::from_u128(9).to_string()],
        )
        .expect("old row");
    let summary = repository.list().expect("list").remove(0);
    let card = repository
        .get(CardId::from_u128(9))
        .expect("get")
        .expect("card");
    assert_eq!((summary.created_at, summary.changed_at), (None, None));
    assert_eq!((card.created_at, card.changed_at), (None, None));
}

fn title_patch(title: &str) -> CardPatch {
    CardPatch {
        title: Some(CardTitle::parse(title).expect("title")),
        ..CardPatch::default()
    }
}

/// The kinds of the activity of a card, oldest first.
fn kinds_of(repository: &BoardRepository, id: CardId) -> Vec<ActivityKind> {
    let mut kinds: Vec<ActivityKind> = repository
        .activity(id)
        .expect("activity")
        .entries
        .iter()
        .map(|entry| entry.kind)
        .collect();
    kinds.reverse();
    kinds
}

fn new_comment(card_id: CardId, text: &str) -> NewComment {
    NewComment {
        id: CommentId::generate(),
        card_id,
        text: CommentText::parse(text).expect("text"),
        author: CommentAuthor::Person,
        mention_ids: Vec::new(),
        request_key: None,
    }
}

fn keyed_comment(card_id: CardId, text: &str, key: &str) -> NewComment {
    NewComment {
        request_key: Some(key.to_owned()),
        ..new_comment(card_id, text)
    }
}

fn row_count(repository: &BoardRepository, table: &str, id: CardId) -> i64 {
    repository
        .connection()
        .query_row(
            &format!("SELECT COUNT(*) FROM {table} WHERE card_id = ?1"),
            params![id.to_string()],
            |row| row.get(0),
        )
        .expect("count")
}

#[test]
fn insert_keeps_a_created_entry_for_the_changer() {
    let repository = memory_repository();
    let card = repository
        .insert(&NewCard {
            changer: Changer::Agent {
                name: "Ada".to_owned(),
            },
            ..new_card(1, CardStatus::Todo)
        })
        .expect("insert");
    let activity = repository.activity(card.id).expect("activity");
    assert!(!activity.trimmed);
    assert_eq!(activity.entries.len(), 1);
    let entry = &activity.entries[0];
    assert_eq!(entry.kind, ActivityKind::Created);
    assert_eq!(
        entry.actor,
        Changer::Agent {
            name: "Ada".to_owned()
        }
    );
    // The entry is written after the card in the same transaction, so a
    // millisecond may pass between them.
    assert!(Some(entry.at) >= card.created_at);
}

#[test]
fn an_update_keeps_one_entry_per_changed_field_and_none_for_the_same_value() {
    let repository = memory_repository();
    let card = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("insert");
    let patch = CardPatch {
        title: Some(CardTitle::parse("renamed").expect("title")),
        note: Some(CardNote::parse("another note").expect("note")),
        status: Some(CardStatus::Done),
        project_id: Some(Some("project-1".to_owned())),
        assignee_id: Some(None),
    };
    repository
        .update(card.id, &patch, &Changer::Person)
        .expect("update");
    assert_eq!(
        kinds_of(&repository, card.id),
        [
            ActivityKind::Created,
            ActivityKind::Title,
            ActivityKind::Body,
            ActivityKind::Status,
            ActivityKind::Project,
        ]
    );
    repository
        .update(card.id, &title_patch("renamed"), &Changer::Person)
        .expect("same title");
    assert_eq!(
        repository
            .activity(card.id)
            .expect("activity")
            .entries
            .len(),
        5
    );
}

#[test]
fn each_entry_holds_the_old_and_new_value_and_the_body_entry_holds_no_text() {
    let repository = memory_repository();
    let card = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("insert");
    let patch = CardPatch {
        title: Some(CardTitle::parse("renamed").expect("title")),
        note: Some(CardNote::parse("secret body text").expect("note")),
        status: Some(CardStatus::Doing),
        ..CardPatch::default()
    };
    repository
        .update(card.id, &patch, &Changer::Person)
        .expect("update");
    let values: Vec<_> = repository
        .activity(card.id)
        .expect("activity")
        .entries
        .into_iter()
        .rev()
        .skip(1)
        .map(|entry| (entry.kind, entry.old_value, entry.new_value))
        .collect();
    assert_eq!(
        values,
        [
            (
                ActivityKind::Title,
                Some("card 1".to_owned()),
                Some("renamed".to_owned())
            ),
            (ActivityKind::Body, None, None),
            (
                ActivityKind::Status,
                Some("todo".to_owned()),
                Some("doing".to_owned())
            ),
        ]
    );
}

#[test]
fn a_move_keeps_one_status_entry_with_the_two_columns() {
    let repository = memory_repository();
    let card = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("insert");
    repository
        .update(
            card.id,
            &status_patch(CardStatus::Blocked),
            &Changer::Person,
        )
        .expect("move");
    let newest = repository
        .activity(card.id)
        .expect("activity")
        .entries
        .remove(0);
    assert_eq!(newest.kind, ActivityKind::Status);
    assert_eq!(newest.old_value.as_deref(), Some("todo"));
    assert_eq!(newest.new_value.as_deref(), Some("blocked"));
}

#[test]
fn the_office_is_the_actor_of_a_cleared_link() {
    let repository = memory_repository();
    let card = repository
        .insert(&linked_card(1, Some("project-1"), Some("agent-1")))
        .expect("insert");
    repository
        .clear_gone_links(&ids(&[]), &ids(&["project-1"]))
        .expect("clear");
    let newest = repository
        .activity(card.id)
        .expect("activity")
        .entries
        .remove(0);
    assert_eq!(newest.kind, ActivityKind::Assignee);
    assert_eq!(newest.old_value.as_deref(), Some("agent-1"));
    assert_eq!(newest.new_value, None);
    assert_eq!(newest.actor, Changer::Office);
}

#[test]
fn the_activity_is_newest_first() {
    let repository = memory_repository();
    let card = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("insert");
    repository
        .update(card.id, &title_patch("second"), &Changer::Person)
        .expect("update");
    let entries = repository.activity(card.id).expect("activity").entries;
    assert!(entries[0].id > entries[1].id);
    assert_eq!(entries[0].kind, ActivityKind::Title);
}

#[test]
fn a_card_made_before_the_script_starts_with_one_history_not_kept_entry() {
    let connection = Connection::open_in_memory().expect("open");
    // The scripts before the one that starts the history, then that one.
    let (before, from_history) = SCRIPTS.split_at(HISTORY_SCRIPT_INDEX);
    for script in before {
        connection.execute_batch(script).expect("migrate");
    }
    connection
        .execute(
            "INSERT INTO board_cards (id, title, note, status, seq, version, request_key) \
             VALUES (?1, 'old', '', 'todo', 1, 1, 'key-old')",
            params![CardId::from_u128(9).to_string()],
        )
        .expect("old row");
    connection
        .execute_batch(from_history[0])
        .expect("history script");
    let repository = BoardRepository::new(Arc::new(Mutex::new(connection)));
    let activity = repository.activity(CardId::from_u128(9)).expect("activity");
    assert_eq!(activity.entries.len(), 1);
    assert_eq!(activity.entries[0].kind, ActivityKind::HistoryNotKept);
    assert_eq!(activity.entries[0].actor, Changer::Office);
    assert!(!activity.trimmed);
}

fn change_title_times(repository: &BoardRepository, id: CardId, times: usize) {
    for number in 0..times {
        repository
            .update(
                id,
                &title_patch(&format!("title {number}")),
                &Changer::Person,
            )
            .expect("update");
    }
}

#[test]
fn after_501_changes_500_entries_stay_the_created_entry_is_gone_and_it_says_so() {
    let repository = memory_repository();
    let card = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("insert");
    change_title_times(&repository, card.id, ACTIVITY_CAP as usize + 1);
    let activity = repository.activity(card.id).expect("activity");
    assert_eq!(activity.entries.len(), ACTIVITY_CAP as usize);
    assert!(activity.trimmed);
    assert!(!kinds_of(&repository, card.id).contains(&ActivityKind::Created));
    assert_eq!(row_count(&repository, "board_activity", card.id), 500);
}

#[test]
fn at_exactly_500_entries_with_the_first_kept_nothing_is_trimmed() {
    let repository = memory_repository();
    let card = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("insert");
    change_title_times(&repository, card.id, ACTIVITY_CAP as usize - 1);
    let activity = repository.activity(card.id).expect("activity");
    assert_eq!(activity.entries.len(), ACTIVITY_CAP as usize);
    assert!(!activity.trimmed);
    assert_eq!(kinds_of(&repository, card.id)[0], ActivityKind::Created);
}

#[test]
fn the_cap_of_one_card_does_not_remove_the_entries_of_another() {
    let repository = memory_repository();
    let busy = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("busy");
    let quiet = repository
        .insert(&new_card(2, CardStatus::Todo))
        .expect("quiet");
    change_title_times(&repository, busy.id, ACTIVITY_CAP as usize + 1);
    assert_eq!(kinds_of(&repository, quiet.id), [ActivityKind::Created]);
}

#[test]
fn a_comment_leaves_the_version_the_revision_and_the_changer() {
    let repository = memory_repository();
    let card = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("insert");
    repository
        .add_comment(&new_comment(card.id, "hello"))
        .expect("comment");
    let after = repository.get(card.id).expect("get").expect("card");
    assert_eq!(after.version, card.version);
    assert_eq!(after.revision, card.revision);
    assert_eq!(after.changer, card.changer);
    assert_eq!(after.changed_at, card.changed_at);
    assert_eq!(kinds_of(&repository, card.id), [ActivityKind::Created]);
}

#[test]
fn comments_read_oldest_first_with_author_and_mentions() {
    let repository = memory_repository();
    let card = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("insert");
    repository
        .add_comment(&new_comment(card.id, "first"))
        .expect("first");
    let by_agent = NewComment {
        author: CommentAuthor::Agent {
            agent_id: "agent-1".to_owned(),
            name: "Ada".to_owned(),
        },
        mention_ids: vec!["agent-2".to_owned()],
        ..new_comment(card.id, "second")
    };
    repository.add_comment(&by_agent).expect("second");
    let comments = repository.comments(card.id).expect("comments");
    let texts: Vec<_> = comments
        .iter()
        .map(|comment| comment.text.as_str())
        .collect();
    assert_eq!(texts, ["first", "second"]);
    assert_eq!(comments[1].author, by_agent.author);
    assert_eq!(comments[1].mention_ids, ["agent-2"]);
    assert_eq!(comments[0].edited_at, None);
}

#[test]
fn an_edit_keeps_the_new_text_and_an_edited_time() {
    let repository = memory_repository();
    let card = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("insert");
    let comment = repository
        .add_comment(&new_comment(card.id, "first"))
        .expect("comment");
    let edited = repository
        .edit_comment(
            comment.id,
            &CommentText::parse("changed").expect("text"),
            &["agent-3".to_owned()],
        )
        .expect("edit")
        .expect("comment");
    assert_eq!(edited.text.as_str(), "changed");
    assert_eq!(edited.mention_ids, ["agent-3"]);
    assert!(edited.edited_at.is_some());
    assert_eq!(edited.created_at, comment.created_at);
    assert_eq!(
        repository.edit_comment(
            CommentId::from_u128(9),
            &CommentText::parse("x").expect("text"),
            &[]
        ),
        Ok(None)
    );
}

#[test]
fn removing_a_comment_keeps_a_comment_removed_entry_for_the_remover() {
    let repository = memory_repository();
    let card = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("insert");
    let comment = repository
        .add_comment(&new_comment(card.id, "first"))
        .expect("comment");
    let removal = repository
        .delete_comment(comment.id, &Changer::Person)
        .expect("delete")
        .expect("the comment was there");
    assert_eq!(
        repository.delete_comment(comment.id, &Changer::Person),
        Ok(None)
    );
    assert_eq!(repository.comment(comment.id), Ok(None));
    let newest = repository
        .activity(card.id)
        .expect("activity")
        .entries
        .remove(0);
    assert_eq!(newest.kind, ActivityKind::CommentRemoved);
    assert_eq!(newest.actor, Changer::Person);
    assert_eq!(newest, removal);
}

#[test]
fn deleting_a_card_removes_its_comments_and_its_activity() {
    let repository = memory_repository();
    let doomed = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("doomed");
    let kept = repository
        .insert(&new_card(2, CardStatus::Todo))
        .expect("kept");
    repository
        .add_comment(&new_comment(doomed.id, "gone soon"))
        .expect("comment");
    repository
        .add_comment(&new_comment(kept.id, "stays"))
        .expect("comment");
    assert_eq!(repository.delete(doomed.id), Ok(true));
    assert_eq!(row_count(&repository, "board_comments", doomed.id), 0);
    assert_eq!(row_count(&repository, "board_activity", doomed.id), 0);
    assert_eq!(row_count(&repository, "board_comments", kept.id), 1);
    assert_eq!(row_count(&repository, "board_activity", kept.id), 1);
}

#[test]
fn the_list_and_the_card_carry_the_number_of_comments() {
    let repository = memory_repository();
    let busy = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("busy");
    let quiet = repository
        .insert(&new_card(2, CardStatus::Todo))
        .expect("quiet");
    for text in ["one", "two", "three"] {
        repository
            .add_comment(&new_comment(busy.id, text))
            .expect("comment");
    }
    let counts: Vec<_> = repository
        .list()
        .expect("list")
        .iter()
        .map(|summary| (summary.id, summary.comment_count))
        .collect();
    assert_eq!(counts, [(busy.id, 3), (quiet.id, 0)]);
    let card = repository.get(busy.id).expect("get").expect("card");
    assert_eq!(card.comment_count, 3);
}

#[test]
fn a_comment_is_found_by_its_key_on_its_card_only() {
    let repository = memory_repository();
    let card = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("card");
    let other = repository
        .insert(&new_card(2, CardStatus::Todo))
        .expect("other card");
    let kept = repository
        .add_comment(&keyed_comment(card.id, "first", "k1"))
        .expect("comment");

    assert_eq!(
        repository.find_comment_by_key(card.id, "k1"),
        Ok(Some(kept))
    );
    assert_eq!(repository.find_comment_by_key(other.id, "k1"), Ok(None));
    assert_eq!(repository.find_comment_by_key(card.id, "k2"), Ok(None));
}

#[test]
fn the_table_refuses_a_second_comment_with_one_key_on_a_card_but_not_on_another() {
    let repository = memory_repository();
    let card = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("card");
    let other = repository
        .insert(&new_card(2, CardStatus::Todo))
        .expect("other card");
    repository
        .add_comment(&keyed_comment(card.id, "first", "k1"))
        .expect("first");

    let repeat = repository.add_comment(&keyed_comment(card.id, "again", "k1"));

    assert!(matches!(repeat, Err(BoardApplicationError::Storage { .. })));
    repository
        .add_comment(&keyed_comment(other.id, "own", "k1"))
        .expect("the other card keeps its own");
    assert_eq!(repository.comments(card.id).expect("comments").len(), 1);
}

#[test]
fn comments_without_a_key_do_not_collide() {
    let repository = memory_repository();
    let card = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("card");
    for text in ["one", "two"] {
        repository
            .add_comment(&new_comment(card.id, text))
            .expect("comment");
    }
    assert_eq!(repository.comments(card.id).expect("comments").len(), 2);
}

fn new_attachment(card_id: CardId, number: u128, name: &str, size: u64) -> NewAttachment {
    NewAttachment {
        id: AttachmentId::from_u128(number),
        card_id,
        name: AttachmentName::parse(name).expect("name"),
        kind: AttachmentKind::Png,
        size,
        author: CommentAuthor::Person,
    }
}

#[test]
fn an_attachment_is_kept_with_an_added_entry_and_leaves_the_card_as_it_was() {
    let repository = memory_repository();
    let card = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("card");
    let by_agent = NewAttachment {
        author: CommentAuthor::Agent {
            agent_id: "agent-1".to_owned(),
            name: "Lead".to_owned(),
        },
        ..new_attachment(card.id, 1, "../../x.png", 7)
    };

    let kept = repository.add_attachment(&by_agent).expect("keep");

    assert_eq!(kept.attachment.name.as_str(), "../../x.png");
    assert_eq!(kept.attachment.author, by_agent.author);
    assert_eq!(kept.entry.kind, ActivityKind::AttachmentAdded);
    assert_eq!(kept.entry.new_value.as_deref(), Some("../../x.png"));
    assert_eq!(
        kept.entry.actor,
        Changer::Agent {
            name: "Lead".to_owned()
        }
    );
    let after = repository.get(card.id).expect("get").expect("card");
    assert_eq!(
        (after.version, after.revision, after.changer),
        (card.version, card.revision, card.changer)
    );
}

#[test]
fn the_list_and_the_card_count_their_attachments_and_one_is_found_by_its_id() {
    let repository = memory_repository();
    let card = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("card");
    let other = repository
        .insert(&new_card(2, CardStatus::Todo))
        .expect("other");
    repository
        .add_attachment(&new_attachment(card.id, 1, "a.png", 7))
        .expect("first");
    repository
        .add_attachment(&new_attachment(card.id, 2, "b.png", 7))
        .expect("second");

    let counts: Vec<(CardId, u32)> = repository
        .list()
        .expect("list")
        .iter()
        .map(|summary| (summary.id, summary.attachment_count))
        .collect();
    let found = repository
        .attachment(AttachmentId::from_u128(2))
        .expect("find");

    assert_eq!(counts, vec![(card.id, 2), (other.id, 0)]);
    assert_eq!(
        repository
            .get(card.id)
            .expect("get")
            .expect("card")
            .attachment_count,
        2
    );
    assert_eq!(found.expect("kept").name.as_str(), "b.png");
    assert_eq!(repository.attachment(AttachmentId::from_u128(9)), Ok(None));
}

#[test]
fn attachments_list_oldest_first_and_add_up_their_sizes() {
    let repository = memory_repository();
    let card = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("card");
    let other = repository
        .insert(&new_card(2, CardStatus::Todo))
        .expect("other");
    for (number, name, size) in [(1, "a.png", 10), (2, "b.png", 20)] {
        repository
            .add_attachment(&new_attachment(card.id, number, name, size))
            .expect("keep");
    }
    repository
        .add_attachment(&new_attachment(other.id, 3, "c.png", 5))
        .expect("keep");

    let names: Vec<_> = repository
        .attachments(card.id)
        .expect("list")
        .iter()
        .map(|attachment| attachment.name.as_str().to_owned())
        .collect();

    assert_eq!(names, ["a.png", "b.png"]);
    assert_eq!(repository.attachment_bytes(), Ok(35));
    assert_eq!(
        repository.attachment_ids(),
        Ok(HashSet::from([
            AttachmentId::from_u128(1),
            AttachmentId::from_u128(2),
            AttachmentId::from_u128(3)
        ]))
    );
}

#[test]
fn removing_an_attachment_keeps_a_removed_entry_for_the_remover() {
    let repository = memory_repository();
    let card = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("card");
    let kept = repository
        .add_attachment(&new_attachment(card.id, 1, "a.png", 10))
        .expect("keep")
        .attachment;

    let removed = repository
        .delete_attachment(kept.id, &Changer::Person)
        .expect("delete")
        .expect("it was there");

    assert_eq!(removed.attachment, kept);
    assert_eq!(removed.entry.kind, ActivityKind::AttachmentRemoved);
    assert_eq!(removed.entry.old_value.as_deref(), Some("a.png"));
    assert_eq!(repository.attachments(card.id), Ok(Vec::new()));
    assert_eq!(
        repository.delete_attachment(kept.id, &Changer::Person),
        Ok(None)
    );
}

/// Takes every new activity entry away, so the read of it after a write fails.
fn lose_new_entries(repository: &BoardRepository) {
    repository
        .connection()
        .execute_batch(
            "CREATE TRIGGER lose_new_entries AFTER INSERT ON board_activity \
             BEGIN DELETE FROM board_activity WHERE id = NEW.id; END",
        )
        .expect("trigger");
}

#[test]
fn an_attachment_whose_entry_cannot_be_read_back_keeps_no_row() {
    let repository = memory_repository();
    let card = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("card");
    lose_new_entries(&repository);

    let result = repository.add_attachment(&new_attachment(card.id, 1, "a.png", 10));

    assert!(result.is_err());
    assert_eq!(repository.attachments(card.id), Ok(Vec::new()));
}

#[test]
fn a_removal_whose_entry_cannot_be_read_back_keeps_the_row() {
    let repository = memory_repository();
    let card = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("card");
    let kept = repository
        .add_attachment(&new_attachment(card.id, 1, "a.png", 10))
        .expect("keep")
        .attachment;
    lose_new_entries(&repository);

    let result = repository.delete_attachment(kept.id, &Changer::Person);

    assert!(result.is_err());
    assert_eq!(repository.attachments(card.id), Ok(vec![kept]));
}

#[test]
fn a_copy_of_an_attachment_keeps_a_copied_entry_for_the_copier_and_the_row() {
    let repository = memory_repository();
    let card = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("card");
    let kept = repository
        .add_attachment(&new_attachment(card.id, 1, "a.png", 10))
        .expect("keep")
        .attachment;
    let worker = Changer::Agent {
        name: "Worker".to_owned(),
    };

    let copied = repository
        .record_attachment_copy(kept.id, &worker, "copy-a.png")
        .expect("record")
        .expect("it was there");

    assert_eq!(copied.attachment, kept);
    assert_eq!(copied.entry.kind, ActivityKind::AttachmentCopied);
    assert_eq!(copied.entry.new_value.as_deref(), Some("copy-a.png"));
    assert_eq!(copied.entry.actor, worker);
    assert_eq!(repository.attachments(card.id), Ok(vec![kept.clone()]));
    assert_eq!(
        repository.record_attachment_copy(AttachmentId::from_u128(9), &worker, "x"),
        Ok(None)
    );
}

#[test]
fn deleting_a_card_removes_its_attachment_rows_only() {
    let repository = memory_repository();
    let doomed = repository
        .insert(&new_card(1, CardStatus::Todo))
        .expect("doomed");
    let kept = repository
        .insert(&new_card(2, CardStatus::Todo))
        .expect("kept");
    repository
        .add_attachment(&new_attachment(doomed.id, 1, "a.png", 10))
        .expect("keep");
    repository
        .add_attachment(&new_attachment(kept.id, 2, "b.png", 10))
        .expect("keep");

    repository.delete(doomed.id).expect("delete");

    assert_eq!(row_count(&repository, "board_attachments", doomed.id), 0);
    assert_eq!(row_count(&repository, "board_attachments", kept.id), 1);
}

#[test]
fn an_attachment_of_a_missing_card_is_refused_by_the_table() {
    let repository = memory_repository();

    let result = repository.add_attachment(&new_attachment(CardId::from_u128(9), 1, "a.png", 1));

    assert!(matches!(result, Err(BoardApplicationError::Storage { .. })));
    assert_eq!(repository.attachment_bytes(), Ok(0));
}
