// SPDX-License-Identifier: AGPL-3.0-or-later

use backup_domain::{Link, OfficeDocument, Refusal, Repeat, RepeatKind, Settings, Target, write};

use super::*;
use crate::preview::tests::{agent, schedule};

const NOW_MS: i64 = 1_800_000_000_000;
const TWO_MIB: usize = 2 * 1024 * 1024;
const SCHEDULE_TEXT_CHARS: usize = 8192;
const SCHEDULE_COUNT: usize = 200;
const REFUSAL_CANARY: &str = "canary-value-7f3a";

struct FakeRules {
    refusal: Option<Refusal>,
    current: Settings,
}

impl OfficeRules for FakeRules {
    fn kinds_present(&self) -> Result<Vec<&'static str>, BackupError> {
        Ok(Vec::new())
    }

    fn check(&self, _document: &OfficeDocument, _now_ms: i64) -> Result<(), Refusal> {
        self.refusal.clone().map_or(Ok(()), Err)
    }

    fn current_settings(&self) -> Result<Settings, BackupError> {
        Ok(self.current.clone())
    }
}

fn service(refusal: Option<Refusal>) -> ImportService {
    ImportService::new(Arc::new(FakeRules {
        refusal,
        current: Settings::default(),
    }))
}

fn text_of(mut document: OfficeDocument) -> String {
    document.refresh_counts();
    write(&document).expect("the document is written")
}

fn one_agent_document() -> OfficeDocument {
    let mut document = OfficeDocument::empty();
    document.agents.push(agent("a1", "Ada"));
    document
}

fn refusal_of(result: Result<CheckedImport, BackupError>) -> Refusal {
    match result {
        Err(BackupError::Refused(refusal)) => refusal,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

#[test]
fn a_checked_file_gives_a_preview_text_that_parses_back() {
    let checked = service(None)
        .preview(text_of(one_agent_document()).as_bytes(), NOW_MS)
        .expect("the file passes");

    let parsed: Preview = serde_json::from_str(&checked.preview_text).expect("the text parses");

    assert_eq!(parsed.agents[0].name, "Ada");
    assert_eq!(checked.document.agents.len(), 1);
}

#[test]
fn a_newer_format_version_is_refused_with_the_versions_this_build_reads() {
    let text = text_of(one_agent_document()).replace("\"version\": 1", "\"version\": 2");

    let refusal = refusal_of(service(None).preview(text.as_bytes(), NOW_MS));

    assert_eq!(refusal.record(), "document");
    assert_eq!(refusal.field(), "version");
    assert_eq!(refusal.reason(), "format version 2; this build reads 1");
}

#[test]
fn a_structural_refusal_names_record_field_and_reason_without_the_value() {
    let mut document = OfficeDocument::empty();
    document.agents.push(agent("a1", REFUSAL_CANARY));
    document
        .agents
        .push(agent("a2", &REFUSAL_CANARY.to_uppercase()));

    let refusal = refusal_of(service(None).preview(text_of(document).as_bytes(), NOW_MS));

    assert_eq!(refusal.record(), "agents[1]");
    assert_eq!(refusal.field(), "name");
    assert!(
        !refusal.to_string().to_lowercase().contains(REFUSAL_CANARY),
        "the refusal holds a value of the file"
    );
}

#[test]
fn a_rule_refusal_of_the_office_is_passed_on_whole() {
    let rule = Refusal::new("agents[0]", "name", "must not be blank");

    let refusal = refusal_of(
        service(Some(rule.clone())).preview(text_of(one_agent_document()).as_bytes(), NOW_MS),
    );

    assert_eq!(refusal, rule);
}

#[test]
fn a_file_that_is_not_text_or_is_cut_is_refused() {
    let whole = text_of(one_agent_document());

    let not_text = refusal_of(service(None).preview(&[0xff, 0xfe, 0x00], NOW_MS));
    let cut = refusal_of(service(None).preview(&whole.as_bytes()[..whole.len() / 2], NOW_MS));

    assert_eq!(not_text.field(), "content");
    assert_eq!(cut.record(), "document");
}

#[test]
fn a_two_mebibyte_prompt_and_200_long_schedules_give_one_text_that_parses_back_whole() {
    let mut document = OfficeDocument::empty();
    let mut agent_with_prompt = agent("a1", "Ada");
    agent_with_prompt.startup_prompt = Some("p".repeat(TWO_MIB));
    document.agents.push(agent_with_prompt);
    for number in 0..SCHEDULE_COUNT {
        document.schedules.push(schedule(
            &format!("Schedule {number}"),
            &"t".repeat(SCHEDULE_TEXT_CHARS),
            Target::Agent(Link::Ref("a1".to_owned())),
        ));
    }

    let checked = service(None)
        .preview(text_of(document).as_bytes(), NOW_MS)
        .expect("the file passes");
    let parsed: Preview = serde_json::from_str(&checked.preview_text).expect("the text parses");

    assert_eq!(
        parsed.agents[0].startup_prompt.as_deref().map(str::len),
        Some(TWO_MIB)
    );
    assert_eq!(parsed.schedules.len(), SCHEDULE_COUNT);
    assert!(
        parsed
            .schedules
            .iter()
            .all(|shown| shown.text.len() == SCHEDULE_TEXT_CHARS),
        "a schedule text was cut"
    );
}

#[test]
fn a_count_above_a_lowered_cap_is_no_reason() {
    let mut document = OfficeDocument::empty();
    document.agents.push(agent("a1", "Ada"));
    document.settings.schedule_cap = Some("3".to_owned());
    document.settings.limit_schedules_per_agent = Some("1".to_owned());
    for number in 0..5 {
        let mut made = schedule(
            &format!("Schedule {number}"),
            "go",
            Target::Agent(Link::Ref("a1".to_owned())),
        );
        made.maker = backup_domain::Maker::Agent(Link::Ref("a1".to_owned()));
        made.repeat = Repeat {
            kind: RepeatKind::EveryHours,
            date: None,
            time: None,
            days: None,
            hours: Some(6),
        };
        document.schedules.push(made);
    }

    let checked: Result<CheckedImport, BackupError> =
        service(None).preview(text_of(document).as_bytes(), NOW_MS);

    assert!(
        checked.is_ok(),
        "a lowered cap refused the file: {checked:?}"
    );
}
