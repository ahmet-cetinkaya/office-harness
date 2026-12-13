// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn reports(state: &str, count: usize) -> Vec<u8> {
    format!("\x1b]7501;state={state}\x1b\\")
        .repeat(count)
        .into_bytes()
}

#[test]
fn fifty_reports_in_one_second_pass_and_the_51st_is_dropped() {
    let mut gate = ProgramStatusGate::new();
    let events = gate.read(&reports("working", 51), Instant::now());
    assert_eq!(events.len(), MAX_REPORTS_PER_WINDOW);
    assert!(
        events
            .iter()
            .all(|event| matches!(event, TerminalEvent::ProgramStatus { .. }))
    );
}

#[test]
fn ten_thousand_reports_in_one_second_publish_fifty() {
    let mut gate = ProgramStatusGate::new();
    let events = gate.read(&reports("working", 10_000), Instant::now());
    assert_eq!(events.len(), MAX_REPORTS_PER_WINDOW);
}

#[test]
fn the_next_window_passes_reports_again() {
    let mut gate = ProgramStatusGate::new();
    let start = Instant::now();
    let _ = gate.read(&reports("working", 100), start);
    let events = gate.read(&reports("done", 1), start + WINDOW);
    assert_eq!(
        events,
        [TerminalEvent::ProgramStatus {
            state: ProgramState::Done,
            at: start + WINDOW
        }]
    );
}

#[test]
fn a_dropped_blocked_report_gives_one_dropped_event_for_the_window() {
    let mut gate = ProgramStatusGate::new();
    let at = Instant::now();
    let _ = gate.read(&reports("working", 50), at);
    let events = gate.read(&reports("blocked", 3), at);
    assert_eq!(events, [TerminalEvent::ProgramStatusDropped { at }]);
}

#[test]
fn a_dropped_report_that_is_not_blocked_gives_nothing() {
    let mut gate = ProgramStatusGate::new();
    let at = Instant::now();
    let _ = gate.read(&reports("working", 50), at);
    assert_eq!(gate.read(&reports("done", 1), at), []);
}

#[test]
fn the_event_carries_the_instant_of_the_read() {
    let mut gate = ProgramStatusGate::new();
    let at = Instant::now();
    let events = gate.read(&reports("blocked", 1), at);
    assert_eq!(
        events,
        [TerminalEvent::ProgramStatus {
            state: ProgramState::Blocked,
            at
        }]
    );
}
