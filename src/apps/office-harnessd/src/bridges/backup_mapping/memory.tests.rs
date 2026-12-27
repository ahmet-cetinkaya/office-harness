// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use backup_domain::{OfficeDocument, make_nameless};
use kernel::{NoRedaction, StreamRedactor};
use memory_domain::{TEXT_MAX_CHARS, TITLE_MAX_CHARS};

use super::*;
use crate::bridges::backup_rules::memory::check;

const VALUE: &str = "hunter2hunter2";
const OTHER_VALUE: &str = "letmeinletmein";

/// Two stored secrets with names longer than their values.
struct TwoSecrets;

impl TextRedactor for TwoSecrets {
    fn redact_text(&self, text: &str) -> String {
        text.replace(VALUE, "[secret THE_FIRST_LONG_NAME]")
            .replace(OTHER_VALUE, "[secret THE_SECOND_LONG_NAME]")
    }

    fn stream(&self) -> Box<dyn StreamRedactor> {
        NoRedaction.stream()
    }
}

fn row(title: &str, text: &str) -> MemoryBackupRow {
    MemoryBackupRow {
        entry: MemoryEntry {
            id: MemoryId::generate(),
            scope: Scope::project("stored"),
            state: EntryState::Active,
            version: 7,
            content: Content {
                title: title.to_owned(),
                text: text.to_owned(),
                kind: EntryKind::Fact,
                source: None,
            },
            author: Author {
                kind: AuthorKind::Agent,
                agent_id: Some("a".to_owned()),
                name: format!("{}{VALUE}", "n".repeat(50)),
            },
            has_person_word: false,
            changed_at: Timestamp::from_unix_millis(1),
            last_read_at: None,
            pinned_at: None,
        },
        proposals: Vec::new(),
    }
}

/// The file that the office writes for the rows.
fn file_of(rows: &[MemoryBackupRow]) -> OfficeDocument {
    let mut refs = ExportRefs::default();
    refs.projects.insert("stored".to_owned(), "p1".to_owned());
    let mut document = OfficeDocument::empty();
    document.memory_entries = export_memory(rows, &refs, &TwoSecrets);
    make_nameless(&mut document).expect("nameless");
    document
}

fn imported(document: &OfficeDocument) -> Vec<MemoryBackupRow> {
    let mut ids = ImportIds::default();
    ids.projects.insert("p1".to_owned(), "new".to_owned());
    import_memory(&document.memory_entries, &ids, &NoRedaction)
}

/// 0100/D10: the values were saved as secrets after the entries were kept.
#[test]
fn a_file_of_the_office_always_passes_its_own_import() {
    let full_title = format!("{VALUE}{}", "t".repeat(TITLE_MAX_CHARS - VALUE.len()));
    let rows = [
        row(
            VALUE,
            &format!("{}{VALUE}", "x".repeat(TEXT_MAX_CHARS - VALUE.len())),
        ),
        row(OTHER_VALUE, VALUE),
        row(&full_title, "text"),
        row(&full_title.replace(VALUE, OTHER_VALUE), "text"),
        row("[secret] 2", "text"),
    ];

    let document = file_of(&rows);

    let text = format!("{document:?}");
    assert!(
        !text.contains(VALUE) && !text.contains("LONG_NAME"),
        "{text}"
    );
    check(&document).expect("the office takes its own file");
    let titles: Vec<String> = imported(&document)
        .into_iter()
        .map(|row| row.entry.content.title)
        .collect();
    assert_eq!(titles[..2], ["[secret]", "[secret] 3"]);
    assert_eq!(titles[4], "[secret] 2");
    assert_ne!(titles[2], titles[3]);
    assert!(
        titles
            .iter()
            .all(|title| title.chars().count() <= TITLE_MAX_CHARS)
    );
}

#[test]
fn an_outdated_change_stays_outdated_and_a_current_one_current() {
    let mut stored = row("Port", "text");
    let change = |base_version| Proposal {
        id: MemoryId::generate(),
        entry_id: stored.entry.id,
        base_version,
        content: stored.entry.content.clone(),
        removal_reason: None,
        author: stored.entry.author.clone(),
        made_at: Timestamp::from_unix_millis(2),
        is_rejected: false,
    };
    let changes = vec![change(7), change(3)];
    stored.proposals = changes;

    let rows = imported(&file_of(&[stored]));

    assert_eq!(rows[0].entry.version, 1);
    let bases: Vec<u32> = rows[0]
        .proposals
        .iter()
        .map(|change| change.base_version)
        .collect();
    assert_eq!(bases, [1, 0]);
    assert!(
        rows[0]
            .proposals
            .iter()
            .all(|change| change.entry_id == rows[0].entry.id)
    );
}

#[test]
fn an_entry_of_a_scope_that_the_file_does_not_carry_is_left_out() {
    let mut elsewhere = row("Port", "text");
    elsewhere.entry.scope = Scope::team("stored");

    assert_eq!(file_of(&[elsewhere]).memory_entries.len(), 0);
}

#[test]
fn a_value_that_the_importing_office_keeps_secret_does_not_come_in() {
    let mut document = file_of(&[row("Port", "text")]);
    document.memory_entries[0].text = format!("use {VALUE}");
    let mut ids = ImportIds::default();
    ids.projects.insert("p1".to_owned(), "new".to_owned());

    let rows = import_memory(&document.memory_entries, &ids, &TwoSecrets);

    assert_eq!(
        rows[0].entry.content.text,
        "use [secret THE_FIRST_LONG_NAME]"
    );
}

/// The placeholder of a secret with the longest name has more characters than
/// an agent name can have.
#[test]
fn an_author_whose_whole_name_is_a_secret_keeps_a_name() {
    struct LongestName;
    impl TextRedactor for LongestName {
        fn redact_text(&self, text: &str) -> String {
            text.replace(VALUE, &format!("[secret {}]", "A".repeat(64)))
        }

        fn stream(&self) -> Box<dyn StreamRedactor> {
            NoRedaction.stream()
        }
    }
    let mut stored = row("Port", "text");
    stored.entry.author.name = VALUE.to_owned();
    let mut refs = ExportRefs::default();
    refs.projects.insert("stored".to_owned(), "p1".to_owned());
    let mut document = OfficeDocument::empty();
    document.memory_entries = export_memory(&[stored], &refs, &LongestName);
    make_nameless(&mut document).expect("nameless");

    assert_eq!(document.memory_entries[0].author.name, "[secret]");
    check(&document).expect("the office takes its own file");
}

/// 0101/FR-007: the reason keeps its limit and loses its secret, and the
/// removal stays apart from the changes.
#[test]
fn a_waiting_removal_comes_back_with_its_reason() {
    let mut stored = row("Port", "text");
    stored.proposals.push(Proposal {
        id: MemoryId::generate(),
        entry_id: stored.entry.id,
        base_version: stored.entry.version,
        content: stored.entry.content.clone(),
        removal_reason: Some(format!(
            "{VALUE}{}",
            "r".repeat(REASON_MAX_CHARS - VALUE.len())
        )),
        author: stored.entry.author.clone(),
        made_at: Timestamp::from_unix_millis(2),
        is_rejected: false,
    });

    let document = file_of(&[stored]);

    check(&document).expect("the office takes its own file");
    assert_eq!(document.memory_entries[0].changes, Vec::new());
    let back = imported(&document).remove(0);
    let removal = &back.proposals[0];
    assert_eq!(removal.base_version, back.entry.version);
    let reason = removal.removal_reason.as_deref().expect("reason");
    assert!(reason.starts_with("[secret]rrr"), "{reason}");
    assert!(reason.chars().count() <= REASON_MAX_CHARS);

    let mut archived = document;
    archived.memory_entries[0].state = MemoryState::Archived;
    let refusal = check(&archived).expect_err("only an active entry has one");
    assert_eq!(refusal.field(), "removal");
}
