// SPDX-License-Identifier: AGPL-3.0-or-later

use std::time::Instant;

use agent_application::common::hook_options_gate::{CheckedRelease, HookCheckKey};
use agent_application::common::models::CliVersion;
use agent_domain::value_objects::SessionId;
use kernel::AgentId;
use terminal_application::common::models::RunId;
use tokio::sync::mpsc;

use super::{PendingRetries, PendingRetry, RefusedOption, SpawnedRun};

fn retry() -> PendingRetry {
    PendingRetry {
        expected_run: SessionId::generate(),
        continued_from: None,
        refused: RefusedOption::Status(HookCheckKey {
            program: "codex".to_owned(),
            release: CheckedRelease::new(CliVersion::new(0, 166, 0), None),
        }),
        exit_detail: "the command ended with exit code 1".to_owned(),
    }
}

#[test]
fn an_unconnected_registry_holds_nothing() {
    let retries = PendingRetries::default();
    let agent = AgentId::generate();

    assert!(!retries.hold(agent, retry()));
    assert_eq!(retries.take(agent), None);
}

#[test]
fn a_held_retry_is_sent_and_taken_once() {
    let retries = PendingRetries::default();
    let (sender, mut receiver) = mpsc::unbounded_channel();
    retries.connect(sender);
    let agent = AgentId::generate();

    assert!(retries.hold(agent, retry()));

    assert_eq!(receiver.try_recv().ok(), Some(agent));
    assert!(retries.take(agent).is_some());
    assert_eq!(retries.take(agent), None);
}

#[test]
fn a_closed_task_takes_the_entry_back() {
    let retries = PendingRetries::default();
    let (sender, receiver) = mpsc::unbounded_channel();
    retries.connect(sender);
    drop(receiver);
    let agent = AgentId::generate();

    assert!(!retries.hold(agent, retry()));
    assert_eq!(retries.take(agent), None);
}

#[test]
fn a_stop_mark_names_one_run() {
    let retries = PendingRetries::default();
    let agent = AgentId::generate();
    retries.mark_stop(agent, RunId(2));

    assert!(!retries.take_stop_mark(agent, RunId(1)));
    assert!(retries.take_stop_mark(agent, RunId(2)));
    assert!(!retries.take_stop_mark(agent, RunId(2)));
}

#[test]
fn an_agent_with_an_entry_gets_no_stop_mark() {
    let retries = PendingRetries::default();
    let (sender, _receiver) = mpsc::unbounded_channel();
    retries.connect(sender);
    let agent = AgentId::generate();
    assert!(retries.hold(agent, retry()));

    retries.mark_stop(agent, RunId(1));

    assert!(!retries.take_stop_mark(agent, RunId(1)));
}

#[test]
fn a_spawned_run_is_taken_only_for_its_run() {
    let retries = PendingRetries::default();
    let agent = AgentId::generate();
    let run = SpawnedRun {
        run: RunId(3),
        session_id: SessionId::generate(),
        spawned_at: Instant::now(),
        has_status_options: true,
    };
    retries.run_started(agent, run);

    assert_eq!(retries.take_spawned_run(agent, RunId(2)), None);
    assert_eq!(retries.take_spawned_run(agent, RunId(3)), Some(run));
    assert_eq!(retries.take_spawned_run(agent, RunId(3)), None);
}

#[test]
fn a_delete_forgets_only_the_missing_agents() {
    let retries = PendingRetries::default();
    let (sender, _receiver) = mpsc::unbounded_channel();
    retries.connect(sender);
    let kept = AgentId::generate();
    let deleted = AgentId::generate();
    assert!(retries.hold(kept, retry()));
    assert!(retries.hold(deleted, retry()));

    let forgotten = retries.forget_deleted_agents(|agent_id| agent_id == kept);

    assert_eq!(forgotten, vec![deleted]);
    assert!(retries.take(kept).is_some());
    assert_eq!(retries.take(deleted), None);
}

#[test]
fn the_server_stop_clears_everything() {
    let retries = PendingRetries::default();
    let (sender, _receiver) = mpsc::unbounded_channel();
    retries.connect(sender);
    let agent = AgentId::generate();
    assert!(retries.hold(agent, retry()));
    retries.mark_stop(AgentId::generate(), RunId(1));

    retries.clear();

    assert_eq!(retries.take(agent), None);
}

#[test]
fn a_retry_of_the_latest_running_run_stays() {
    let retries = PendingRetries::default();
    let (sender, _receiver) = mpsc::unbounded_channel();
    retries.connect(sender);
    let agent = AgentId::generate();
    let held = retry();
    let run = held.expected_run;
    assert!(retries.hold(agent, held));

    assert!(retries.keep_if_current(agent, Some(run), true));
    assert!(retries.take(agent).is_some());
}

#[test]
fn a_retry_of_an_earlier_run_or_of_an_agent_that_does_not_run_is_dropped() {
    let cases = [
        (Some(SessionId::generate()), true),
        (None, true),
        (None, false),
    ];
    for (latest_run, is_running) in cases {
        let retries = PendingRetries::default();
        let (sender, _receiver) = mpsc::unbounded_channel();
        retries.connect(sender);
        let agent = AgentId::generate();
        assert!(retries.hold(agent, retry()));

        assert!(!retries.keep_if_current(agent, latest_run, is_running));
        assert_eq!(retries.take(agent), None, "{latest_run:?} {is_running}");
    }
}

#[test]
fn a_retry_of_the_latest_run_is_dropped_when_the_agent_does_not_run() {
    let retries = PendingRetries::default();
    let (sender, _receiver) = mpsc::unbounded_channel();
    retries.connect(sender);
    let agent = AgentId::generate();
    let held = retry();
    let run = held.expected_run;
    assert!(retries.hold(agent, held));

    assert!(!retries.keep_if_current(agent, Some(run), false));
    assert_eq!(retries.take(agent), None);
}
