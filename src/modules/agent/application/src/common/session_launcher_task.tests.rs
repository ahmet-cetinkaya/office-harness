// SPDX-License-Identifier: AGPL-3.0-or-later

//! The launch of a task run (0052 D2, D3, D5, D7): the session name is one
//! argument where the CLI takes it, nothing is typed at the first output,
//! and the run points to its task session.

use agent_domain::entities::{AdditionsRecord, Agent, Session};
use agent_domain::enums::AgentStatus;
use agent_domain::value_objects::{
    EnvEntry, ExitResult, OfficeAdditions, SessionName, TaskSessionId,
};
use kernel::Timestamp;

use super::agent_with;
use crate::common::interfaces::{AdditionsStore, AgentStore, SessionStore};
use crate::common::models::TrackedSession;
use crate::common::session_launcher::{LaunchKind, SessionLauncher, StartOutcome};
use crate::test_support::Office;

const STARTUP_PROMPT: &str = "read the board first";
/// Words a shell or the CLI would read as more than a name (SC-007).
const HOSTILE_TASK: &str = "web/\"fix\" --resume x; rm -rf ~";
const HOSTILE_NAME: &str = "web/\"fix\" --resume x; rm -rf ~ T-1";
const GEMINI_SETTINGS_VARIABLES: [&str; 2] = [
    "GEMINI_CLI_SYSTEM_SETTINGS_PATH",
    "GEMINI_CLI_SYSTEM_DEFAULTS_PATH",
];

fn with_additions(office: &Office, agent: &Agent, variables: &[(&str, &str)]) {
    let env = variables
        .iter()
        .map(|(name, value)| EnvEntry::parse(name, Some(value)).expect("entry"))
        .collect();
    let additions =
        OfficeAdditions::new(Vec::new(), env, Some(STARTUP_PROMPT.to_owned())).expect("additions");
    office
        .additions
        .save(
            agent.id,
            &AdditionsRecord {
                additions,
                updated_at: Timestamp::from_unix_millis(0),
            },
        )
        .expect("save");
}

fn start_task_run(
    office: &Office,
    agent: &mut Agent,
    task_session_id: TaskSessionId,
    cli_session_id: Option<&str>,
) -> StartOutcome {
    start_named_task_run(
        &office.launcher(),
        agent,
        task_session_id,
        cli_session_id,
        HOSTILE_TASK,
    )
}

fn start_named_task_run(
    launcher: &SessionLauncher,
    agent: &mut Agent,
    task_session_id: TaskSessionId,
    cli_session_id: Option<&str>,
    task_name: &str,
) -> StartOutcome {
    let session_name = SessionName::form(None, task_name, "T-1", None);
    launcher
        .launch(
            agent,
            &LaunchKind::TaskSession {
                task_session_id,
                session_name: &session_name,
                cli_session_id,
            },
        )
        .expect("launch")
}

/// Ends the run as a CLI exit and continues its CLI session.
fn continue_after_exit(office: &Office, agent: &mut Agent, run: &Session) -> StartOutcome {
    office
        .end_session()
        .handle(agent.id, &ExitResult::Code(0))
        .expect("end");
    office
        .agents
        .update_status(agent.id, AgentStatus::Exited)
        .expect("status");
    *agent = office.agents.find(agent.id).expect("find").expect("agent");
    office
        .launcher()
        .launch(
            agent,
            &LaunchKind::Continue {
                from: run,
                cli_session_id: run.cli_session_id.as_deref().expect("id"),
            },
        )
        .expect("continue")
}

fn name_arguments(arguments: &[String]) -> Vec<&str> {
    arguments
        .windows(2)
        .filter(|pair| pair[0] == "--name")
        .map(|pair| pair[1].as_str())
        .collect()
}

#[test]
fn a_task_run_passes_the_name_as_one_argument_types_nothing_and_holds_its_task_session() {
    let office = Office::new();
    let mut agent = agent_with(&office, "named", AgentStatus::Stopped);
    with_additions(&office, &agent, &[]);
    let task_session_id = TaskSessionId::generate();

    let outcome = start_task_run(&office, &mut agent, task_session_id, None);

    let started = office.terminals.started();
    assert_eq!(name_arguments(&started[0].arguments), vec![HOSTILE_NAME]);
    assert_eq!(started[0].typed_input, None);
    assert!(outcome.named_at_start);
    assert_eq!(outcome.session.task_session_id, Some(task_session_id));
    assert_eq!(
        outcome.session.additions_snapshot.startup_prompt(),
        Some(STARTUP_PROMPT)
    );
    assert!(office.terminals.prepared()[0].wants_name_option);
}

#[test]
fn a_new_task_still_types_the_startup_prompt_and_holds_no_task_session() {
    let office = Office::new();
    let agent = agent_with(&office, "named", AgentStatus::Stopped);
    with_additions(&office, &agent, &[]);

    let outcome = office.start_agent().handle(agent.id).expect("start");

    let started = office.terminals.started();
    assert_eq!(started[0].typed_input.as_deref(), Some(STARTUP_PROMPT));
    assert_eq!(name_arguments(&started[0].arguments), Vec::<&str>::new());
    assert_eq!(outcome.session.task_session_id, None);
    assert!(!office.terminals.prepared()[0].wants_name_option);
}

#[test]
fn a_cli_version_without_the_name_option_launches_the_task_run_without_it() {
    let office = Office::new();
    let mut agent = agent_with(&office, "named", AgentStatus::Stopped);
    office.terminals.take_no_name_option("named");

    let outcome = start_task_run(&office, &mut agent, TaskSessionId::generate(), None);

    assert_eq!(
        name_arguments(&office.terminals.started()[0].arguments),
        Vec::<&str>::new()
    );
    assert!(!outcome.named_at_start);
}

#[test]
fn a_cli_that_shows_no_name_launches_the_task_run_without_asking_for_the_option() {
    let office = Office::new();
    let mut agent = agent_with(&office, "plain", AgentStatus::Stopped);

    let outcome = start_task_run(&office, &mut agent, TaskSessionId::generate(), None);

    assert!(!office.terminals.prepared()[0].wants_name_option);
    assert_eq!(
        name_arguments(&office.terminals.started()[0].arguments),
        Vec::<&str>::new()
    );
    assert!(!outcome.named_at_start);
}

#[test]
fn a_task_run_that_starts_a_run_again_keeps_its_cli_session_id() {
    let office = Office::new();
    let mut agent = agent_with(&office, "named", AgentStatus::Stopped);

    let outcome = start_task_run(
        &office,
        &mut agent,
        TaskSessionId::generate(),
        Some("kept-id"),
    );

    assert_eq!(outcome.session.cli_session_id.as_deref(), Some("kept-id"));
    let arguments = &office.terminals.started()[0].arguments;
    assert!(
        arguments
            .windows(2)
            .any(|pair| pair == ["--session-id", "kept-id"])
    );
}

#[test]
fn a_continue_of_a_task_session_run_points_to_the_same_task_session() {
    let office = Office::new();
    let mut agent = agent_with(&office, "named", AgentStatus::Stopped);
    let task_session_id = TaskSessionId::generate();
    let first = start_task_run(&office, &mut agent, task_session_id, None);

    let continued = continue_after_exit(&office, &mut agent, &first.session);

    assert_eq!(continued.session.task_session_id, Some(task_session_id));
    assert!(!continued.named_at_start);
}

#[test]
fn the_additions_of_a_task_run_and_a_continue_hold_no_gemini_settings_variable_of_the_office() {
    let office = Office::new();
    let mut agent = agent_with(&office, "gemini", AgentStatus::Stopped);
    let first = start_task_run(&office, &mut agent, TaskSessionId::generate(), None);
    continue_after_exit(&office, &mut agent, &first.session);

    for prepared in office.terminals.prepared() {
        let names: Vec<&str> = prepared
            .environment_additions
            .iter()
            .map(|(name, _)| name.as_str())
            .collect();
        for variable in GEMINI_SETTINGS_VARIABLES {
            assert!(!names.contains(&variable), "{variable} in {names:?}");
        }
    }
}

#[test]
fn the_persons_own_gemini_settings_additions_reach_a_task_run_and_a_continue_unchanged() {
    let office = Office::new();
    let mut agent = agent_with(&office, "gemini", AgentStatus::Stopped);
    let own = [
        (GEMINI_SETTINGS_VARIABLES[0], "/etc/admin/settings.json"),
        (GEMINI_SETTINGS_VARIABLES[1], "/etc/admin/defaults.json"),
    ];
    with_additions(&office, &agent, &own);
    let first = start_task_run(&office, &mut agent, TaskSessionId::generate(), None);
    continue_after_exit(&office, &mut agent, &first.session);

    let expected: Vec<(String, String)> = own
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect();
    for prepared in office.terminals.prepared() {
        assert_eq!(prepared.environment_additions, expected);
    }
}

#[test]
fn a_batch_script_that_cannot_take_the_name_launches_the_task_run_without_it() {
    let office = Office::new();
    let mut agent = agent_with(&office, "named", AgentStatus::Stopped);
    office.terminals.make_batch_script("named");

    let outcome = start_named_task_run(
        &office.launcher(),
        &mut agent,
        TaskSessionId::generate(),
        None,
        "fix 100% of it",
    );

    assert_eq!(outcome.failure, None);
    assert_eq!(
        name_arguments(&office.terminals.started()[0].arguments),
        Vec::<&str>::new()
    );
    assert!(!outcome.named_at_start);
}

#[test]
fn the_tracking_of_a_task_run_starts_only_after_the_submit() {
    let office = Office::new();
    let mut agent = agent_with(&office, "tracked", AgentStatus::Stopped);
    let launcher = office.launcher();
    let outcome = start_named_task_run(
        &launcher,
        &mut agent,
        TaskSessionId::generate(),
        None,
        "fix login",
    );
    let stored = |office: &Office| {
        office
            .sessions
            .latest_for_agent(agent.id)
            .expect("read")
            .expect("run")
            .cli_session_id
    };
    assert_eq!(stored(&office), None);

    let (found_sender, found) = std::sync::mpsc::channel();
    let followed = launcher.follow_after_submit(
        agent.id,
        outcome.session.id,
        Box::new(move |tracked| found_sender.send(tracked).expect("send")),
    );

    assert!(followed);
    assert_eq!(
        found.recv().expect("tracked"),
        TrackedSession::Found("tracked-id".to_owned())
    );
    assert_eq!(stored(&office).as_deref(), Some("tracked-id"));
    assert!(!launcher.follow_after_submit(agent.id, outcome.session.id, Box::new(|_| {})));
}

fn stored_cli_session_id(office: &Office, run: &Session) -> Option<String> {
    office
        .sessions
        .find(run.id)
        .expect("read")
        .expect("run")
        .cli_session_id
}

#[test]
fn the_tracking_of_a_run_without_a_task_starts_at_its_first_line() {
    let office = Office::new();
    let mut agent = agent_with(&office, "tracked-at-submit", AgentStatus::Stopped);
    let launcher = office.launcher();
    let first_line = launcher.first_line_listener();
    let outcome = launcher
        .launch(&mut agent, &LaunchKind::NewTask)
        .expect("launch");

    assert_eq!(stored_cli_session_id(&office, &outcome.session), None);

    first_line(agent.id);

    assert_eq!(
        stored_cli_session_id(&office, &outcome.session).as_deref(),
        Some("tracked-id")
    );
}

#[test]
fn the_first_line_leaves_the_tracking_of_a_task_run_to_the_task_submit() {
    let office = Office::new();
    let mut agent = agent_with(&office, "tracked-at-submit", AgentStatus::Stopped);
    let launcher = office.launcher();
    let outcome = start_named_task_run(
        &launcher,
        &mut agent,
        TaskSessionId::generate(),
        None,
        "fix login",
    );

    launcher.first_line_listener()(agent.id);

    assert_eq!(stored_cli_session_id(&office, &outcome.session), None);
    assert!(launcher.follow_after_submit(agent.id, outcome.session.id, Box::new(|_| {})));
}

#[test]
fn a_start_drops_the_held_tracking_of_a_run_that_ended_without_a_line() {
    let office = Office::new();
    let mut ended = agent_with(&office, "tracked-at-submit", AgentStatus::Stopped);
    let mut other = agent_with(&office, "tracked-at-submit", AgentStatus::Stopped);
    let launcher = office.launcher();
    let first_line = launcher.first_line_listener();
    let ended_run = launcher
        .launch(&mut ended, &LaunchKind::NewTask)
        .expect("launch")
        .session;
    office
        .end_session()
        .handle(ended.id, &ExitResult::Code(0))
        .expect("end");

    launcher
        .launch(&mut other, &LaunchKind::NewTask)
        .expect("launch");
    first_line(ended.id);

    assert_eq!(stored_cli_session_id(&office, &ended_run), None);
}
