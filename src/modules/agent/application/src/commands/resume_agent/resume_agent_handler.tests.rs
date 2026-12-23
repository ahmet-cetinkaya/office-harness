// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::entities::Agent;
use agent_domain::value_objects::OfficeAdditions;
use kernel::{Actor, Timestamp};
use tempfile::TempDir;

use super::*;
use crate::common::actor_scope::ActorScope;
use crate::common::interfaces::ProjectStore as _;
use crate::test_support::Office;

/// An agent whose first session ended with `result`, in `status`.
fn agent_after(
    office: &Office,
    command: &str,
    result: &ExitResult,
    status: AgentStatus,
) -> (Agent, Session) {
    let folder = TempDir::new().expect("folder");
    let agent = office.add_agent(
        "Ana",
        command,
        folder.keep().as_path(),
        AgentStatus::Stopped,
    );
    let session = office
        .start_agent()
        .handle(agent.id)
        .expect("start")
        .session;
    office.end_session().handle(agent.id, result).expect("end");
    office
        .agents
        .update_status(agent.id, status)
        .expect("status");
    (agent, session)
}

fn last_entry(office: &Office) -> crate::common::models::AgentActionEntry {
    office.recorder.entries().pop().expect("an entry")
}

#[test]
fn an_interrupted_agent_continues_its_last_session_and_the_record_has_no_detail() {
    let office = Office::new();
    let (agent, first) = agent_after(
        &office,
        "claude",
        &ExitResult::Interrupted,
        AgentStatus::Interrupted,
    );

    let outcome = office.resume_agent().resume(agent.id).expect("resume");

    assert!(outcome.continued);
    assert_eq!(outcome.reason, None);
    assert_eq!(outcome.start.session.continued_from, Some(first.id));
    let entry = last_entry(&office);
    assert_eq!(entry.action, AgentAction::Continue);
    assert_eq!(entry.detail, None);
}

#[test]
fn a_lost_session_is_continued_like_an_interrupted_one() {
    let office = Office::new();
    let (agent, first) = agent_after(
        &office,
        "claude",
        &ExitResult::Lost,
        AgentStatus::Interrupted,
    );

    let outcome = office.resume_agent().resume(agent.id).expect("resume");

    assert!(outcome.continued);
    assert_eq!(outcome.start.session.continued_from, Some(first.id));
}

#[test]
fn a_cli_that_cannot_continue_gets_a_new_session_with_the_reason_in_the_record() {
    let office = Office::new();
    let (agent, _) = agent_after(
        &office,
        "generic",
        &ExitResult::Interrupted,
        AgentStatus::Interrupted,
    );

    let outcome = office.resume_agent().resume(agent.id).expect("resume");

    let reason = "the agent's command does not support continuing a session";
    assert!(!outcome.continued);
    assert_eq!(outcome.reason.as_deref(), Some(reason));
    assert_eq!(outcome.start.session.continued_from, None);
    let entry = last_entry(&office);
    assert_eq!(entry.action, AgentAction::Start);
    assert_eq!(
        entry.detail.as_deref(),
        Some(format!("new session: {reason}").as_str())
    );
}

const OTHER_ORIGIN_REASON: &str = "Started with another command or folder; it cannot be continued.";

fn change_command(office: &Office, agent: &Agent, command: &str) {
    office.change_definition(
        agent.id,
        &agent_domain::entities::DefinitionChange {
            command: Some(command.to_owned()),
            ..agent_domain::entities::DefinitionChange::default()
        },
    );
}

#[test]
fn a_resume_after_a_command_change_starts_a_new_session_with_the_reason_in_the_record() {
    let office = Office::new();
    let (agent, _) = agent_after(
        &office,
        "claude",
        &ExitResult::Interrupted,
        AgentStatus::Interrupted,
    );
    change_command(&office, &agent, "tracked");

    let outcome = office.resume_agent().resume(agent.id).expect("resume");

    assert!(!outcome.continued);
    assert_eq!(outcome.reason.as_deref(), Some(OTHER_ORIGIN_REASON));
    assert_eq!(outcome.start.session.continued_from, None);
    let entry = last_entry(&office);
    assert_eq!(entry.action, AgentAction::Start);
    assert_eq!(
        entry.detail.as_deref(),
        Some(format!("new session: {OTHER_ORIGIN_REASON}").as_str())
    );
}

#[test]
fn a_wake_after_a_command_change_starts_a_new_session_with_the_reason_in_the_record() {
    let office = Office::new();
    let (agent, _) = agent_after(&office, "claude", &ExitResult::Signal, AgentStatus::Stopped);
    change_command(&office, &agent, "tracked");
    office
        .agents
        .update_status(agent.id, AgentStatus::Asleep)
        .expect("status");

    let outcome = office.resume_agent().wake(agent.id).expect("wake");

    assert!(!outcome.continued);
    assert_eq!(outcome.reason.as_deref(), Some(OTHER_ORIGIN_REASON));
    let entry = last_entry(&office);
    assert_eq!(entry.action, AgentAction::Wake);
    assert_eq!(
        entry.detail.as_deref(),
        Some(format!("new session: {OTHER_ORIGIN_REASON}").as_str())
    );
}

#[test]
fn an_agent_without_a_session_gets_a_new_one() {
    let office = Office::new();
    let folder = TempDir::new().expect("folder");
    let agent = office.add_agent("Ana", "claude", folder.path(), AgentStatus::Interrupted);

    let outcome = office.resume_agent().resume(agent.id).expect("resume");

    assert!(!outcome.continued);
    assert_eq!(
        last_entry(&office).detail.as_deref(),
        Some("new session: the agent has no earlier session")
    );
}

#[test]
fn an_agent_that_is_not_interrupted_is_a_conflict_and_nothing_starts() {
    let office = Office::new();
    let (agent, _) = agent_after(&office, "claude", &ExitResult::Code(0), AgentStatus::Exited);

    let error = office
        .resume_agent()
        .resume(agent.id)
        .expect_err("conflict");

    assert_eq!(
        error,
        ApplicationError::Conflict("the agent is no longer interrupted".to_owned())
    );
    assert_eq!(office.terminals.started().len(), 1);
}

#[test]
fn only_the_office_resumes_an_agent_whose_cli_ended_by_itself() {
    for status in [AgentStatus::Exited, AgentStatus::Failed] {
        for actor in [Actor::User, Actor::Agent(AgentId::generate())] {
            let office = Office::new();
            let (agent, _) = agent_after(&office, "claude", &ExitResult::Code(1), status);

            let _scope = ActorScope::enter(actor);
            let error = office
                .resume_agent()
                .resume(agent.id)
                .expect_err("conflict");

            assert_eq!(
                error,
                ApplicationError::Conflict("the agent is no longer interrupted".to_owned()),
                "{status:?} {actor:?}"
            );
            assert_eq!(office.terminals.started().len(), 1, "{status:?} {actor:?}");
        }
        let office = Office::new();
        let (agent, _) = agent_after(&office, "claude", &ExitResult::Code(1), status);

        let _scope = ActorScope::enter(Actor::Office);
        let outcome = office.resume_agent().resume(agent.id).expect("resume");

        assert!(outcome.start.agent.status.is_running(), "{status:?}");
        assert_eq!(office.terminals.started().len(), 2, "{status:?}");
        assert_eq!(last_entry(&office).actor, Actor::Office, "{status:?}");
    }
}

#[test]
fn an_unknown_agent_is_not_found() {
    let office = Office::new();

    let error = office
        .resume_agent()
        .resume(AgentId::generate())
        .expect_err("unknown");

    assert!(matches!(error, ApplicationError::NotFound(_)));
}

#[test]
fn a_command_that_cannot_start_is_a_success_with_a_failure_that_the_record_keeps() {
    let office = Office::new();
    let (agent, _) = agent_after(
        &office,
        "nonesuch",
        &ExitResult::Interrupted,
        AgentStatus::Interrupted,
    );
    office.terminals.make_unstartable("nonesuch");

    let outcome = office.resume_agent().resume(agent.id).expect("resume");

    assert!(outcome.start.failure.is_some());
    assert_eq!(outcome.start.agent.status, AgentStatus::Failed);
    assert_eq!(last_entry(&office).failure, outcome.start.failure);
}

#[test]
fn the_fall_back_starts_a_new_session_after_a_continue_that_ended_by_itself() {
    let office = Office::new();
    let (agent, refused) =
        agent_after(&office, "claude", &ExitResult::Code(1), AgentStatus::Exited);

    let _scope = ActorScope::enter(Actor::Office);
    let outcome = office
        .resume_agent()
        .fall_back(agent.id, refused.id)
        .expect("fall back");

    assert_eq!(outcome.start.session.continued_from, None);
    assert!(!outcome.continued);
    assert_eq!(
        outcome.reason.as_deref(),
        Some("the CLI ended 0 s after the continue, with exit code 1")
    );
    let entry = last_entry(&office);
    assert_eq!(entry.actor, Actor::Office);
    assert_eq!(entry.action, AgentAction::Start);
    assert_eq!(
        entry.detail.as_deref(),
        Some("new session: the CLI ended 0 s after the continue, with exit code 1")
    );
}

#[test]
fn the_fall_back_is_a_conflict_after_a_stop() {
    let office = Office::new();
    let (agent, refused) =
        agent_after(&office, "claude", &ExitResult::Signal, AgentStatus::Stopped);

    let error = office
        .resume_agent()
        .fall_back(agent.id, refused.id)
        .expect_err("conflict");

    assert_eq!(
        error,
        ApplicationError::Conflict("the agent changed after the refused session".to_owned())
    );
    assert_eq!(office.terminals.started().len(), 1);
}

#[test]
fn the_fall_back_is_a_conflict_when_a_newer_session_exists() {
    let office = Office::new();
    let (agent, refused) =
        agent_after(&office, "claude", &ExitResult::Code(1), AgentStatus::Failed);
    office.start_agent().handle(agent.id).expect("newer start");
    office
        .end_session()
        .handle(agent.id, &ExitResult::Code(1))
        .expect("end");
    office
        .agents
        .update_status(agent.id, AgentStatus::Failed)
        .expect("status");

    let error = office
        .resume_agent()
        .fall_back(agent.id, refused.id)
        .expect_err("conflict");

    assert!(matches!(error, ApplicationError::Conflict(_)));
}

fn ended_session(started: i64, ended: i64, result: ExitResult) -> Session {
    let mut session = Session::begin(
        SessionId::generate(),
        AgentId::generate(),
        None,
        None,
        OfficeAdditions::default(),
        Timestamp::from_unix_millis(started),
    );
    session.end(result, Timestamp::from_unix_millis(ended));
    session
}

#[test]
fn the_reason_counts_whole_seconds_rounded_down() {
    let session = ended_session(1_000, 4_999, ExitResult::Code(2));

    assert_eq!(
        refusal_reason(&session).as_deref(),
        Some("the CLI ended 3 s after the continue, with exit code 2")
    );
}

#[test]
fn the_reason_names_a_result_that_is_not_a_code() {
    let session = ended_session(0, 2_000, ExitResult::Signal);

    assert_eq!(
        refusal_reason(&session).as_deref(),
        Some("the CLI ended 2 s after the continue, with result signal")
    );
}

#[test]
fn the_reason_of_a_continue_that_did_not_start_carries_the_text() {
    let session = ended_session(0, 0, ExitResult::SpawnError("no such program".to_owned()));

    assert_eq!(
        refusal_reason(&session).as_deref(),
        Some("the continue did not start: no such program")
    );
}

#[test]
fn an_asleep_agent_wakes_into_its_last_session_and_the_record_is_a_wake_without_detail() {
    let office = Office::new();
    let (agent, first) = agent_after(&office, "claude", &ExitResult::Signal, AgentStatus::Asleep);

    let outcome = office.resume_agent().wake(agent.id).expect("wake");

    assert!(outcome.continued);
    assert_eq!(outcome.reason, None);
    assert_eq!(outcome.start.session.continued_from, Some(first.id));
    let wakes: Vec<_> = office
        .recorder
        .entries()
        .into_iter()
        .filter(|entry| entry.action == AgentAction::Wake)
        .collect();
    assert_eq!(wakes.len(), 1);
    assert_eq!(wakes[0].detail, None);
}

#[test]
fn a_wake_with_a_detail_keeps_it_in_the_record_and_before_the_new_session_note() {
    let office = Office::new();
    let (agent, _) = agent_after(&office, "claude", &ExitResult::Signal, AgentStatus::Asleep);
    office
        .resume_agent()
        .wake_with_detail(agent.id, Some(WAKE_DETAIL))
        .expect("wake");
    assert_eq!(
        wake_entries(&office)[0].detail.as_deref(),
        Some(WAKE_DETAIL)
    );

    let office = Office::new();
    let (agent, _) = agent_after(&office, "generic", &ExitResult::Signal, AgentStatus::Asleep);
    office
        .resume_agent()
        .wake_with_detail(agent.id, Some(WAKE_DETAIL))
        .expect("wake");
    let detail = wake_entries(&office)[0].detail.clone().expect("detail");
    assert!(
        detail.starts_with(&format!("{WAKE_DETAIL}; new session: ")),
        "{detail}"
    );
}

#[test]
fn a_wake_with_a_cli_that_cannot_continue_starts_a_new_session_with_the_reason() {
    let office = Office::new();
    let (agent, _) = agent_after(&office, "generic", &ExitResult::Signal, AgentStatus::Asleep);

    let outcome = office.resume_agent().wake(agent.id).expect("wake");

    let reason = "the agent's command does not support continuing a session";
    assert!(!outcome.continued);
    assert_eq!(outcome.reason.as_deref(), Some(reason));
    let entry = last_entry(&office);
    assert_eq!(entry.action, AgentAction::Wake);
    assert_eq!(
        entry.detail.as_deref(),
        Some(format!("new session: {reason}").as_str())
    );
}

#[test]
fn an_agent_that_is_not_asleep_cannot_be_woken_and_nothing_starts() {
    let office = Office::new();
    let (agent, _) = agent_after(
        &office,
        "claude",
        &ExitResult::Interrupted,
        AgentStatus::Interrupted,
    );
    let entries_before = office.recorder.entries().len();

    let error = office.resume_agent().wake(agent.id).expect_err("conflict");

    assert_eq!(
        error,
        ApplicationError::Conflict("the agent is no longer asleep".to_owned())
    );
    assert_eq!(office.terminals.started().len(), 1);
    assert_eq!(office.recorder.entries().len(), entries_before);
}

#[test]
fn an_archived_agent_is_neither_resumed_nor_woken_nor_given_the_fall_back() {
    let office = Office::new();
    let (agent, session) = agent_after(
        &office,
        "claude",
        &ExitResult::Code(0),
        AgentStatus::Interrupted,
    );
    office.agents.archive(agent.id);

    let resumed = office.resume_agent().resume(agent.id);
    office
        .agents
        .update_status(agent.id, AgentStatus::Asleep)
        .expect("status");
    let woken = office.resume_agent().wake(agent.id);
    let fallen_back = office.resume_agent().fall_back(agent.id, session.id);

    for refused in [resumed, woken, fallen_back] {
        assert!(
            matches!(refused, Err(ApplicationError::Archived(_))),
            "{refused:?}"
        );
    }
    assert_eq!(office.terminals.started().len(), 1, "only the first start");
}

const WAKE_DETAIL: &str = "a directive from the sender";
const NO_CONTINUE_REASON: &str = "the agent's command does not support continuing a session";

fn wake_entries(office: &Office) -> Vec<crate::common::models::AgentActionEntry> {
    office
        .recorder
        .entries()
        .into_iter()
        .filter(|entry| entry.action == AgentAction::Wake)
        .collect()
}

#[test]
fn a_continue_only_wake_continues_the_last_session_and_records_one_wake_with_the_detail() {
    let office = Office::new();
    let (agent, first) = agent_after(&office, "claude", &ExitResult::Signal, AgentStatus::Asleep);

    let outcome = office
        .resume_agent()
        .wake_continue_only(agent.id, WAKE_DETAIL)
        .expect("wake");

    assert!(outcome.continued);
    assert_eq!(outcome.start.session.continued_from, Some(first.id));
    let wakes = wake_entries(&office);
    assert_eq!(wakes.len(), 1);
    assert_eq!(wakes[0].detail.as_deref(), Some(WAKE_DETAIL));
}

#[test]
fn a_continue_only_wake_without_a_continuation_is_a_conflict_that_starts_nothing_and_records_the_reason()
 {
    let office = Office::new();
    let (agent, _) = agent_after(&office, "generic", &ExitResult::Signal, AgentStatus::Asleep);

    let error = office
        .resume_agent()
        .wake_continue_only(agent.id, WAKE_DETAIL)
        .expect_err("conflict");

    assert_eq!(
        error,
        ApplicationError::Conflict(NO_CONTINUE_REASON.to_owned())
    );
    assert_eq!(office.terminals.started().len(), 1, "only the first start");
    let wakes = wake_entries(&office);
    assert_eq!(wakes.len(), 1);
    assert_eq!(
        wakes[0].detail.as_deref(),
        Some(format!("{WAKE_DETAIL}; not continued: {NO_CONTINUE_REASON}").as_str())
    );
}

#[test]
fn a_continue_only_wake_of_an_agent_without_a_session_never_starts_a_new_one() {
    let office = Office::new();
    let folder = TempDir::new().expect("folder");
    let agent = office.add_agent("Ana", "claude", folder.path(), AgentStatus::Asleep);

    let error = office
        .resume_agent()
        .wake_continue_only(agent.id, WAKE_DETAIL)
        .expect_err("conflict");

    assert_eq!(
        error,
        ApplicationError::Conflict(NO_EARLIER_SESSION.to_owned())
    );
    assert_eq!(office.terminals.started().len(), 0);
}

#[test]
fn a_continue_only_wake_whose_lookup_fails_records_one_entry_and_starts_nothing() {
    let office = Office::new();
    let (agent, _) = agent_after(&office, "claude", &ExitResult::Signal, AgentStatus::Stopped);
    office.change_definition(
        agent.id,
        &agent_domain::entities::DefinitionChange {
            working_folder: Some(std::path::PathBuf::new()),
            project_id: Some(Some(kernel::ProjectId::generate())),
            ..agent_domain::entities::DefinitionChange::default()
        },
    );
    office
        .agents
        .update_status(agent.id, AgentStatus::Asleep)
        .expect("status");

    let error = office
        .resume_agent()
        .wake_continue_only(agent.id, WAKE_DETAIL)
        .expect_err("the project cannot be read");

    let wakes = wake_entries(&office);
    assert_eq!(wakes.len(), 1);
    assert_eq!(
        wakes[0].detail.as_deref(),
        Some(format!("{WAKE_DETAIL}; not continued: {error}").as_str())
    );
    assert_eq!(office.terminals.started().len(), 1, "only the first start");
}

#[test]
fn a_continue_only_wake_that_fails_to_start_records_exactly_one_entry() {
    let office = Office::new();
    let (agent, _) = agent_after(
        &office,
        "nonesuch",
        &ExitResult::Signal,
        AgentStatus::Asleep,
    );
    office.terminals.make_unstartable("nonesuch");

    let outcome = office
        .resume_agent()
        .wake_continue_only(agent.id, WAKE_DETAIL)
        .expect("wake");

    assert!(outcome.start.failure.is_some());
    let wakes = wake_entries(&office);
    assert_eq!(wakes.len(), 1);
    assert_eq!(wakes[0].failure, outcome.start.failure);
}

#[test]
fn a_continue_only_wake_keeps_the_archived_and_not_asleep_refusals() {
    let office = Office::new();
    let (agent, _) = agent_after(&office, "claude", &ExitResult::Code(0), AgentStatus::Exited);

    let not_asleep = office
        .resume_agent()
        .wake_continue_only(agent.id, WAKE_DETAIL);
    office.agents.archive(agent.id);
    office
        .agents
        .update_status(agent.id, AgentStatus::Asleep)
        .expect("status");
    let archived = office
        .resume_agent()
        .wake_continue_only(agent.id, WAKE_DETAIL);

    assert_eq!(
        not_asleep,
        Err(ApplicationError::Conflict(
            "the agent is no longer asleep".to_owned()
        ))
    );
    assert!(matches!(archived, Err(ApplicationError::Archived(_))));
    assert_eq!(wake_entries(&office).len(), 0);
}

#[test]
fn the_check_passes_for_a_continuable_session() {
    let office = Office::new();
    let (agent, _) = agent_after(&office, "claude", &ExitResult::Signal, AgentStatus::Asleep);

    assert_eq!(
        office.resume_agent().can_wake_for_entry(agent.id, false),
        Ok(())
    );
}

#[test]
fn the_check_says_unreadable_and_not_a_reason_when_the_agent_cannot_be_read() {
    let office = Office::new();

    let refusal = office
        .resume_agent()
        .can_wake_for_entry(AgentId::generate(), false)
        .expect_err("no such agent");

    assert!(
        matches!(refusal, ContinueRefusal::Unreadable(_)),
        "{refusal:?}"
    );
}

#[test]
fn the_check_names_a_cli_without_continue_support() {
    let office = Office::new();
    let (agent, _) = agent_after(&office, "generic", &ExitResult::Signal, AgentStatus::Asleep);

    assert_eq!(
        office.resume_agent().can_wake_for_entry(agent.id, false),
        Err(ContinueRefusal::Reason(NO_CONTINUE_REASON.to_owned()))
    );
}

#[test]
fn the_check_names_a_session_that_never_started() {
    let office = Office::new();
    let (agent, _) = agent_after(
        &office,
        "claude",
        &ExitResult::SpawnError("no such program".to_owned()),
        AgentStatus::Asleep,
    );

    assert_eq!(
        office.resume_agent().can_wake_for_entry(agent.id, false),
        Err(ContinueRefusal::Reason(
            "the session never started".to_owned()
        ))
    );
}

#[test]
fn the_check_names_another_origin() {
    let office = Office::new();
    let (agent, _) = agent_after(&office, "claude", &ExitResult::Signal, AgentStatus::Stopped);
    change_command(&office, &agent, "tracked");
    office
        .agents
        .update_status(agent.id, AgentStatus::Asleep)
        .expect("status");

    assert_eq!(
        office.resume_agent().can_wake_for_entry(agent.id, false),
        Err(ContinueRefusal::Reason(OTHER_ORIGIN_REASON.to_owned()))
    );
}

#[test]
fn the_check_names_a_session_without_the_cli_session_id() {
    let office = Office::new();
    let (agent, _) = agent_after(
        &office,
        "untracked",
        &ExitResult::Signal,
        AgentStatus::Asleep,
    );

    let ContinueRefusal::Reason(reason) = office
        .resume_agent()
        .can_wake_for_entry(agent.id, false)
        .expect_err("no id")
    else {
        panic!("a reason, not a failed lookup");
    };

    assert!(reason.contains("could not tell which of the CLI's sessions"));
}

#[test]
fn a_running_session_with_an_id_passes_only_for_an_agent_going_to_sleep() {
    let office = Office::new();
    let folder = TempDir::new().expect("folder");
    let agent = office.add_agent("Ana", "claude", folder.path(), AgentStatus::Stopped);
    office.start_agent().handle(agent.id).expect("start");

    assert_eq!(
        office.resume_agent().can_wake_for_entry(agent.id, false),
        Err(ContinueRefusal::Reason(
            "the session is still running".to_owned()
        ))
    );
    assert_eq!(
        office.resume_agent().can_wake_for_entry(agent.id, true),
        Ok(())
    );
}

#[test]
fn a_cli_without_continue_support_is_refused_even_for_an_agent_going_to_sleep() {
    let office = Office::new();
    let (agent, _) = agent_after(&office, "generic", &ExitResult::Signal, AgentStatus::Asleep);

    assert_eq!(
        office.resume_agent().can_wake_for_entry(agent.id, true),
        Err(ContinueRefusal::Reason(NO_CONTINUE_REASON.to_owned()))
    );
}

const LOST_REASON: &str = "checked no longer stores session x for this folder";
const UNCHECKED_REASON: &str = "the folder could not be listed";
const REPLACED_NOTE: &str =
    "checked no longer stores the earlier session, so a new session started";

/// An agent of the checking program whose last session ended, in the status
/// that a resume (`wake` false) or a wake (`wake` true) starts from.
fn checking_agent(office: &Office, wake: bool) -> (Agent, Session) {
    let status = if wake {
        AgentStatus::Asleep
    } else {
        AgentStatus::Interrupted
    };
    agent_after(office, "checked", &ExitResult::Interrupted, status)
}

fn resume_or_wake(office: &Office, agent: &Agent, wake: bool) -> ResumeOutcome {
    let handler = office.resume_agent();
    if wake {
        handler.wake(agent.id)
    } else {
        handler.resume(agent.id)
    }
    .expect("started")
}

#[test]
fn a_resume_and_a_wake_continue_a_session_that_the_cli_still_stores() {
    for wake in [false, true] {
        let office = Office::new();
        let (agent, first) = checking_agent(&office, wake);

        let outcome = resume_or_wake(&office, &agent, wake);

        assert!(outcome.continued);
        assert_eq!(outcome.start.session.continued_from, Some(first.id));
        assert_eq!(office.presence.flags_seen().len(), 1);
        assert_eq!(office.terminals.started()[1].session_note, None);
    }
}

#[test]
fn a_resume_and_a_wake_start_a_new_session_with_a_note_when_the_cli_lost_the_old_one() {
    for wake in [false, true] {
        let office = Office::new();
        let (agent, first) = checking_agent(&office, wake);
        office.presence.lose_every_session(LOST_REASON);

        let outcome = resume_or_wake(&office, &agent, wake);

        assert!(!outcome.continued, "wake {wake}");
        assert_eq!(outcome.reason.as_deref(), Some(LOST_REASON));
        assert_eq!(outcome.start.session.continued_from, None);
        assert_ne!(outcome.start.session.id, first.id);
        let entry = last_entry(&office);
        assert_eq!(
            entry.action,
            if wake {
                AgentAction::Wake
            } else {
                AgentAction::Start
            }
        );
        assert_eq!(
            entry.detail.as_deref(),
            Some(format!("new session: {LOST_REASON}").as_str())
        );
        let started = office.terminals.started();
        assert_eq!(started.len(), 2);
        assert_eq!(started[1].session_note.as_deref(), Some(REPLACED_NOTE));
        assert!(!started[1].arguments.contains(&"--resume".to_owned()));
    }
}

#[test]
fn a_resume_and_a_wake_continue_with_a_note_when_the_check_could_not_judge() {
    for wake in [false, true] {
        let office = Office::new();
        let (agent, first) = checking_agent(&office, wake);
        office
            .presence
            .leave_every_session_unchecked(UNCHECKED_REASON);

        let outcome = resume_or_wake(&office, &agent, wake);

        assert!(outcome.continued);
        assert_eq!(outcome.start.session.continued_from, Some(first.id));
        assert_eq!(
            office.terminals.started()[1].session_note.as_deref(),
            Some(
                "the office could not check that checked still stores this session: \
                 the folder could not be listed"
            )
        );
    }
}

#[test]
fn a_command_that_chooses_its_own_session_starts_a_new_one_with_its_reason() {
    let office = Office::new();
    let (agent, _) = agent_after(
        &office,
        "chooser",
        &ExitResult::Interrupted,
        AgentStatus::Interrupted,
    );

    let outcome = office.resume_agent().resume(agent.id).expect("resume");

    assert!(!outcome.continued);
    assert_eq!(
        outcome.reason.as_deref(),
        Some(crate::test_support::FAKE_OWN_SESSION_REASON)
    );
}

#[test]
fn a_continue_only_wake_of_a_session_the_cli_lost_is_a_conflict_that_starts_nothing() {
    let office = Office::new();
    let (agent, _) = checking_agent(&office, true);
    office.presence.lose_every_session(LOST_REASON);

    let error = office
        .resume_agent()
        .wake_continue_only(agent.id, WAKE_DETAIL)
        .expect_err("conflict");

    assert_eq!(error, ApplicationError::Conflict(LOST_REASON.to_owned()));
    assert_eq!(office.terminals.started().len(), 1, "only the first start");
    let wakes = wake_entries(&office);
    assert_eq!(wakes.len(), 1);
    assert_eq!(
        wakes[0].detail.as_deref(),
        Some(format!("{WAKE_DETAIL}; not continued: {LOST_REASON}").as_str())
    );
}

/// An asleep agent that started in the folder of its project, which has
/// another folder since then (0097).
fn asleep_agent_of_a_moved_project(office: &Office) -> (Agent, std::path::PathBuf) {
    let old_folder = TempDir::new().expect("folder").keep();
    let new_folder = TempDir::new().expect("folder").keep();
    let project = agent_domain::entities::Project {
        folder: old_folder.clone(),
        ..crate::test_support::project_named("Site")
    };
    office.projects.insert(&project).expect("project");
    let agent = crate::test_support::agent_in_project("Ana", project.id);
    office.agents.insert(&agent).expect("agent");
    office.start_agent().handle(agent.id).expect("start");
    office
        .end_session()
        .handle(agent.id, &ExitResult::Signal)
        .expect("end");
    office
        .agents
        .update_status(agent.id, AgentStatus::Asleep)
        .expect("status");
    let is_kept = office
        .projects
        .set_folder(project.id, &old_folder, &new_folder)
        .expect("move");
    assert!(is_kept);
    (agent, new_folder)
}

#[test]
fn a_directive_wakes_an_agent_of_a_moved_project_in_a_new_session_in_the_new_folder() {
    let office = Office::new();
    let (agent, new_folder) = asleep_agent_of_a_moved_project(&office);

    let check = office.resume_agent().can_wake_for_entry(agent.id, false);
    let outcome = office
        .resume_agent()
        .wake_continue_only(agent.id, WAKE_DETAIL)
        .expect("wake");

    assert_eq!(check, Ok(()));
    assert!(!outcome.continued);
    assert_eq!(outcome.start.session.folder, Some(new_folder));
    let wakes = wake_entries(&office);
    assert_eq!(wakes.len(), 1);
    assert_eq!(
        wakes[0].detail.as_deref(),
        Some(
            format!(
                "{WAKE_DETAIL}; new session: Started with another command or folder; \
                 it cannot be continued."
            )
            .as_str()
        )
    );
}

#[test]
fn an_agent_with_another_own_folder_is_still_refused_for_a_directive() {
    let office = Office::new();
    let (agent, _) = agent_after(&office, "claude", &ExitResult::Signal, AgentStatus::Stopped);
    office.change_definition(
        agent.id,
        &agent_domain::entities::DefinitionChange {
            working_folder: Some(TempDir::new().expect("folder").keep()),
            ..agent_domain::entities::DefinitionChange::default()
        },
    );
    office
        .agents
        .update_status(agent.id, AgentStatus::Asleep)
        .expect("status");

    let check = office.resume_agent().can_wake_for_entry(agent.id, false);

    assert!(
        matches!(check, Err(ContinueRefusal::Reason(_))),
        "{check:?}"
    );
}
