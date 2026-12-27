// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Mutex;
use std::time::Duration;

use backup_domain::{
    Counts, Link, OfficeDocument, Refusal, Repeat, RepeatKind, Settings, Target, write,
};

use super::*;
use crate::ports::WriteOutcome;
use crate::preview::tests::{agent, schedule};
use crate::slots::SLOT_LIFETIME;
use crate::slots::tests::FakeClock;

const NOW_MS: i64 = 1_800_000_000_000;
const TWO_MIB: usize = 2 * 1024 * 1024;
const SCHEDULE_TEXT_CHARS: usize = 8192;
const SCHEDULE_COUNT: usize = 200;
const REFUSAL_CANARY: &str = "canary-value-7f3a";

struct FakeRules {
    refusal: Option<Refusal>,
    current: Settings,
    kinds: Vec<&'static str>,
}

impl OfficeRules for FakeRules {
    fn kinds_present(&self) -> Result<Vec<&'static str>, BackupError> {
        Ok(self.kinds.clone())
    }

    fn check(&self, _document: &OfficeDocument, _now_ms: i64) -> Result<(), Refusal> {
        self.refusal.clone().map_or(Ok(()), Err)
    }

    fn current_settings(&self) -> Result<Settings, BackupError> {
        Ok(self.current.clone())
    }
}

/// Counts each write and answers what it was told to.
#[derive(Default)]
struct FakeWriter {
    writes: Mutex<u32>,
    refusal: Mutex<Option<BackupError>>,
    slow: Mutex<Option<(Arc<FakeClock>, Duration)>>,
}

impl FakeWriter {
    fn writes(&self) -> u32 {
        *self.writes.lock().unwrap()
    }

    /// Makes each write take `time` on `clock`, as a slow disk does.
    fn take_time(&self, clock: Arc<FakeClock>, time: Duration) {
        *self.slow.lock().unwrap() = Some((clock, time));
    }

    fn refuse_with(&self, error: BackupError) {
        *self.refusal.lock().unwrap() = Some(error);
    }
}

impl OfficeWriter for FakeWriter {
    fn write(&self, document: &OfficeDocument, _now_ms: i64) -> Result<WriteOutcome, BackupError> {
        if let Some(error) = self.refusal.lock().unwrap().clone() {
            return Err(error);
        }
        if let Some((clock, time)) = &*self.slow.lock().unwrap() {
            clock.advance(*time);
        }
        *self.writes.lock().unwrap() += 1;
        Ok(WriteOutcome {
            pinned_titles: Vec::new(),
            counts: Counts::of(document),
            schedule_off_reasons: Vec::new(),
            holds_in_force: true,
        })
    }
}

fn service_with(
    refusal: Option<Refusal>,
    kinds: Vec<&'static str>,
) -> (ImportService, Arc<FakeWriter>, Arc<FakeClock>) {
    let writer = Arc::new(FakeWriter::default());
    let clock = FakeClock::new();
    let service = ImportService::new(
        Arc::new(FakeRules {
            refusal,
            current: Settings::default(),
            kinds,
        }),
        writer.clone(),
        clock.clone(),
    );
    (service, writer, clock)
}

fn service(refusal: Option<Refusal>) -> ImportService {
    service_with(refusal, Vec::new()).0
}

fn kept(service: &ImportService) -> String {
    let checked = service
        .preview(text_of(one_agent_document()).as_bytes(), NOW_MS)
        .expect("the file passes");
    service.keep(checked)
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
    let text = text_of(one_agent_document()).replace("\"version\": 1", "\"version\": 4");

    let refusal = refusal_of(service(None).preview(text.as_bytes(), NOW_MS));

    assert_eq!(refusal.record(), "document");
    assert_eq!(refusal.field(), "version");
    assert_eq!(
        refusal.reason(),
        "format version 4; this build reads 1, 2, and 3"
    );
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

#[test]
fn an_office_with_records_is_refused_with_each_kind_before_the_file_is_read() {
    let (service, _writer, _clock) = service_with(None, vec!["agents", "cards"]);

    let refused = service.preview(&[0xff], NOW_MS);

    assert_eq!(
        refused.expect_err("refused"),
        BackupError::OfficeNotEmpty(vec!["agents", "cards"])
    );
}

#[test]
fn confirm_writes_once_and_keeps_only_the_result_text() {
    let (service, writer, _clock) = service_with(None, Vec::new());
    let import_id = kept(&service);
    assert!(service.preview_text(&import_id).is_ok());

    let text = service.confirm(&import_id, NOW_MS).expect("confirmed");

    assert_eq!(writer.writes(), 1);
    let result: ImportResult = serde_json::from_str(&text).expect("the answer parses");
    assert_eq!(result.counts.agents, 1);
    assert_eq!(
        service.preview_text(&import_id),
        Err(BackupError::UnknownImport)
    );
    let parsed: ImportResult =
        serde_json::from_str(&service.result_text(&import_id).expect("result")).expect("parses");
    assert_eq!(parsed, result);
}

#[test]
fn a_second_confirm_of_the_same_import_writes_nothing() {
    let (service, writer, _clock) = service_with(None, Vec::new());
    let import_id = kept(&service);
    service.confirm(&import_id, NOW_MS).expect("confirmed");

    let second = service.confirm(&import_id, NOW_MS);

    assert_eq!(second.expect_err("refused"), BackupError::UnknownImport);
    assert_eq!(writer.writes(), 1);
}

#[test]
fn the_result_text_is_served_again_and_again_until_the_slot_ends() {
    let (service, _writer, clock) = service_with(None, Vec::new());
    let import_id = kept(&service);
    service.confirm(&import_id, NOW_MS).expect("confirmed");

    let first = service.result_text(&import_id).expect("first page");
    let later = service.result_text(&import_id).expect("later page");
    clock.advance(SLOT_LIFETIME);

    assert_eq!(first, later);
    assert_eq!(
        service.result_text(&import_id),
        Err(BackupError::UnknownImport)
    );
}

#[test]
fn cancel_ends_the_slot_before_and_after_a_confirm() {
    let (service, writer, _clock) = service_with(None, Vec::new());
    let cancelled = kept(&service);
    service.cancel(&cancelled);
    let confirmed = kept(&service);
    service.confirm(&confirmed, NOW_MS).expect("confirmed");
    service.cancel(&confirmed);

    assert_eq!(
        service.confirm(&cancelled, NOW_MS).expect_err("ended"),
        BackupError::UnknownImport
    );
    assert_eq!(
        service.result_text(&confirmed),
        Err(BackupError::UnknownImport)
    );
    assert_eq!(writer.writes(), 1);
}

#[test]
fn a_kept_file_ends_after_the_slot_lifetime_and_confirm_writes_nothing() {
    let (service, writer, clock) = service_with(None, Vec::new());
    let import_id = kept(&service);
    clock.advance(SLOT_LIFETIME + Duration::from_secs(1));

    let confirmed = service.confirm(&import_id, NOW_MS);

    assert_eq!(confirmed.expect_err("ended"), BackupError::UnknownImport);
    assert_eq!(writer.writes(), 0);
}

#[test]
fn a_confirm_that_outlasts_the_slot_still_answers_the_result_for_a_full_lifetime() {
    let (service, writer, clock) = service_with(None, Vec::new());
    let import_id = kept(&service);
    writer.take_time(clock.clone(), SLOT_LIFETIME);

    let text = service.confirm(&import_id, NOW_MS).expect("confirmed");

    assert_eq!(writer.writes(), 1);
    assert_eq!(service.result_text(&import_id).as_ref(), Ok(&text));
    clock.advance(SLOT_LIFETIME.saturating_sub(Duration::from_millis(1)));
    assert_eq!(service.result_text(&import_id).as_ref(), Ok(&text));
    clock.advance(Duration::from_millis(1));
    assert_eq!(
        service.result_text(&import_id),
        Err(BackupError::UnknownImport)
    );
}

#[test]
fn a_result_lives_a_full_lifetime_from_the_confirm() {
    let (service, _writer, clock) = service_with(None, Vec::new());
    let import_id = kept(&service);
    clock.advance(SLOT_LIFETIME.saturating_sub(Duration::from_secs(1)));
    service.confirm(&import_id, NOW_MS).expect("confirmed");

    clock.advance(SLOT_LIFETIME.saturating_sub(Duration::from_secs(1)));

    assert!(service.result_text(&import_id).is_ok());
}

#[test]
fn a_refused_write_is_passed_on_and_the_kept_file_stays() {
    let (service, writer, _clock) = service_with(None, Vec::new());
    let import_id = kept(&service);
    writer.refuse_with(BackupError::OfficeNotEmpty(vec!["projects"]));

    let refused = service.confirm(&import_id, NOW_MS);

    assert_eq!(
        refused.expect_err("refused"),
        BackupError::OfficeNotEmpty(vec!["projects"])
    );
    assert!(service.preview_text(&import_id).is_ok());
    assert_eq!(writer.writes(), 0);
}
