// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use agent_application::common::action_journal::ActionJournal;
use agent_application::common::errors::PortError;
use agent_application::common::interfaces::ActionRecorder;
use agent_application::common::models::AgentActionEntry;
use hierarchy_application::commands::send_directive::{
    AnswerEntry, AnswerItemState, Origin, QuotedAnswer, Sender,
};
use hierarchy_domain::{EntryId, ReportKind};
use kernel::Timestamp;

use super::*;
use crate::bootstrap::StorageAlerts;
use crate::bridges::SystemClock;

const TARGET: u128 = 7;
const QUOTED_AT_MILLIS: i64 = 1_700_000_000_000;

#[derive(Default)]
struct RecordingRecorder(Mutex<Vec<AgentActionEntry>>);

impl RecordingRecorder {
    fn entries(&self) -> Vec<AgentActionEntry> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl ActionRecorder for RecordingRecorder {
    fn record(&self, entry: &AgentActionEntry) -> Result<(), PortError> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(entry.clone());
        Ok(())
    }
}

fn bridge_of(recorder: &Arc<RecordingRecorder>) -> AnswerOutcomesBridge {
    let folder = tempfile::tempdir().expect("folder");
    let config = crate::config::Config {
        data_folder: folder.path().join("office"),
    };
    let log = crate::bootstrap::open_log(&config).expect("log");
    AnswerOutcomesBridge::new(DirectiveJournalBridge::new(
        ActionJournal::new(recorder.clone(), Arc::new(SystemClock)),
        StorageAlerts::new(log),
    ))
}

fn entry_with(text: &str, quoted: bool) -> WaitingDirective {
    let at = Timestamp::from_unix_millis(QUOTED_AT_MILLIS);
    WaitingDirective {
        entry_id: EntryId::generate(),
        version: 1,
        sender: Sender::Person,
        sender_name: String::new(),
        target: AgentId::from_u128(TARGET),
        text: text.to_owned(),
        counted: Duration::ZERO,
        count_from: Some(at),
        kept_since: None,
        accepted_wall: at,
        origin: Origin::Answer(AnswerEntry {
            quoted: quoted.then(|| QuotedAnswer {
                report_id: "report-1".to_owned(),
                kind: ReportKind::Question,
                at,
                quote: "Use option A or B?".to_owned(),
            }),
            session: "session-1".to_owned(),
            item_state: AnswerItemState {
                report_id: None,
                event_id: "event-1".to_owned(),
            },
            awaiting_wake: false,
        }),
        from_temp: false,
        typing_begun: false,
    }
}

fn only_entry(recorder: &RecordingRecorder) -> AgentActionEntry {
    let mut entries = recorder.entries();
    assert_eq!(entries.len(), 1, "{entries:?}");
    entries.remove(0)
}

#[test]
fn each_outcome_is_one_answer_record_by_the_person_at_the_target() {
    let recorder = Arc::new(RecordingRecorder::default());
    let bridge = bridge_of(&recorder);
    let entry = entry_with("use option B", true);

    bridge.submitted(&entry);
    bridge.unsubmitted(&entry, "the text did not show");
    bridge.withdrawn(&entry, "the agent started a new session");
    bridge.cut_off(&entry);
    bridge.refused(entry.target, "the item changed");
    bridge.lost(entry.target);

    let records: Vec<_> = recorder
        .entries()
        .into_iter()
        .map(|record| {
            assert_eq!(record.actor, Actor::User);
            assert_eq!(record.agent_id, entry.target);
            assert_eq!(record.failure, None);
            (record.action, record.detail.expect("detail"))
        })
        .collect();
    assert_eq!(
        records,
        [
            (
                AgentAction::Answer(AnswerEvent::Submitted),
                "answer submitted"
            ),
            (
                AgentAction::Answer(AnswerEvent::Unsubmitted),
                "answer typed but not sent: the text did not show"
            ),
            (
                AgentAction::Answer(AnswerEvent::Withdrawn),
                "answer withdrawn: the agent started a new session: use option B"
            ),
            (
                AgentAction::Answer(AnswerEvent::CutOff),
                "answer cut off, it may have reached the agent: use option B"
            ),
            (
                AgentAction::Answer(AnswerEvent::Refused),
                "answer refused: the item changed"
            ),
            (
                AgentAction::Answer(AnswerEvent::Lost),
                "answer lost at the start"
            ),
        ]
        .map(|(action, detail)| (action, detail.to_owned()))
    );
}

#[test]
fn the_accept_names_the_place_and_the_quoted_report_or_leaves_it_out() {
    let zone = TimeZone::UTC;
    let today = local_date_of(QUOTED_AT_MILLIS, &zone);
    let quoted = entry_with("use option B", true);
    let plain = entry_with("continue", false);

    assert_eq!(
        accepted_detail(&quoted, 3, today, &zone),
        "answer accepted at place 3, to the question report of 22:13: use option B"
    );
    assert_eq!(
        accepted_detail(&plain, 1, today, &zone),
        "answer accepted at place 1: continue"
    );
}

#[test]
fn a_quoted_report_of_another_day_names_the_date() {
    let zone = TimeZone::UTC;
    let next_day = local_date_of(QUOTED_AT_MILLIS + 86_400_000, &zone);

    assert_eq!(
        accepted_detail(&entry_with("go", true), 2, next_day, &zone),
        "answer accepted at place 2, to the question report of 22:13 on 2023-11-14: go"
    );
}

#[test]
fn the_accept_is_recorded_by_the_person() {
    let recorder = Arc::new(RecordingRecorder::default());
    let bridge = bridge_of(&recorder);

    bridge.accepted(&entry_with("use option B", false), 1);

    let record = only_entry(&recorder);
    assert_eq!(record.action, AgentAction::Answer(AnswerEvent::Accepted));
    assert_eq!(record.actor, Actor::User);
    assert_eq!(
        record.detail.as_deref(),
        Some("answer accepted at place 1: use option B")
    );
}

#[test]
fn an_answer_text_of_8192_bidirectional_format_characters_stays_whole() {
    let recorder = Arc::new(RecordingRecorder::default());
    let bridge = bridge_of(&recorder);
    let text = "\u{202E}".repeat(DIRECTIVE_MAX_CHARS);
    let entry = entry_with(&text, true);

    bridge.withdrawn(&entry, "withdrawn by the person");

    let detail = only_entry(&recorder).detail.expect("detail");
    let visible = "\\u202E".repeat(DIRECTIVE_MAX_CHARS);
    assert!(detail.ends_with(&visible), "the text is cut");
    assert!(!detail.contains('…'));
    assert!(detail.chars().count() <= ANSWER_DETAIL_MAX_CHARS);
    let frame = detail.chars().count() - visible.chars().count();
    assert!(frame <= ANSWER_FRAME_MAX_CHARS, "{frame}");
}

#[test]
fn a_long_reason_is_cut_and_the_whole_text_still_follows_it() {
    let recorder = Arc::new(RecordingRecorder::default());
    let bridge = bridge_of(&recorder);
    let text = "\u{202E}".repeat(DIRECTIVE_MAX_CHARS);
    let entry = entry_with(&text, true);
    let long_reason = "x".repeat(4 * REASON_MAX_CHARS);

    bridge.withdrawn(&entry, &long_reason);

    let detail = only_entry(&recorder).detail.expect("detail");
    assert!(detail.ends_with(&"\\u202E".repeat(DIRECTIVE_MAX_CHARS)));
    assert!(!detail.contains(&long_reason), "the reason is cut");
}

#[test]
fn a_control_character_in_a_reason_reaches_the_record_as_an_escape() {
    let recorder = Arc::new(RecordingRecorder::default());
    let bridge = bridge_of(&recorder);

    bridge.refused(AgentId::from_u128(TARGET), "a\u{7}b");

    assert_eq!(
        only_entry(&recorder).detail.as_deref(),
        Some("answer refused: a\\u0007b")
    );
}

const HOUR_MILLIS: i64 = 3_600_000;
const DAY_MILLIS: i64 = 24 * HOUR_MILLIS;

#[test]
fn the_typed_line_of_an_answer_names_the_quoted_report_and_its_time_of_day() {
    let entry = entry_with("use option B", true);

    let line = typed_line_of(&entry, QUOTED_AT_MILLIS + HOUR_MILLIS, &TimeZone::UTC);

    assert_eq!(
        line,
        "[answer from the person to your question report of 22:13: \"Use option A or B?\"] use option B"
    );
}

#[test]
fn the_typed_line_of_an_answer_to_an_earlier_day_names_that_day() {
    let entry = entry_with("use option B", true);

    let line = typed_line_of(&entry, QUOTED_AT_MILLIS + DAY_MILLIS, &TimeZone::UTC);

    assert!(line.contains("report of 22:13 on 2023-11-14:"), "{line}");
}

#[test]
fn the_typed_line_of_an_answer_without_a_report_has_the_short_heading() {
    let entry = entry_with("use option B", false);

    let line = typed_line_of(&entry, QUOTED_AT_MILLIS, &TimeZone::UTC);

    assert_eq!(line, "[answer from the person] use option B");
}

#[test]
fn the_typed_line_of_a_directive_is_its_text() {
    let mut entry = entry_with("deploy", false);
    entry.origin = Origin::Directive;

    assert_eq!(
        typed_line_of(&entry, QUOTED_AT_MILLIS, &TimeZone::UTC),
        "deploy"
    );
}
