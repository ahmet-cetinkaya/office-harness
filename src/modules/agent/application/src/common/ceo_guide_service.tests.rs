// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Mutex;

use kernel::{NoRedaction, StreamRedactor, TextRedactor, Timestamp};

use super::*;
use crate::common::errors::PortError;
use crate::test_support::FixedClock;

#[derive(Default)]
struct MemoryStore(Mutex<Option<StoredCeoGuide>>);

impl CeoGuideStore for MemoryStore {
    fn find(&self) -> Result<Option<StoredCeoGuide>, PortError> {
        Ok(self.0.lock().expect("lock").clone())
    }

    fn save(&self, guide: &StoredCeoGuide) -> Result<(), PortError> {
        *self.0.lock().expect("lock") = Some(guide.clone());
        Ok(())
    }

    fn delete(&self) -> Result<(), PortError> {
        *self.0.lock().expect("lock") = None;
        Ok(())
    }
}

#[derive(Default)]
struct Entries(Mutex<Vec<OfficeActionEntry>>);

impl OfficeActionRecorder for Entries {
    fn record(&self, entry: &OfficeActionEntry) -> Result<(), PortError> {
        self.0.lock().expect("lock").push(entry.clone());
        Ok(())
    }
}

/// Replaces one stored value by `[secret NAME]`, as the office does.
struct ReplacingRedactor(&'static str, &'static str);

impl TextRedactor for ReplacingRedactor {
    fn redact_text(&self, text: &str) -> String {
        text.replace(self.0, &format!("[secret {}]", self.1))
    }

    fn stream(&self) -> Box<dyn StreamRedactor> {
        NoRedaction.stream()
    }
}

struct Office {
    service: CeoGuideService,
    store: Arc<MemoryStore>,
    entries: Arc<Entries>,
}

fn office_with(redactor: Arc<dyn TextRedactor>) -> Office {
    let store = Arc::new(MemoryStore::default());
    let entries = Arc::new(Entries::default());
    let service = CeoGuideService::new(
        store.clone(),
        entries.clone(),
        Arc::new(FixedClock),
        BriefingTextGate::new(redactor),
    );
    Office {
        service,
        store,
        entries,
    }
}

fn office() -> Office {
    office_with(Arc::new(NoRedaction))
}

fn recorded(office: &Office) -> Vec<OfficeActionEntry> {
    office.entries.0.lock().expect("lock").clone()
}

#[test]
fn with_no_saved_guide_the_view_is_the_default() {
    let office = office();

    let view = office.service.view().expect("view");

    assert_eq!(view.source, CeoGuideOrigin::Default);
    assert_eq!(view.length, DEFAULT_CEO_GUIDE.chars().count());
    assert_eq!(view.text, view.default_text);
    assert!(!view.has_newer_default);
    assert_eq!(view.saved_at, None);
    assert_eq!(
        office.service.applied_text().expect("text"),
        DEFAULT_CEO_GUIDE
    );
}

#[test]
fn a_save_gives_a_custom_guide_with_its_length() {
    let office = office();

    let view = office.service.save("Be kind.\r\nAsk first.").expect("save");

    assert_eq!(view.source, CeoGuideOrigin::Custom);
    assert_eq!(view.text, "Be kind.\nAsk first.");
    assert_eq!(view.length, 19);
    assert!(view.saved_at.is_some());
    assert_eq!(
        view.default_text,
        office.service.view().expect("view").default_text
    );
    assert_eq!(
        office.service.applied_text().expect("text"),
        "Be kind.\nAsk first."
    );
}

#[test]
fn a_reset_gives_the_default_again() {
    let office = office();
    office.service.save("Mine").expect("save");

    let view = office.service.reset().expect("reset");

    assert_eq!(view.source, CeoGuideOrigin::Default);
    assert_eq!(view.text, DEFAULT_CEO_GUIDE);
}

#[test]
fn a_custom_guide_saved_against_an_older_default_says_so_and_keeps_its_text() {
    let office = office();
    office
        .store
        .save(&StoredCeoGuide {
            text: "Old".to_owned(),
            default_version: DEFAULT_CEO_GUIDE_VERSION - 1,
            saved_at: Timestamp::from_unix_millis(5),
        })
        .expect("store");

    let view = office.service.view().expect("view");

    assert!(view.has_newer_default);
    assert_eq!(view.text, "Old");
    assert_eq!(view.saved_at, Some(Timestamp::from_unix_millis(5)));
}

#[test]
fn a_new_save_of_the_same_text_stores_the_current_version() {
    let office = office();
    office
        .store
        .save(&StoredCeoGuide {
            text: "Old".to_owned(),
            default_version: DEFAULT_CEO_GUIDE_VERSION - 1,
            saved_at: Timestamp::from_unix_millis(5),
        })
        .expect("store");

    let view = office.service.save("Old").expect("save");

    assert!(!view.has_newer_default);
    assert_eq!(recorded(&office).len(), 1);
}

#[test]
fn a_save_of_the_same_text_and_a_reset_of_the_default_record_nothing() {
    let office = office();
    office.service.save("Mine").expect("save");
    let before = recorded(&office).len();

    office.service.save("Mine").expect("same save");
    office.service.reset().expect("reset");
    office.service.reset().expect("reset of the default");

    assert_eq!(recorded(&office).len(), before + 1);
}

#[test]
fn a_save_of_the_default_text_stores_a_custom_guide() {
    let office = office();

    let view = office.service.save(DEFAULT_CEO_GUIDE).expect("save");

    assert_eq!(view.source, CeoGuideOrigin::Custom);
    assert_eq!(recorded(&office).len(), 1);
}

#[test]
fn a_refused_save_names_the_rule_and_keeps_the_earlier_guide() {
    let office = office();
    office.service.save("Mine").expect("save");

    let too_long = "a".repeat(4_001);
    for (text, rule) in [
        (too_long.as_str(), "A guide has at most 4,000 characters"),
        (
            "tab\there",
            "A guide holds line breaks and no other control character",
        ),
        (
            "bell\u{7}",
            "A guide holds line breaks and no other control character",
        ),
        (
            "del\u{7f}",
            "A guide holds line breaks and no other control character",
        ),
        (
            "c1\u{85}",
            "A guide holds line breaks and no other control character",
        ),
        ("  \n ", "A guide cannot be blank"),
    ] {
        let error = office.service.save(text).expect_err("refused");

        assert_eq!(
            error,
            ApplicationError::Invalid(rule.to_owned()),
            "{text:?}"
        );
    }
    assert_eq!(office.service.applied_text().expect("text"), "Mine");
    assert_eq!(recorded(&office).len(), 1);
}

#[test]
fn two_saves_in_a_row_both_record_and_the_later_one_wins() {
    let office = office();

    office.service.save("First").expect("save");
    office.service.save("Second").expect("save");

    assert_eq!(office.service.applied_text().expect("text"), "Second");
    let details: Vec<String> = recorded(&office)
        .into_iter()
        .filter_map(|entry| entry.detail)
        .collect();
    assert_eq!(details.len(), 2);
    assert!(details[1].ends_with("to \"Second\""));
    assert!(details[1].contains("from \"First\""));
}

#[test]
fn a_save_and_a_reset_each_record_one_entry_of_the_person_without_a_target() {
    let office = office();

    office.service.save("Line one\nLine two").expect("save");
    office.service.reset().expect("reset");

    let entries = recorded(&office);
    assert_eq!(entries.len(), 2);
    assert!(entries.iter().all(|entry| entry.actor == Actor::User));
    assert!(
        entries
            .iter()
            .all(|entry| entry.action == AgentAction::GuideChange)
    );
    // The first save records the default as the old text; a line feed shows
    // as its sign in the one-line record.
    let save = entries[0].detail.as_deref().expect("detail");
    assert!(save.starts_with("from \"CEO guide to this office"));
    assert!(save.ends_with("to \"Line one␊Line two\""));
    let reset = entries[1].detail.as_deref().expect("detail");
    assert!(reset.starts_with("from \"Line one␊Line two\" to \"CEO guide"));
}

#[test]
fn a_stored_secret_value_is_replaced_in_the_guide_the_view_and_the_record() {
    let office = office_with(Arc::new(ReplacingRedactor("hunter2hunter2", "TOKEN")));

    let view = office
        .service
        .save("Use hunter2hunter2 here\u{202e}")
        .expect("save");

    assert_eq!(view.text, "Use [secret TOKEN] here\\u202E");
    let detail = recorded(&office)[0].detail.clone().expect("detail");
    assert!(detail.ends_with("to \"Use [secret TOKEN] here\\u202E\""));
    assert!(!detail.contains("hunter2"));
    assert_eq!(
        office.service.applied_text().expect("text"),
        "Use [secret TOKEN] here\u{202e}"
    );
}
