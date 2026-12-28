// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::value_objects::AgentCommand;
use kernel::Timestamp;
use notification_domain::{AttentionEvent, AttentionKind, ItemReport, record_event, record_report};
use terminal_application::common::errors::TerminalRuntimeError;
use terminal_application::common::interfaces::OutputSubscriber;
use terminal_application::common::models::{
    Attachment, RunId, SpawnTerminalRequest, SubscriptionId,
};
use terminal_domain::value_objects::{OutputKey, ScreenView, TerminalSize};

use super::*;

const NOW: Timestamp = Timestamp::from_unix_millis(1_700_000_000_000);

/// A runtime that shows one fixed screen, or none.
struct FixedScreen(Option<ScreenView>);

impl TerminalRuntime for FixedScreen {
    fn spawn(&self, _request: &SpawnTerminalRequest) -> Result<(), TerminalRuntimeError> {
        Ok(())
    }

    fn attach(
        &self,
        agent_id: AgentId,
        _saved_output: Option<&OutputKey>,
        _size: TerminalSize,
        _subscriber: Arc<dyn OutputSubscriber>,
    ) -> Result<Attachment, TerminalRuntimeError> {
        Err(TerminalRuntimeError::NotRunning(agent_id))
    }

    fn detach(&self, _agent_id: AgentId, _subscription: SubscriptionId) {}

    fn write_input(&self, agent_id: AgentId, _bytes: &[u8]) -> Result<(), TerminalRuntimeError> {
        Err(TerminalRuntimeError::NotRunning(agent_id))
    }

    fn paste(&self, agent_id: AgentId, _text: &str) -> Result<(), TerminalRuntimeError> {
        Err(TerminalRuntimeError::NotRunning(agent_id))
    }

    fn resize(
        &self,
        _agent_id: AgentId,
        _size: TerminalSize,
    ) -> Result<bool, TerminalRuntimeError> {
        Ok(false)
    }

    fn stop(&self, _agent_id: AgentId, _grace: Duration) -> Result<(), TerminalRuntimeError> {
        Ok(())
    }

    fn is_running(&self, _agent_id: AgentId) -> bool {
        true
    }

    fn current_run(&self, _agent_id: AgentId) -> Option<RunId> {
        None
    }

    fn screen(&self, _agent_id: AgentId) -> Option<ScreenView> {
        self.0.clone()
    }

    fn quiet_for(&self, _agent_id: AgentId) -> Option<Duration> {
        None
    }
}

fn screen_of(rows: &[&str]) -> FixedScreen {
    FixedScreen(Some(ScreenView {
        rows: rows.iter().map(|row| (*row).to_owned()).collect(),
        cursor_row: rows.len().saturating_sub(1),
        cursor_column: 0,
    }))
}

fn item_of(kind: AttentionKind) -> NeedsYouItem {
    recorded(None, kind)
}

fn recorded(existing: Option<NeedsYouItem>, kind: AttentionKind) -> NeedsYouItem {
    let event = AttentionEvent {
        kind,
        detail: None,
        at: NOW,
    };
    record_event(existing, agent(), event, None)
}

/// The item after a question that came to the screen and left it.
fn asked_and_ended(existing: Option<NeedsYouItem>) -> NeedsYouItem {
    let asked = recorded(existing, AttentionKind::PermissionAsked);
    recorded(Some(asked), AttentionKind::WaitingForInput)
}

fn verdict(items: &[NeedsYouItem], runtime: &FixedScreen) -> Result<(), String> {
    item_allows_sleep(items, runtime, agent(), QuestionMarkers::Standard)
}

fn agent() -> AgentId {
    AgentId::from_u128(7)
}

#[test]
fn no_agent_sleeps_before_the_gate_is_connected() {
    let gate = IdleSleepGate::default();
    gate.set_rule(Some(IdleRule {
        idle_time: Duration::ZERO,
        counted_from: Instant::now(),
    }));
    assert_eq!(
        gate.blocking_reason(agent()).as_deref(),
        Some(NOT_CONNECTED)
    );
    assert_eq!(gate.last_prompted_wait(agent()), None);
}

#[test]
fn an_agent_is_going_to_sleep_from_begin_to_end() {
    let gate = IdleSleepGate::default();
    let sleeping = gate.sleeping();
    assert!(!sleeping.contains(agent()));
    gate.begin(agent());
    assert!(sleeping.contains(agent()));
    gate.end(agent());
    assert!(!sleeping.contains(agent()));
}

#[test]
fn an_agent_without_an_item_may_sleep_whatever_its_screen_shows() {
    assert_eq!(verdict(&[], &FixedScreen(None)), Ok(()));
}

#[test]
fn a_plain_waiting_item_on_a_clear_screen_does_not_keep_the_agent_awake() {
    let items = [item_of(AttentionKind::WaitingForInput)];
    assert_eq!(verdict(&items, &screen_of(&["ready", "> "])), Ok(()));
}

/// `claude` draws its mark before a sent text, which can be a numbered list.
#[test]
fn a_numbered_list_that_the_person_sent_does_not_keep_the_agent_awake() {
    let items = [item_of(AttentionKind::WaitingForInput)];
    let screen_with_cursor_at = |cursor_column| {
        let rows = ["\u{276f} 1. blue", "  2. green", "", "\u{276f} "];
        FixedScreen(Some(ScreenView {
            rows: rows.map(str::to_owned).to_vec(),
            cursor_row: 3,
            cursor_column,
        }))
    };
    let verdict_with = |cursor_column, markers| {
        item_allows_sleep(
            &items,
            &screen_with_cursor_at(cursor_column),
            agent(),
            markers,
        )
    };
    assert_eq!(verdict_with(2, QuestionMarkers::MarkedSentText), Ok(()));
    assert!(verdict_with(0, QuestionMarkers::MarkedSentText).is_err());
    assert!(verdict_with(2, QuestionMarkers::Standard).is_err());
}

/// 0018/FR-002 (b), changed by 0112: only the latest event says whether a question is
/// open.
#[test]
fn an_item_keeps_the_agent_awake_only_until_its_last_question_ended() {
    let clear = screen_of(&["ready", "> "]);
    let blocked = Err(WAITS_IN_NEEDS_YOU.to_owned());
    let asks = item_of(AttentionKind::PermissionAsked);
    assert_eq!(verdict(std::slice::from_ref(&asks), &clear), blocked);

    let ended = asked_and_ended(None);
    assert_eq!(verdict(std::slice::from_ref(&ended), &clear), Ok(()));

    let asks_again = recorded(Some(ended), AttentionKind::PermissionAsked);
    assert_eq!(verdict(&[asks_again], &clear), blocked);
}

/// 0112/SC-003: the end of a question does not free an item with another
/// cause.
#[test]
fn an_ended_question_does_not_hide_an_earlier_cause() {
    let clear = screen_of(&["ready", "> "]);
    let report = ItemReport::new("question".to_owned(), "pick one".to_owned(), NOW);
    let mut items = vec![record_report(None, agent(), report, None)];
    items.extend(
        [
            AttentionKind::Bell,
            AttentionKind::Failed,
            AttentionKind::Exited,
            AttentionKind::AutoHold,
            AttentionKind::ResumeHold,
            AttentionKind::LeftoverKept,
        ]
        .map(item_of),
    );
    for item in items {
        let cause = item.latest.kind;
        assert_eq!(
            verdict(&[asked_and_ended(Some(item))], &clear),
            Err(WAITS_IN_NEEDS_YOU.to_owned()),
            "{cause:?}"
        );
    }
}

#[test]
fn an_item_that_recorded_more_than_waits_keeps_the_agent_awake() {
    let clear = screen_of(&["ready", "> "]);
    for kind in [
        AttentionKind::Bell,
        AttentionKind::AutoHold,
        AttentionKind::ResumeHold,
    ] {
        assert_eq!(
            verdict(&[item_of(kind)], &clear),
            Err(WAITS_IN_NEEDS_YOU.to_owned()),
            "{kind:?}"
        );
    }
    let report = ItemReport::new("question".to_owned(), "pick one".to_owned(), NOW);
    let reported = record_report(None, agent(), report, None);
    assert_eq!(
        verdict(&[reported], &clear),
        Err(WAITS_IN_NEEDS_YOU.to_owned())
    );
}

#[test]
fn a_waiting_item_keeps_the_agent_awake_while_the_screen_shows_an_open_question() {
    let items = [item_of(AttentionKind::WaitingForInput)];
    let yes_no = screen_of(&["Overwrite the file? (y/n)"]);
    let choice_list = screen_of(&["Run this command?", "❯ 1. Yes", "  2. No"]);
    let permission = screen_of(&["Do you want to proceed?"]);
    for runtime in [yes_no, choice_list, permission] {
        assert_eq!(
            verdict(&items, &runtime),
            Err(QUESTION_SHOWS.to_owned()),
            "{:?}",
            runtime.0
        );
    }
}

#[test]
fn a_question_on_the_screen_is_the_reason_whatever_else_refuses_and_refuses_nothing_alone() {
    for reason in [WAITS_IN_NEEDS_YOU, PERMISSION_ASK_OPEN, QUESTION_SHOWS] {
        assert_eq!(
            question_comes_first(Err(reason.to_owned()), || true),
            Err(QUESTION_SHOWS.to_owned())
        );
        assert_eq!(
            question_comes_first(Err(reason.to_owned()), || false),
            Err(reason.to_owned())
        );
    }
    assert_eq!(question_comes_first(Ok(()), || true), Ok(()));
}

#[test]
fn a_waiting_item_keeps_the_agent_awake_while_its_screen_cannot_be_read() {
    let items = [item_of(AttentionKind::WaitingForInput)];
    // SC-006 counts 10 sleep checks.
    for _ in 0..10 {
        assert_eq!(
            verdict(&items, &FixedScreen(None)),
            Err(SCREEN_UNREADABLE.to_owned())
        );
    }
}

#[test]
fn the_idle_end_of_a_temp_stops_for_a_plain_waiting_item_too() {
    let items = [item_of(AttentionKind::WaitingForInput)];
    assert_eq!(
        item_blocks_idle_end(&items, agent()),
        Err(WAITS_IN_NEEDS_YOU.to_owned())
    );
    assert_eq!(item_blocks_idle_end(&[], agent()), Ok(()));
}

const PI_BORDER: &str = "────────────────────────────────────────";

#[test]
fn an_agent_with_a_dialog_of_pi_on_its_screen_is_refused_sleep_whatever_its_cli_is() {
    let items = [item_of(AttentionKind::WaitingForInput)];
    let trust = screen_of(&[
        PI_BORDER,
        "",
        " Trust project folder?",
        " /tmp/work",
        "",
        " → Trust",
        "   Do not trust",
        "",
        " ↑↓ navigate  enter select  escape/ctrl+c cancel",
        "",
        PI_BORDER,
        "/tmp/work",
        "0.0%/8.0k (auto)",
    ]);
    let pi = item_allows_sleep(&items, &trust, agent(), QuestionMarkers::Pi);
    assert_eq!(pi, Err(QUESTION_SHOWS.to_owned()));
    // The key hint marks a live dialog of any CLI (0093/FR-003).
    assert_eq!(verdict(&items, &trust), Err(QUESTION_SHOWS.to_owned()));
}

#[test]
fn a_pi_agent_at_its_idle_editor_may_sleep() {
    let items = [item_of(AttentionKind::WaitingForInput)];
    let idle = screen_of(&[
        " ▀▀█  v1.10.0",
        " █▀ █ escape interrupt · ctrl+c/ctrl+d clear/exit",
        "",
        PI_BORDER,
        "",
        PI_BORDER,
        "/tmp/work",
        "0.0%/8.0k (auto)",
    ]);
    assert_eq!(
        item_allows_sleep(&items, &idle, agent(), QuestionMarkers::Pi),
        Ok(())
    );
}

#[test]
fn each_program_gets_the_markers_of_its_own_screens() {
    let marker_of = |text: &str| question_markers(&AgentCommand::parse(text).expect("a command"));
    for pi in ["pi", "/usr/bin/pi --x", "PI"] {
        assert_eq!(marker_of(pi), QuestionMarkers::Pi, "{pi}");
    }
    for marked in ["claude", "codex pi", "/usr/bin/gemini --x"] {
        assert_eq!(
            marker_of(marked),
            QuestionMarkers::MarkedSentText,
            "{marked}"
        );
    }
    for other in ["agy", "opencode", "pip", "pi-agent", "npx pi", "bash"] {
        assert_eq!(marker_of(other), QuestionMarkers::Standard, "{other}");
    }
}
