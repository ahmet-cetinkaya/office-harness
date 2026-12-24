// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use std::cell::RefCell;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use kernel::{AgentId, NoRedaction, StreamRedactor, TextRedactor, Timestamp};
use notification_domain::{
    ConfirmationAction, ConfirmationItem, ConfirmationTargetKind, DocumentFormat, ItemDocument,
    ItemReport, record_report,
};

use super::{
    KeepError, KeptCopy, KeptDocuments, NewDocument, OFFICE_TOTAL_BYTES, PART_MAX_BYTES, SeenCopy,
};
use crate::common::errors::NotificationApplicationError;
use crate::common::interfaces::{ConfirmationStore, NeedsYouStore};
use crate::test_support::{MemoryConfirmations, MemoryDocuments, MemoryNeedsYou};

const NOW: Timestamp = Timestamp::from_unix_millis(1_000);
fn agent() -> AgentId {
    AgentId::from_u128(1)
}

#[derive(Default)]
struct Office {
    files: Arc<MemoryDocuments>,
    items: Arc<MemoryNeedsYou>,
    confirmations: Arc<MemoryConfirmations>,
}

impl Office {
    fn documents(&self) -> KeptDocuments {
        KeptDocuments::new(
            Arc::clone(&self.files) as _,
            Arc::clone(&self.items) as _,
            Arc::clone(&self.confirmations) as _,
        )
    }

    fn report_names(&self, document: ItemDocument) {
        let mut report = ItemReport::new("question".to_owned(), "keep?".to_owned(), NOW);
        report.document = Some(document);
        self.items
            .save(&record_report(None, agent(), report, None))
            .expect("save");
    }

    fn request_names(&self, document: ItemDocument) {
        let mut item = ConfirmationItem::request(
            agent(),
            "Ana".to_owned(),
            ConfirmationAction::ArchiveAgent,
            ConfirmationTargetKind::Agent,
            "target".to_owned(),
            "Bo".to_owned(),
            NOW,
        );
        item.document = Some(document);
        self.confirmations
            .open(&item, "replaced", 10)
            .expect("open");
    }
}

fn plan(content: &str) -> NewDocument {
    NewDocument {
        name: "plan.md".to_owned(),
        format: DocumentFormat::Markdown,
        content: content.to_owned(),
        copied_at: NOW,
        replaces: None,
    }
}

fn kept(documents: &KeptDocuments, content: &str) -> KeptCopy {
    documents.keep(plan(content)).expect("kept")
}

/// A document of `size` bytes that is only a row, so no test writes 100 MB.
fn large_document(size: u64) -> ItemDocument {
    ItemDocument::new(
        "large.md".to_owned(),
        DocumentFormat::Markdown,
        size,
        String::new(),
        NOW,
    )
}

#[test]
fn a_copy_carries_its_size_and_fingerprint_and_reads_back_once_an_item_names_it() {
    let office = Office::default();
    let documents = office.documents();

    let copy = kept(&documents, "abc");
    let document = copy.document().clone();
    assert_eq!(documents.read(&document.id), Ok(None), "no item yet");
    office.report_names(document.clone());
    drop(copy);

    assert_eq!(document.size, 3);
    assert_eq!(
        document.fingerprint,
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(documents.read(&document.id), Ok(Some("abc".to_owned())));
}

#[test]
fn a_copy_that_no_item_names_goes_when_it_is_dropped() {
    let office = Office::default();
    let documents = office.documents();

    drop(kept(&documents, "abc"));

    assert_eq!(office.files.ids(), Vec::<String>::new());
}

#[test]
fn a_clean_up_leaves_the_copies_of_items_and_the_copy_in_hand() {
    let office = Office::default();
    let documents = office.documents();
    let of_report = kept(&documents, "report");
    office.report_names(of_report.document().clone());
    let of_request = kept(&documents, "request");
    office.request_names(of_request.document().clone());
    let mut wanted = vec![
        of_report.document().id.clone(),
        of_request.document().id.clone(),
    ];
    drop((of_report, of_request));
    let in_hand = kept(&documents, "in hand");
    wanted.push(in_hand.document().id.clone());
    wanted.sort();
    office
        .files
        .files
        .lock()
        .expect("files")
        .insert("left".to_owned(), Vec::new());

    assert_eq!(documents.clear_unnamed(), Ok(1));

    assert_eq!(office.files.ids(), wanted);
}

#[test]
fn a_copy_goes_after_its_item_left() {
    let office = Office::default();
    let documents = office.documents();
    let copy = kept(&documents, "abc");
    let id = copy.document().id.clone();
    office.report_names(copy.document().clone());
    drop(copy);

    office.items.remove(agent()).expect("remove");

    assert_eq!(documents.read(&id), Ok(None));
    assert_eq!(documents.clear_unnamed(), Ok(1));
    assert_eq!(office.files.ids(), Vec::<String>::new());
}

#[test]
fn the_office_total_counts_rows_and_copies_in_hand_but_not_the_replaced_one() {
    let office = Office::default();
    let documents = office.documents();
    let old = large_document(OFFICE_TOTAL_BYTES - 5);
    office.report_names(old.clone());

    let in_hand = kept(&documents, "abc");
    assert_eq!(
        documents.keep(plan("abc")).err(),
        Some(KeepError::OfficeTotal)
    );
    assert_eq!(office.files.ids(), [in_hand.document().id.clone()]);

    let replacing = NewDocument {
        replaces: Some(old.id),
        ..plan("abc")
    };
    assert!(documents.keep(replacing).is_ok());
    assert!(documents.keep(plan("ab")).is_ok(), "exactly the limit");
}

#[test]
fn a_copy_in_hand_whose_item_is_stored_counts_once() {
    let office = Office::default();
    let documents = office.documents();
    office.report_names(large_document(OFFICE_TOTAL_BYTES - 6));
    let copy = kept(&documents, "abc");
    office.request_names(copy.document().clone());

    assert!(documents.keep(plan("abc")).is_ok());
}

#[test]
fn a_failed_write_keeps_nothing() {
    let office = Office {
        files: Arc::new(MemoryDocuments {
            fails: true,
            ..MemoryDocuments::default()
        }),
        ..Office::default()
    };
    let documents = office.documents();

    assert!(matches!(
        documents.keep(plan("abc")),
        Err(KeepError::Storage(error)) if error.is_disk_failure()
    ));
    assert_eq!(documents.clear_unnamed(), Ok(0));
}

/// Replaces the word `token`, as a secret value is replaced.
struct HidesToken;

impl TextRedactor for HidesToken {
    fn redact_text(&self, text: &str) -> String {
        text.replace("token", "[secret]")
    }

    fn stream(&self) -> Box<dyn StreamRedactor> {
        NoRedaction.stream()
    }
}

#[test]
fn a_long_document_comes_in_parts_of_one_fingerprint() {
    let office = Office::default();
    let documents = office.documents();
    let content = "a".repeat(PART_MAX_BYTES + 3);
    let copy = documents.keep(plan(&content)).expect("keep");
    office.report_names(copy.document().clone());
    let id = copy.document().id.clone();

    let first = documents
        .part(&id, 0, &NoRedaction)
        .expect("read")
        .expect("first");
    let rest = documents
        .part(&id, PART_MAX_BYTES as u64, &NoRedaction)
        .expect("read")
        .expect("rest");
    let past = documents
        .part(&id, u64::MAX, &NoRedaction)
        .expect("read")
        .expect("past");

    assert_eq!((first.bytes.len(), first.is_end), (PART_MAX_BYTES, false));
    assert_eq!(
        (rest.bytes.as_slice(), rest.is_end),
        (b"aaa".as_slice(), true)
    );
    assert_eq!((past.bytes.len(), past.is_end), (0, true));
    assert_eq!(first.size, content.len() as u64);
    assert_eq!(first.fingerprint, rest.fingerprint);
}

#[test]
fn a_shown_part_has_its_secret_values_replaced_across_the_cut() {
    let office = Office::default();
    let documents = office.documents();
    let content = format!("{}token", "a".repeat(PART_MAX_BYTES - 2));
    let copy = documents.keep(plan(&content)).expect("keep");
    office.report_names(copy.document().clone());
    let id = copy.document().id.clone();

    let first = documents
        .part(&id, 0, &HidesToken)
        .expect("read")
        .expect("first");
    let rest = documents
        .part(&id, PART_MAX_BYTES as u64, &HidesToken)
        .expect("read")
        .expect("rest");

    let shown = [first.bytes, rest.bytes].concat();
    assert!(shown.ends_with(b"a[secret]"));
    assert_eq!(first.size, shown.len() as u64);
}

#[test]
fn a_document_is_seen_only_after_its_last_part_and_a_missing_one_is_told_apart() {
    let office = Office::default();
    let documents = office.documents();
    let copy = documents
        .keep(plan(&"a".repeat(PART_MAX_BYTES + 3)))
        .expect("keep");
    office.report_names(copy.document().clone());
    let id = copy.document().id.clone();
    let read = |offset: usize| {
        documents
            .part(&id, offset as u64, &NoRedaction)
            .expect("read")
    };

    assert_eq!(documents.seen(&id), SeenCopy::NotOpened);
    read(0);
    assert_eq!(documents.seen(&id), SeenCopy::NotOpened);
    read(PART_MAX_BYTES);
    assert_eq!(
        documents.seen(&id),
        SeenCopy::Loaded {
            fingerprint: copy.document().fingerprint.clone()
        }
    );
    office.files.files.lock().expect("files").remove(&id);
    read(0);
    assert_eq!(documents.seen(&id), SeenCopy::Missing);
}

#[test]
fn a_document_that_no_item_names_has_no_part() {
    let documents = Office::default().documents();

    let part = documents.part("00000000-0000-4000-8000-0000000000aa", 0, &NoRedaction);

    assert_eq!(part, Ok(None));
}

#[test]
fn a_changed_secret_leaves_the_copy_the_name_and_the_choices_of_every_item() {
    let office = Office::default();
    let documents = office.documents();
    let of_report = documents
        .keep(NewDocument {
            name: "hunter2.md".to_owned(),
            ..plan("say hunter2 twice: hunter2")
        })
        .expect("kept");
    let mut report = ItemReport::new("question".to_owned(), "keep?".to_owned(), NOW);
    report.choices = vec!["Use hunter2".to_owned(), "No".to_owned()];
    report.document = Some(of_report.document().clone());
    office
        .items
        .save(&record_report(None, agent(), report, None))
        .expect("save");
    let of_request = kept(&documents, "nothing here");
    office.request_names(of_request.document().clone());
    let untouched = of_request.document().clone();
    drop((of_report, of_request));
    let replaced = |text: &str| text.replace("hunter2", "[secret P]");

    assert_eq!(documents.replace_values(&replaced, &no_removal), Ok(2));

    let report = office
        .items
        .find(agent())
        .expect("find")
        .and_then(|item| item.report)
        .expect("report");
    let document = report.document.expect("document");
    let text = "say [secret P] twice: [secret P]";
    assert_eq!(report.choices, ["Use [secret P]", "No"]);
    assert_eq!(document.name, "[secret P].md");
    assert_eq!(document.size, text.len() as u64);
    assert_eq!(documents.read(&document.id), Ok(Some(text.to_owned())));
    assert_eq!(
        office.confirmations.list_open().expect("list")[0].document,
        Some(untouched)
    );
    assert_eq!(
        documents.replace_values(&replaced, &no_removal),
        Ok(0),
        "a second time"
    );
}

fn no_removal(cause: &NotificationApplicationError) {
    panic!("a copy was removed: {cause}");
}

#[test]
fn a_read_that_fails_refuses_the_change_and_removes_no_copy() {
    let office = Office::default();
    let documents = office.documents();
    let copy = kept(&documents, "say hunter2");
    office.report_names(copy.document().clone());
    let id = copy.document().id.clone();
    drop(copy);
    office.files.read_fails.store(true, Ordering::SeqCst);

    let outcome = documents.replace_values(&str::to_owned, &no_removal);

    assert!(outcome.is_err());
    assert_eq!(office.files.ids(), [id]);
}

#[test]
fn a_damaged_copy_goes_and_its_item_and_the_other_documents_get_the_change() {
    let office = Office::default();
    let documents = office.documents();
    let damaged = kept(&documents, "say hunter2");
    office.report_names(damaged.document().clone());
    let whole = kept(&documents, "say hunter2");
    office.request_names(whole.document().clone());
    let (damaged_id, whole_id) = (damaged.document().id.clone(), whole.document().id.clone());
    drop((damaged, whole));
    office
        .files
        .files
        .lock()
        .expect("files")
        .insert(damaged_id.clone(), b"\xff hunter2".to_vec());
    let causes = RefCell::new(Vec::new());

    let changed =
        documents.replace_values(&|text| text.replace("hunter2", "[secret P]"), &|cause| {
            causes.borrow_mut().push(cause.to_string());
        });

    assert_eq!(changed, Ok(1));
    let causes = causes.into_inner();
    assert_eq!(causes.len(), 1);
    assert!(!causes[0].contains("hunter2"), "{causes:?}");
    assert_eq!(documents.read(&damaged_id), Ok(None));
    assert!(
        office.items.find(agent()).expect("find").is_some(),
        "the item stays"
    );
    assert_eq!(
        documents.read(&whole_id),
        Ok(Some("say [secret P]".to_owned()))
    );
}
