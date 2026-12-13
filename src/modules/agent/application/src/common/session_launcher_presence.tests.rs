// SPDX-License-Identifier: AGPL-3.0-or-later

//! The presence check of a continue (0053 D5): it runs before the request
//! takes its turn in the status order, every continue reads its answer, and
//! every start of a continue passes through that gate.

use std::fs;
use std::path::{Path, PathBuf};

use agent_domain::entities::{Agent, DefinitionChange, Session};
use agent_domain::enums::AgentStatus;
use agent_domain::value_objects::ExitResult;

use super::agent_with;
use crate::common::errors::ApplicationError;
use crate::common::interfaces::AgentStore;
use crate::common::session_launcher::LaunchKind;
use crate::test_support::Office;

const LOST_REASON: &str = "checked no longer stores session x for this folder";

/// An agent whose first session ended; its status is `status`.
fn ended(office: &Office, command: &str, status: AgentStatus) -> (Agent, Session) {
    let agent = agent_with(office, command, AgentStatus::Stopped);
    let session = office
        .start_agent()
        .handle(agent.id)
        .expect("start")
        .session;
    office
        .end_session()
        .handle(agent.id, &ExitResult::Interrupted)
        .expect("end");
    office
        .agents
        .update_status(agent.id, status)
        .expect("status");
    (agent, session)
}

#[test]
fn a_pick_reads_the_answer_that_was_checked_before_its_turn() {
    let office = Office::new();
    let (_, first) = ended(&office, "checked", AgentStatus::Exited);

    let scope = office
        .launcher()
        .check_starts_ahead_of_session(first.id)
        .expect("checked ahead");
    assert_eq!(office.presence.flags_seen().len(), 1);
    // The CLI loses the session after the check; the pick still reads the
    // answer of the check that ran ahead.
    office.presence.lose_every_session(LOST_REASON);
    let outcome = office
        .continue_session()
        .handle(first.id)
        .expect("continues");
    drop(scope);

    assert_eq!(outcome.session.continued_from, Some(first.id));
    assert_eq!(office.presence.flags_seen().len(), 1);
}

#[test]
fn a_session_found_missing_ahead_refuses_the_pick_without_a_second_check() {
    let office = Office::new();
    let (_, first) = ended(&office, "checked", AgentStatus::Exited);
    office.presence.lose_every_session(LOST_REASON);

    let scope = office
        .launcher()
        .check_starts_ahead_of_session(first.id)
        .expect("checked ahead");
    let error = office
        .continue_session()
        .handle(first.id)
        .expect_err("refused");
    drop(scope);

    assert_eq!(
        error.to_string(),
        format!("cannot be continued: {LOST_REASON}")
    );
    assert_eq!(office.presence.flags_seen().len(), 1);
}

#[test]
fn a_resume_and_a_wake_read_the_answer_of_the_latest_session_checked_ahead() {
    for (status, wake) in [
        (AgentStatus::Interrupted, false),
        (AgentStatus::Asleep, true),
    ] {
        let office = Office::new();
        let (agent, first) = ended(&office, "checked", status);

        let scope = office
            .launcher()
            .check_starts_ahead_of_latest_session(agent.id)
            .expect("checked ahead");
        office.presence.lose_every_session(LOST_REASON);
        let handler = office.resume_agent();
        let outcome = if wake {
            handler.wake(agent.id)
        } else {
            handler.resume(agent.id)
        }
        .expect("started");
        drop(scope);

        assert!(outcome.continued, "wake {wake}");
        assert_eq!(outcome.start.session.continued_from, Some(first.id));
        assert_eq!(office.presence.flags_seen().len(), 1);
    }
}

#[test]
fn a_continue_with_no_scope_checks_in_place() {
    let office = Office::new();
    let (_, first) = ended(&office, "checked", AgentStatus::Exited);

    office
        .continue_session()
        .handle(first.id)
        .expect("continues");

    assert_eq!(office.presence.flags_seen().len(), 1);
}

#[test]
fn a_cli_that_does_not_check_its_sessions_gets_no_check_ahead() {
    let office = Office::new();
    let (agent, first) = ended(&office, "claude", AgentStatus::Interrupted);
    let launcher = office.launcher();

    let by_session = launcher.check_starts_ahead_of_session(first.id);
    let by_agent = launcher.check_starts_ahead_of_latest_session(agent.id);

    assert!(by_session.is_none() && by_agent.is_none());
    assert_eq!(office.presence.flags_seen(), Vec::<Vec<String>>::new());
}

#[test]
fn a_scope_gone_leaves_no_answer_for_the_next_request() {
    let office = Office::new();
    let (_, first) = ended(&office, "checked", AgentStatus::Exited);
    drop(
        office
            .launcher()
            .check_starts_ahead_of_session(first.id)
            .expect("checked ahead"),
    );
    office.presence.lose_every_session(LOST_REASON);

    let error = office
        .continue_session()
        .handle(first.id)
        .expect_err("refused by a check in place");

    assert!(error.to_string().contains(LOST_REASON), "{error}");
    assert_eq!(office.presence.flags_seen().len(), 2);
}

/// A continue of `first` that was prepared and gated for `agent`, then meets
/// a save that gives the command `command`.
fn continue_after_save(
    office: &Office,
    agent: &Agent,
    first: &Session,
    command: &str,
    note: Option<&str>,
) -> Result<Session, ApplicationError> {
    let mut agent = office.agents.find(agent.id).expect("find").expect("agent");
    let kind = LaunchKind::Continue {
        from: first,
        cli_session_id: first.cli_session_id.as_deref().expect("id"),
    };
    let launcher = office.launcher();
    let mut prepared = launcher.prepare(&agent, &kind).expect("prepare");
    if let Some(note) = note {
        prepared = prepared.with_note(note.to_owned());
    }
    office.change_definition(
        agent.id,
        &DefinitionChange {
            command: Some(command.to_owned()),
            ..DefinitionChange::default()
        },
    );
    launcher
        .start(&mut agent, &kind, prepared)
        .map(|outcome| outcome.session)
}

/// FR-003: the retry after a save must not continue where nothing was
/// checked.
#[test]
fn a_save_that_moves_the_checked_place_gives_up_the_continue() {
    let office = Office::new();
    let (agent, first) = ended(&office, "checked", AgentStatus::Exited);

    let error = continue_after_save(
        &office,
        &agent,
        &first,
        "checked --session-dir /tmp/x",
        None,
    )
    .expect_err("not checked there");

    assert!(matches!(error, ApplicationError::Conflict(_)), "{error}");
    assert_eq!(office.terminals.started().len(), 1);
}

#[test]
fn a_save_that_leaves_the_checked_place_keeps_the_note_of_the_first_start() {
    let office = Office::new();
    let (agent, first) = ended(&office, "checked", AgentStatus::Exited);

    let session = continue_after_save(&office, &agent, &first, "checked", Some("the office note"))
        .expect("continues");

    assert_eq!(session.continued_from, Some(first.id));
    assert_eq!(
        office.terminals.started()[1].session_note.as_deref(),
        Some("the office note")
    );
}

/// A change of the command or the environment between the check ahead and
/// the turn makes the kept answer another question.
#[test]
fn an_answer_kept_for_another_command_is_not_used() {
    let office = Office::new();
    let (agent, first) = ended(&office, "checked", AgentStatus::Exited);
    let scope = office
        .launcher()
        .check_starts_ahead_of_session(first.id)
        .expect("checked ahead");
    office.change_definition(
        agent.id,
        &DefinitionChange {
            command: Some("checked --session-dir /tmp/x".to_owned()),
            ..DefinitionChange::default()
        },
    );

    office
        .continue_session()
        .handle(first.id)
        .expect("continues");
    drop(scope);

    assert_eq!(office.presence.flags_seen().len(), 2);
}

/// Every source file under `folder`, as a path and its text.
fn sources_under(folder: &Path) -> Vec<(PathBuf, String)> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder).expect("folder") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            found.extend(sources_under(&path));
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            let text = fs::read_to_string(&path).expect("source");
            found.push((path, text));
        }
    }
    found
}

fn is_test_file(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.ends_with(".tests.rs") || name == "test_support.rs")
}

#[test]
fn every_start_that_continues_a_session_passes_through_the_presence_gate() {
    let sources: Vec<(PathBuf, String)> =
        sources_under(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"))
            .into_iter()
            .filter(|(path, _)| !is_test_file(path))
            .collect();
    let file_name = |path: &Path| {
        path.file_name()
            .expect("name")
            .to_string_lossy()
            .into_owned()
    };

    let mut continuing: Vec<String> = sources
        .iter()
        .filter(|(_, text)| text.contains("LaunchKind::Continue {"))
        .filter(|(path, _)| file_name(path) != "session_launcher.rs")
        .map(|(path, _)| file_name(path))
        .collect();
    continuing.sort();
    // The three requests that continue a session: a person's pick, a resume
    // or a wake, and the reopen of a task session.
    assert_eq!(
        continuing,
        [
            "continue_session_handler.rs",
            "resume_agent_handler.rs",
            "start_task_session_handler.rs",
        ]
    );
    for (path, text) in &sources {
        if continuing.contains(&file_name(path)) {
            assert!(text.contains(".presence_of("), "{}", path.display());
        }
    }
    // The launcher's retry after a save gives up a continue that moved.
    let launcher_text = sources
        .iter()
        .find(|(path, _)| file_name(path) == "session_launcher.rs")
        .map(|(_, text)| text)
        .expect("the launcher");
    assert!(launcher_text.contains("Self::checked_place_moved("));
    // The adapter's own continue is called by the launcher only.
    let callers: Vec<String> = sources
        .iter()
        .filter(|(_, text)| text.contains(".continue_session("))
        .map(|(path, _)| file_name(path))
        .collect();
    assert_eq!(callers, ["session_launcher.rs"]);
}
