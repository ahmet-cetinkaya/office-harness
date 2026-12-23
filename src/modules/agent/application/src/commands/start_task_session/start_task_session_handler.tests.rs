// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Mutex;

use agent_domain::enums::AgentStatus;
use agent_domain::value_objects::ExitResult;
use kernel::Timestamp;
use tempfile::TempDir;

use super::*;
use crate::commands::resume_agent::{ResumeAgentHandler, ResumeOutcome};
use crate::common::interfaces::{Presence, PresenceQuery, SessionPresence, TaskStore};
use crate::common::models::{AgentActionEntry, StatusRunResult};
use crate::test_support::{FAKE_NAME_LIMIT, FakeAdapters, Office};

const TASK_ID: &str = "T-1";
const TASK_NAME: &str = "Fix the login";
const LOST_REASON: &str = "Session not found";

/// Answers every presence check with `Present`, or with `Missing` after
/// `lose_every_session`, and keeps the ids it was asked about.
#[derive(Default)]
struct FakePresence {
    answer: Mutex<Option<Presence>>,
    checked: Mutex<Vec<String>>,
}

impl FakePresence {
    fn lose_every_session(&self) {
        *self.answer.lock().expect("answer") = Some(Presence::Missing(LOST_REASON.to_owned()));
    }

    fn leave_every_session_unchecked(&self) {
        *self.answer.lock().expect("answer") = Some(Presence::Unchecked(LOST_REASON.to_owned()));
    }

    fn checked(&self) -> Vec<String> {
        self.checked.lock().expect("checked").clone()
    }
}

impl SessionPresence for FakePresence {
    fn check(&self, query: &PresenceQuery<'_>) -> Presence {
        self.checked
            .lock()
            .expect("checked")
            .push(query.cli_session_id.to_owned());
        self.answer
            .lock()
            .expect("answer")
            .clone()
            .unwrap_or(Presence::Present)
    }
}

struct Setup {
    office: Office,
    presence: Arc<FakePresence>,
    sender: Agent,
    target: Agent,
}

impl Setup {
    /// A sender and a target whose command starts `program`; the target
    /// works in its first run.
    fn new(program: &str) -> Self {
        Self::on(Office::new(), program)
    }

    /// As `new`, on an office that the test set up first.
    fn on(office: Office, program: &str) -> Self {
        let sender = office.add_agent("Lead", "claude", &folder(), AgentStatus::Stopped);
        let target = office.add_agent("Ana", program, &folder(), AgentStatus::Stopped);
        office.start_agent().handle(target.id).expect("start");
        office
            .agents
            .update_status(target.id, AgentStatus::Working)
            .expect("status");
        Self {
            office,
            presence: Arc::default(),
            sender,
            target,
        }
    }

    fn handler(&self) -> StartTaskSessionHandler {
        let office = &self.office;
        StartTaskSessionHandler::new(TaskSessionServices {
            agents: office.agents.clone(),
            sessions: office.sessions.clone(),
            tasks: office.tasks.clone(),
            projects: office.projects.clone(),
            adapters: Arc::new(FakeAdapters),
            launcher: office.launcher_with(self.presence.clone()),
            ender: office.ender(),
            journal: office.journal(),
            clock: Office::clock(),
        })
    }

    fn request(&self) -> TaskSessionRequest<'static> {
        TaskSessionRequest {
            target: self.target.id,
            sender: self.sender.id,
            task_id: TASK_ID,
            task_name: TASK_NAME,
            delivery_id: TaskDeliveryId::generate(),
            run_had_no_input: false,
            retry_after: None,
        }
    }

    fn open(&self, request: &TaskSessionRequest<'_>) -> OpenedTaskSession {
        match self.handler().handle(request).expect("open") {
            TaskSessionOpening::Opened(opened) => *opened,
            TaskSessionOpening::StartFailed(reason) => panic!("start failed: {reason}"),
        }
    }

    fn mark_submitted(&self, task_session: &TaskSession) {
        let mut submitted = task_session.clone();
        submitted.submitted_at = Some(Timestamp::from_unix_millis(1));
        self.office
            .tasks
            .update_task_session(&submitted)
            .expect("submitted");
    }

    /// The run that `continues` starts once the target's run ended and the
    /// target is in `status`.
    fn after_end(
        &self,
        status: AgentStatus,
        continues: impl FnOnce(&ResumeAgentHandler) -> Result<ResumeOutcome, ApplicationError>,
    ) -> ResumeOutcome {
        self.office
            .end_session()
            .handle(self.target.id, &ExitResult::Interrupted)
            .expect("end");
        self.office
            .agents
            .update_status(self.target.id, status)
            .expect("status");
        continues(&self.office.resume_agent()).expect("continue")
    }

    fn end_run(&self) {
        self.office
            .end_session()
            .handle(self.target.id, &ExitResult::Code(0))
            .expect("end");
        self.office
            .agents
            .update_status(self.target.id, AgentStatus::Exited)
            .expect("status");
    }

    fn task_session(&self, id: TaskSessionId) -> TaskSession {
        self.office
            .tasks
            .find_task_session(id)
            .expect("find")
            .expect("stored")
    }

    fn entries_of(&self, action: AgentAction) -> Vec<AgentActionEntry> {
        self.office
            .recorder
            .entries()
            .into_iter()
            .filter(|entry| entry.action == action)
            .collect()
    }

    fn started_arguments(&self) -> Vec<Vec<String>> {
        self.office
            .terminals
            .started()
            .into_iter()
            .map(|start| start.arguments)
            .collect()
    }
}

fn folder() -> std::path::PathBuf {
    TempDir::new().expect("folder").keep()
}

fn expected_name(limit: Option<usize>) -> String {
    SessionName::form(None, TASK_NAME, TASK_ID, limit)
        .as_str()
        .to_owned()
}

fn detail_of(entry: &AgentActionEntry) -> &str {
    entry.detail.as_deref().unwrap_or_default()
}

#[test]
fn a_task_for_a_working_agent_starts_a_named_task_run_and_records_it_for_both() {
    let setup = Setup::new("named");

    let opened = setup.open(&setup.request());

    assert_eq!(opened.opened_in, OpenedIn::NewRun);
    let name = expected_name(Some(FAKE_NAME_LIMIT));
    assert_eq!(opened.task_session.session_name, name);
    assert!(opened.task_session.name_in_cli);
    assert_eq!(opened.run.task_session_id, Some(opened.task_session.id));
    let task_run = setup.office.terminals.started().pop().expect("task run");
    assert!(task_run.arguments.ends_with(&["--name".to_owned(), name]));
    assert_eq!(task_run.typed_input, None);
    let entries = setup.entries_of(AgentAction::TaskSessionOpened);
    let recorded_for: Vec<AgentId> = entries.iter().map(|entry| entry.agent_id).collect();
    assert_eq!(recorded_for, vec![setup.sender.id, setup.target.id]);
    assert!(detail_of(&entries[0]).contains(TASK_ID));
    assert!(detail_of(&entries[0]).contains(IN_NEW_RUN));
    assert!(!detail_of(&entries[0]).contains("retry"));
}

#[test]
fn a_run_without_input_of_an_office_only_cli_holds_the_task_session() {
    let setup = Setup::new("claude");
    let request = TaskSessionRequest {
        run_had_no_input: true,
        ..setup.request()
    };

    let opened = setup.open(&request);

    assert_eq!(opened.opened_in, OpenedIn::RunsOwnSession);
    assert_eq!(setup.office.terminals.started().len(), 1);
    assert_eq!(opened.task_session.session_name, expected_name(None));
    assert!(!opened.task_session.name_in_cli);
    let run = setup
        .office
        .sessions
        .latest_for_agent(setup.target.id)
        .expect("latest")
        .expect("run");
    assert_eq!(run.task_session_id, Some(opened.task_session.id));
    assert_eq!(opened.task_session.cli_session_id, run.cli_session_id);
    let entries = setup.entries_of(AgentAction::TaskSessionOpened);
    assert!(detail_of(&entries[0]).contains(IN_RUNS_OWN_SESSION));
}

#[test]
fn a_run_without_input_of_a_cli_that_takes_the_name_starts_again_with_its_own_id() {
    let setup = Setup::new("named");
    let first = setup
        .office
        .sessions
        .latest_for_agent(setup.target.id)
        .expect("latest")
        .expect("run");
    let own_id = first.cli_session_id.clone().expect("own id");
    let request = TaskSessionRequest {
        run_had_no_input: true,
        ..setup.request()
    };

    let opened = setup.open(&request);

    assert_eq!(opened.opened_in, OpenedIn::NewRun);
    assert_eq!(opened.run.cli_session_id.as_deref(), Some(own_id.as_str()));
    assert_eq!(setup.office.terminals.stopped().len(), 1);
    let earlier = setup
        .office
        .sessions
        .find(first.id)
        .expect("find")
        .expect("stored");
    assert_eq!(earlier.task_session_id, Some(opened.task_session.id));
}

#[test]
fn a_resumed_run_without_input_never_holds_a_new_task() {
    let setup = Setup::new("claude");
    let resumed = setup.after_end(AgentStatus::Interrupted, |agents| {
        agents.resume(setup.target.id)
    });

    assert_a_continued_run_gets_a_task_run(&setup, &resumed);
}

#[test]
fn a_woken_run_without_input_never_holds_a_new_task() {
    let setup = Setup::new("claude");
    let woken = setup.after_end(AgentStatus::Asleep, |agents| agents.wake(setup.target.id));

    assert_a_continued_run_gets_a_task_run(&setup, &woken);
}

/// FR-002 as amended: a run that a continue, a resume, or a wake continued
/// holds the earlier history, so a task with no input gets a task run.
fn assert_a_continued_run_gets_a_task_run(setup: &Setup, continued: &ResumeOutcome) {
    assert!(continued.start.session.continued_from.is_some());
    setup
        .office
        .agents
        .update_status(setup.target.id, AgentStatus::Working)
        .expect("status");
    let request = TaskSessionRequest {
        run_had_no_input: true,
        ..setup.request()
    };

    let opened = setup.open(&request);

    assert_eq!(opened.opened_in, OpenedIn::NewRun);
    assert_eq!(opened.run.continued_from, None);
    let continued_run = setup
        .office
        .sessions
        .find(continued.start.session.id)
        .expect("find")
        .expect("stored");
    assert_eq!(continued_run.task_session_id, None);
}

#[test]
fn a_run_without_input_whose_cli_session_id_is_unknown_gets_a_task_run() {
    let setup = Setup::new("untracked");
    let request = TaskSessionRequest {
        run_had_no_input: true,
        ..setup.request()
    };

    let opened = setup.open(&request);

    assert_eq!(opened.opened_in, OpenedIn::NewRun);
    assert_eq!(setup.office.terminals.started().len(), 2);
}

#[test]
fn a_task_session_of_a_cli_that_cannot_continue_is_never_reopenable() {
    let setup = Setup::new("generic");

    let opened = setup.open(&setup.request());

    assert!(!setup.task_session(opened.task_session.id).can_reopen);
}

#[test]
fn a_reopen_that_cannot_start_answers_start_failed_and_keeps_the_task_session() {
    let setup = Setup::new("named");
    let first = setup.open(&setup.request());
    setup.mark_submitted(&first.task_session);
    setup.end_run();
    setup.office.terminals.make_unstartable("named");

    let opening = setup.handler().handle(&setup.request()).expect("handle");

    assert!(matches!(opening, TaskSessionOpening::StartFailed(_)));
    assert!(setup.task_session(first.task_session.id).can_reopen);
    assert_eq!(
        setup.entries_of(AgentAction::TaskSessionReopened),
        Vec::<AgentActionEntry>::new()
    );
}

#[test]
fn the_retry_after_a_failed_reopen_continues_the_run_that_started() {
    let setup = Setup::new("named");
    let first = setup.open(&setup.request());
    setup.mark_submitted(&first.task_session);
    setup.end_run();
    let cli_session_id = first.run.cli_session_id.clone().expect("cli id");
    setup.office.terminals.make_unstartable("named");
    setup.handler().handle(&setup.request()).expect("handle");
    setup.office.terminals.make_startable("named");
    let retry = TaskSessionRequest {
        retry_after: Some("the program was not found"),
        ..setup.request()
    };

    let reopened = setup.open(&retry);

    assert_eq!(reopened.opened_in, OpenedIn::Reopened);
    assert_eq!(reopened.task_session.id, first.task_session.id);
    assert!(setup.task_session(first.task_session.id).can_reopen);
    let continued = setup.started_arguments().pop().expect("continue");
    assert!(continued.ends_with(&["--resume".to_owned(), cli_session_id]));
}

#[test]
fn a_submitted_task_session_whose_run_ended_is_reopened_after_the_presence_check() {
    let setup = Setup::new("named");
    let first = setup.open(&setup.request());
    setup.mark_submitted(&first.task_session);
    setup.end_run();
    let cli_session_id = first.run.cli_session_id.clone().expect("cli id");

    let reopened = setup.open(&setup.request());

    assert_eq!(reopened.opened_in, OpenedIn::Reopened);
    assert_eq!(reopened.task_session.id, first.task_session.id);
    assert_eq!(reopened.run.task_session_id, Some(first.task_session.id));
    assert_eq!(setup.presence.checked(), vec![cli_session_id.clone()]);
    let continued = setup.started_arguments().pop().expect("continue");
    assert!(continued.ends_with(&["--resume".to_owned(), cli_session_id]));
    let entries = setup.entries_of(AgentAction::TaskSessionReopened);
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].failure, None);
}

#[test]
fn a_task_session_of_an_archived_agent_is_not_reopened_and_stays_reopenable() {
    let setup = Setup::new("named");
    let first = setup.open(&setup.request());
    setup.mark_submitted(&first.task_session);
    setup.end_run();
    setup.office.agents.archive(setup.target.id);
    let starts_before = setup.started_arguments().len();
    let reopen_entries_before = setup.entries_of(AgentAction::TaskSessionReopened).len();

    let refused = setup.handler().handle(&setup.request());

    assert!(
        matches!(refused, Err(ApplicationError::Archived(_))),
        "{refused:?}"
    );
    assert_eq!(setup.started_arguments().len(), starts_before);
    assert_eq!(
        setup.entries_of(AgentAction::TaskSessionReopened).len(),
        reopen_entries_before
    );
    assert!(setup.task_session(first.task_session.id).can_reopen);
}

#[test]
fn a_task_session_that_the_cli_lost_cannot_be_reopened_and_a_new_one_opens() {
    let setup = Setup::new("named");
    let first = setup.open(&setup.request());
    setup.mark_submitted(&first.task_session);
    setup.end_run();
    setup.presence.lose_every_session();

    let opened = setup.open(&setup.request());

    assert_eq!(opened.opened_in, OpenedIn::NewRun);
    assert_ne!(opened.task_session.id, first.task_session.id);
    assert!(!setup.task_session(first.task_session.id).can_reopen);
    assert!(
        setup
            .started_arguments()
            .iter()
            .all(|arguments| !arguments.contains(&"--resume".to_owned()))
    );
    let entries = setup.entries_of(AgentAction::TaskSessionReopened);
    let recorded_for: Vec<AgentId> = entries.iter().map(|entry| entry.agent_id).collect();
    assert_eq!(recorded_for, vec![setup.sender.id, setup.target.id]);
    assert_eq!(entries[0].failure.as_deref(), Some(LOST_REASON));
    assert!(detail_of(&entries[0]).contains("cannot be reopened"));
}

#[test]
fn a_task_session_that_the_cli_could_not_check_cannot_be_reopened_either() {
    let setup = Setup::new("named");
    let first = setup.open(&setup.request());
    setup.mark_submitted(&first.task_session);
    setup.end_run();
    setup.presence.leave_every_session_unchecked();

    let opened = setup.open(&setup.request());

    assert_eq!(opened.opened_in, OpenedIn::NewRun);
    assert!(!setup.task_session(first.task_session.id).can_reopen);
    let entries = setup.entries_of(AgentAction::TaskSessionReopened);
    assert_eq!(entries[0].failure.as_deref(), Some(LOST_REASON));
    assert!(detail_of(&entries[0]).contains("cannot be reopened"));
}

#[test]
fn a_task_session_of_a_cli_that_fell_back_to_a_general_command_cannot_be_reopened() {
    let setup = Setup::new("versioned");
    let first = setup.open(&setup.request());
    setup.mark_submitted(&first.task_session);
    setup.end_run();
    setup
        .office
        .status_commands
        .answer_version_with(StatusRunResult::Ended {
            exit_code: Some(0),
            output: "1.6.0".to_owned(),
        });

    let opened = setup.open(&setup.request());

    assert_eq!(opened.opened_in, OpenedIn::NewRun);
    assert!(!setup.task_session(first.task_session.id).can_reopen);
    let entries = setup.entries_of(AgentAction::TaskSessionReopened);
    assert!(detail_of(&entries[0]).contains("cannot be reopened"));
    assert_eq!(
        entries[0].failure.as_deref(),
        Some("versioned 1.6.0 is older than 1.6.1, so it runs as a general command")
    );
    let started = setup.started_arguments().pop().expect("a start");
    assert!(!started.contains(&"--session-id".to_owned()));
}

#[test]
fn a_task_session_never_submitted_gets_a_new_run_in_its_row() {
    let setup = Setup::new("named");
    let first = setup.open(&setup.request());
    setup.end_run();

    let opened = setup.open(&setup.request());

    assert_eq!(opened.opened_in, OpenedIn::NewRun);
    assert_eq!(opened.task_session.id, first.task_session.id);
    assert_eq!(setup.presence.checked(), Vec::<String>::new());
    assert!(setup.task_session(first.task_session.id).can_reopen);
}

#[test]
fn a_reused_task_session_keeps_its_new_name_in_the_store() {
    let setup = Setup::new("named");
    let first = setup.open(&setup.request());
    setup.end_run();
    let renamed = TaskSessionRequest {
        task_name: "fix the login form",
        ..setup.request()
    };

    let opened = setup.open(&renamed);

    assert_eq!(opened.task_session.id, first.task_session.id);
    assert_ne!(
        opened.task_session.session_name,
        first.task_session.session_name
    );
    assert_eq!(
        setup.task_session(first.task_session.id).session_name,
        opened.task_session.session_name
    );
}

#[test]
fn a_task_session_never_submitted_in_a_run_that_still_runs_gets_a_new_run() {
    let setup = Setup::new("claude");
    let request = TaskSessionRequest {
        run_had_no_input: true,
        ..setup.request()
    };
    let first = setup.open(&request);

    let again = setup.open(&request);

    assert_eq!(again.opened_in, OpenedIn::NewRun);
    assert_eq!(again.task_session.id, first.task_session.id);
    assert_ne!(again.run.id, first.run.id);
}

#[test]
fn the_current_run_that_holds_the_task_session_is_used_as_it_is() {
    let setup = Setup::new("named");
    let first = setup.open(&setup.request());
    setup.mark_submitted(&first.task_session);
    setup
        .office
        .agents
        .update_status(setup.target.id, AgentStatus::Working)
        .expect("status");
    let starts = setup.office.terminals.started().len();
    let entries = setup.office.recorder.entries().len();

    let again = setup.open(&setup.request());

    assert_eq!(again.opened_in, OpenedIn::CurrentRun);
    assert_eq!(again.run.id, first.run.id);
    assert_eq!(setup.office.terminals.started().len(), starts);
    assert_eq!(setup.office.recorder.entries().len(), entries);
}

/// A follow-up for the task of the current run goes into that run even when
/// the CLI could not reopen the task session later (FR-005).
fn assert_a_follow_up_uses_the_current_run(setup: &Setup, first: &OpenedTaskSession) {
    setup
        .office
        .agents
        .update_status(setup.target.id, AgentStatus::Working)
        .expect("status");
    let starts = setup.office.terminals.started().len();
    let request = TaskSessionRequest {
        task_id: "t-1",
        ..setup.request()
    };

    let again = setup.open(&request);

    assert_eq!(again.opened_in, OpenedIn::CurrentRun);
    assert_eq!(again.run.id, first.run.id);
    assert_eq!(again.task_session.id, first.task_session.id);
    assert_eq!(setup.office.terminals.started().len(), starts);
}

#[test]
fn a_follow_up_for_a_cli_that_cannot_reopen_goes_into_the_current_run() {
    let setup = Setup::new("generic");
    let first = setup.open(&setup.request());
    setup.mark_submitted(&first.task_session);
    assert!(!setup.task_session(first.task_session.id).can_reopen);

    assert_a_follow_up_uses_the_current_run(&setup, &first);
}

#[test]
fn a_follow_up_after_the_cli_session_id_was_lost_goes_into_the_current_run() {
    let setup = Setup::new("named");
    let first = setup.open(&setup.request());
    setup.mark_submitted(&first.task_session);
    let mut lost = setup.task_session(first.task_session.id);
    lost.can_reopen = false;
    setup
        .office
        .tasks
        .update_task_session(&lost)
        .expect("update");

    assert_a_follow_up_uses_the_current_run(&setup, &first);
}

#[test]
fn the_second_task_run_says_retry_and_that_no_command_was_typed() {
    let setup = Setup::new("named");
    let request = TaskSessionRequest {
        retry_after: Some("the program was not found"),
        ..setup.request()
    };

    setup.open(&request);

    let entries = setup.entries_of(AgentAction::TaskSessionOpened);
    assert_eq!(entries.len(), 2);
    for entry in entries {
        let detail = detail_of(&entry);
        assert!(detail.contains("retry after a failed start: the program was not found"));
        assert!(detail.contains(NO_COMMAND_TYPED));
    }
}

#[test]
fn a_task_run_that_cannot_start_answers_start_failed_and_records_the_failure_for_both() {
    let setup = Setup::new("named");
    setup.office.terminals.make_unstartable("named");

    let opening = setup.handler().handle(&setup.request()).expect("handle");

    let TaskSessionOpening::StartFailed(reason) = opening else {
        panic!("the start did not fail: {opening:?}");
    };
    let entries = setup.entries_of(AgentAction::TaskSessionOpened);
    let agents: Vec<AgentId> = entries.iter().map(|entry| entry.agent_id).collect();
    assert_eq!(agents, [setup.sender.id, setup.target.id]);
    for entry in &entries {
        assert_eq!(entry.failure.as_deref(), Some(reason.as_str()));
        assert!(detail_of(entry).starts_with("task T-1: the run for the task did not start"));
        assert!(detail_of(entry).contains(NO_COMMAND_TYPED));
    }
}

#[test]
fn a_reopen_on_the_retry_says_retry_in_both_records() {
    let setup = Setup::new("named");
    let first = setup.open(&setup.request());
    setup.mark_submitted(&first.task_session);
    setup.end_run();
    let request = TaskSessionRequest {
        retry_after: Some("the program was not found"),
        ..setup.request()
    };

    let reopened = setup.open(&request);

    assert_eq!(reopened.opened_in, OpenedIn::Reopened);
    let entries = setup.entries_of(AgentAction::TaskSessionReopened);
    assert_eq!(entries.len(), 2);
    for entry in &entries {
        assert!(detail_of(entry).contains("retry after a failed start: the program was not found"));
        assert!(detail_of(entry).contains(NO_COMMAND_TYPED));
    }
}

fn naming_entries(setup: &Setup) -> Vec<(AgentAction, AgentId, String)> {
    setup
        .office
        .recorder
        .entries()
        .into_iter()
        .filter(|entry| {
            matches!(
                entry.action,
                AgentAction::TaskSessionNamed | AgentAction::TaskNameInOffice
            )
        })
        .map(|entry| {
            let detail = detail_of(&entry).to_owned();
            (entry.action, entry.agent_id, detail)
        })
        .collect()
}

#[test]
fn a_task_run_named_at_the_start_records_the_name_for_the_target_only() {
    let setup = Setup::new("named");

    let opened = setup.open(&setup.request());

    let entries = naming_entries(&setup);
    assert_eq!(entries.len(), 1);
    let (action, agent_id, detail) = &entries[0];
    assert_eq!(*action, AgentAction::TaskSessionNamed);
    assert_eq!(*agent_id, setup.target.id);
    assert!(detail.contains(NAMED_AT_START));
    assert_eq!(opened.name_step, NameStep::None);
}

#[test]
fn a_version_without_the_name_option_keeps_the_name_in_the_office() {
    let setup = Setup::new("named");
    setup.office.terminals.take_no_name_option("named");

    let opened = setup.open(&setup.request());

    assert!(!opened.task_session.name_in_cli);
    let entries = naming_entries(&setup);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].0, AgentAction::TaskNameInOffice);
    assert!(entries[0].2.contains(NO_NAME_OPTION));
}

#[test]
fn a_cli_without_session_names_keeps_the_name_in_the_office_once() {
    for run_had_no_input in [false, true] {
        let setup = Setup::new("claude");
        let request = TaskSessionRequest {
            run_had_no_input,
            ..setup.request()
        };

        setup.open(&request);

        let entries = naming_entries(&setup);
        assert_eq!(entries.len(), 1, "run had no input: {run_had_no_input}");
        assert_eq!(entries[0].0, AgentAction::TaskNameInOffice);
        assert!(entries[0].2.contains(NO_SESSION_NAMES));
    }
}

#[test]
fn a_task_run_of_a_cli_that_checks_the_name_records_nothing_until_the_check() {
    let setup = Setup::new("checked");

    let opened = setup.open(&setup.request());

    let name = expected_name(Some(FAKE_NAME_LIMIT));
    let task_run = setup.office.terminals.started().pop().expect("task run");
    assert!(task_run.arguments.ends_with(&["--name".to_owned(), name]));
    assert!(!opened.task_session.name_in_cli);
    assert_eq!(naming_entries(&setup), Vec::new());
    let NameStep::StoredSession(place) = &opened.name_step else {
        panic!("the place to check: {:?}", opened.name_step);
    };
    assert_eq!(place.flags, Vec::<String>::new());
    assert_eq!(
        opened.task_session.cli_session_id,
        opened.run.cli_session_id
    );
}

#[test]
fn a_cli_that_checks_the_name_but_took_none_keeps_it_in_the_office() {
    let setup = Setup::new("checked");
    setup.office.terminals.take_no_name_option("checked");

    let opened = setup.open(&setup.request());

    assert!(!opened.task_session.name_in_cli);
    assert_eq!(opened.name_step, NameStep::None);
    let entries = naming_entries(&setup);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].0, AgentAction::TaskNameInOffice);
    assert!(entries[0].2.contains(NO_NAME_OPTION));
}

#[test]
fn a_run_without_input_of_a_cli_that_checks_the_name_starts_again_with_its_own_id() {
    let setup = Setup::new("checked");
    let first = setup
        .office
        .sessions
        .latest_for_agent(setup.target.id)
        .expect("latest")
        .expect("run");
    let own_id = first.cli_session_id.clone().expect("own id");
    let request = TaskSessionRequest {
        run_had_no_input: true,
        ..setup.request()
    };

    let opened = setup.open(&request);

    assert_eq!(opened.run.cli_session_id.as_deref(), Some(own_id.as_str()));
    let task_run = setup.office.terminals.started().pop().expect("task run");
    assert!(task_run.arguments.contains(&own_id));
    assert_eq!(setup.office.terminals.stopped().len(), 1);
}

#[test]
fn a_task_run_of_a_cli_that_fell_back_to_a_general_command_is_general_in_every_record() {
    let setup = Setup::new("versioned");
    setup
        .office
        .status_commands
        .answer_version_with(StatusRunResult::Ended {
            exit_code: Some(0),
            output: "1.6.0".to_owned(),
        });

    let opened = setup.open(&setup.request());

    assert!(!opened.task_session.can_reopen);
    assert!(!opened.task_session.name_in_cli);
    assert_eq!(opened.task_session.cli_session_id, None);
    assert_eq!(opened.name_step, NameStep::None);
    let entries = naming_entries(&setup);
    assert_eq!(entries.len(), 1);
    // The record gives the reason of the fallback, not a claim that the CLI
    // has no session names.
    assert!(
        entries[0].2.contains("name kept in the office: "),
        "{entries:?}"
    );
    assert!(!entries[0].2.contains(NO_SESSION_NAMES), "{entries:?}");
}

#[test]
fn a_submitted_task_session_of_a_cli_that_checks_is_checked_once_on_a_reopen() {
    let setup = Setup::new("checked");
    let first = setup.open(&setup.request());
    setup.mark_submitted(&first.task_session);
    setup.end_run();
    setup.presence.lose_every_session();

    let opened = setup.open(&setup.request());

    assert_eq!(opened.opened_in, OpenedIn::NewRun);
    assert!(!setup.task_session(first.task_session.id).can_reopen);
    assert_eq!(setup.presence.checked().len(), 1);
}

#[test]
fn a_reopen_records_no_new_name() {
    let setup = Setup::new("named");
    let first = setup.open(&setup.request());
    setup.mark_submitted(&first.task_session);
    setup.end_run();
    let named_before = naming_entries(&setup).len();

    setup.open(&setup.request());

    assert_eq!(naming_entries(&setup).len(), named_before);
}

#[test]
fn a_run_holds_the_cli_only_while_it_runs_and_has_not_ended() {
    let setup = Setup::new("claude");
    let agent = setup
        .office
        .agents
        .find(setup.target.id)
        .expect("find")
        .expect("agent");
    let mut run = setup
        .office
        .sessions
        .latest_for_agent(setup.target.id)
        .expect("latest")
        .expect("run");
    assert!(is_current_run(&agent, &run));

    let mut stopped = agent.clone();
    stopped.status = AgentStatus::Stopped;
    assert!(!is_current_run(&stopped, &run));

    run.ended_at = Some(Timestamp::from_unix_millis(1));
    assert!(!is_current_run(&agent, &run));
}
