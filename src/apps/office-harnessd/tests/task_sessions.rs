// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! Task sessions through the whole server (0052, plan T5): a lead sends task
//! directives to a member whose fake CLI has the shape of one adapter and
//! keeps a store of sessions, so the office's presence check can find a
//! session or miss it. Every fake start writes its arguments, the bytes its
//! terminal received, and its session id, and the tests read them back.

mod support;

use std::fs;
use std::path::Path;
use std::process::{Command, Output};
use std::sync::Arc;
use std::time::{Duration, Instant};

use agent_infrastructure::persistence::SharedConnection;
use agent_infrastructure::services::find_program;
use hierarchy_application::commands::place_agent::{PlaceAgentHandler, PlaceAgentRequest};
use hierarchy_application::common::interfaces::HierarchyStore;
use hierarchy_domain::Role;
use hierarchy_infrastructure::persistence::repositories::hierarchy_repository::HierarchyRepository;
use hierarchy_infrastructure::services::agent_places::AgentPlaces;
use office_harnessd::bootstrap;
use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use support::fake_cli::{CliShape, FakeClis};
use support::hook_client::HookPoster;
use support::office_client::{Client, Office, wait_for};
use support::running_office::{RunningOffice, serve_again_with};
use support::session_runs::{Run, SETTINGS_OPTION, runs_of};
use support::without_hook_settings;

/// The real server binary that the fake CLIs run as the helper.
const HELPER: &str = env!("CARGO_BIN_EXE_office-harnessd");
/// How long the lead's fake CLI stays alive: past the longest test.
const LEAD_LIFETIME_SECONDS: u32 = 600;
const STARTUP_PROMPT: &str = "review me";
const TASK_TEXT: &str = "fix the login form";
const FOLLOW_UP_TEXT: &str = "also check the logout";
/// The startup prompt, an empty line, and the task, then Enter (D7).
const PROMPT_AND_TASK: &str = "review me\n\nfix the login form\r";
/// What only a briefing of the member holds.
const BRIEFING_NAME_LINE: &str = "You are Member";
/// Bracketed paste marks, which the office puts around text that it types
/// into a CLI that turned bracketed paste on (`pi` does).
const PASTE_START: &str = "\u{1b}[200~";
const PASTE_END: &str = "\u{1b}[201~";
/// A person's "x" and Enter, and an unsent "p", as `terminal.input` takes
/// them in base64.
const PERSON_LINE: &str = "eA0=";
const PERSON_LINE_TYPED: &str = "x\r";
/// `ESC [ I`, the report of a gained focus, in base64.
const FOCUS_REPORT: &str = "G1tJ";
/// A short typing pause for the test office, so a hold ends in seconds.
const SHORT_TYPING_PAUSE: Duration = Duration::from_secs(1);
/// How long a test watches a terminal to see that nothing more arrives.
const NOTHING_MORE_WAIT: Duration = Duration::from_millis(1500);
const WAIT_LIMIT: Duration = Duration::from_secs(45);
/// A quiet period long enough that a test acts between two steps of a task
/// delivery, which wait for the quiet period, however slow the runner is.
const SLOW_QUIET_PERIOD_MS: u64 = 2500;
const POLL: Duration = Duration::from_millis(50);
/// The retry window of the status options, and a second more.
const RETRY_WINDOW_PLUS_ONE: Duration = Duration::from_secs(6);

/// The quiet period that `Office::open_with_options` gives an office.
const DEFAULT_QUIET_PERIOD_MS: u64 = 400;

fn short_typing_pause() -> ServerOptions {
    ServerOptions {
        person_typing_pause: SHORT_TYPING_PAUSE,
        ..ServerOptions::default()
    }
}

/// What the terminal of a start receives when the office submits `text`.
fn submitted(shape: CliShape, text: &str) -> String {
    match shape {
        CliShape::Pi => format!("{PASTE_START}{text}{PASTE_END}\r"),
        _ => format!("{text}\r"),
    }
}

/// The startup prompt, an empty line, and the task, submitted (D7).
fn prompt_and_task(shape: CliShape) -> String {
    submitted(shape, &format!("{STARTUP_PROMPT}\n\n{TASK_TEXT}"))
}

/// The arguments with which the shape's adapter continues a session.
fn continue_arguments(shape: CliShape, cli_session_id: &str) -> Vec<String> {
    let arguments: &[&str] = match shape {
        CliShape::Claude | CliShape::Gemini => &["--resume"],
        CliShape::Pi => &["--session-id"],
        CliShape::Codex => &["resume"],
        CliShape::Opencode => &["--session"],
    };
    arguments
        .iter()
        .map(|argument| (*argument).to_owned())
        .chain([cli_session_id.to_owned()])
        .collect()
}

/// The hierarchy store the server built.
fn store_of(office: &Office) -> Arc<dyn HierarchyStore> {
    let connection =
        rusqlite::Connection::open(office.serving.office.config.database_path()).expect("database");
    Arc::new(HierarchyRepository::new(
        SharedConnection::new(connection).handle(),
        AgentPlaces::new(),
    ))
}

/// Places an agent through that store: the wire has no placement request.
fn place(office: &Office, agent_id: &str, role: Role, parent: Option<&str>) {
    PlaceAgentHandler::new(store_of(office))
        .handle(PlaceAgentRequest {
            agent_id: agent_id.parse().expect("agent id"),
            role,
            parent_agent_id: parent.map(|id| id.parse().expect("agent id")),
            team_id: None,
        })
        .expect("placement");
}

/// A lead CLI that hands its environment to the records folder, so the test
/// holds the credential of its live session, and stays alive.
fn lead_cli(records: &Path) -> String {
    let folder = records.display();
    format!(
        "env > {folder}/env.part\nmv {folder}/env.part {folder}/env\nsleep {LEAD_LIFETIME_SECONDS}\n"
    )
}

/// Runs the helper with the lead's credential, on a blocking thread:
/// waiting for it on the runtime thread would stop the server it talks to.
async fn call_helper(kind: &str, credential: &str, server_file: &str, request: &Value) -> Value {
    let kind = kind.to_owned();
    let credential = credential.to_owned();
    let server_file = server_file.to_owned();
    let request = request.to_string();
    let output: Output = tokio::task::spawn_blocking(move || {
        Command::new(HELPER)
            .args(["agent-call", &kind, &request])
            .env("OFFICE_HARNESS_AGENT_TOKEN", credential)
            .env("OFFICE_HARNESS_SERVER_FILE", server_file)
            .output()
            .expect("helper")
    })
    .await
    .expect("helper task");
    serde_json::from_str(String::from_utf8_lossy(&output.stdout).trim()).expect("json")
}

/// The call credential and server file of the lead's live session, from the
/// environment its fake CLI handed over.
async fn lead_credential(office: &Office) -> (String, String) {
    let env = wait_for("the lead's environment", || {
        fs::read_to_string(office.records_path().join("env")).ok()
    })
    .await;
    let value = |name: &str| {
        env.lines()
            .find_map(|line| line.strip_prefix(&format!("{name}=")))
            .expect(name)
            .to_owned()
    };
    (
        value("OFFICE_HARNESS_AGENT_TOKEN"),
        value("OFFICE_HARNESS_SERVER_FILE"),
    )
}

/// The inputs of the run without a typed briefing, which can come at any time
/// between the others. A briefing that shares its input with another text
/// takes that text along, so a wrong mix is not hidden.
fn typed_besides_briefing(run: &Run) -> String {
    run.typed()
        .split_inclusive('\r')
        .filter(|input| !input.contains(BRIEFING_NAME_LINE))
        .collect()
}

/// A lead over a member whose fake CLI has the shape of one adapter.
struct TaskOffice {
    shape: CliShape,
    office: Office,
    client: Client,
    lead: String,
    member: String,
    credential: String,
    server_file: String,
}

impl TaskOffice {
    /// The member is started and waits for input. `startup_prompt` is its
    /// addition, typed (not submitted) at its first start.
    async fn open(shape: CliShape, startup_prompt: Option<&str>) -> Self {
        Self::open_with_quiet_period(shape, startup_prompt, DEFAULT_QUIET_PERIOD_MS).await
    }

    /// As `open`, with the quiet period of the office in milliseconds.
    async fn open_with_quiet_period(
        shape: CliShape,
        startup_prompt: Option<&str>,
        quiet_period_ms: u64,
    ) -> Self {
        Self::open_with_clis(shape, startup_prompt, quiet_period_ms, FakeClis::new()).await
    }

    /// As `open_with_quiet_period`, with the fake CLIs `clis` set up by the
    /// test.
    async fn open_with_clis(
        shape: CliShape,
        startup_prompt: Option<&str>,
        quiet_period_ms: u64,
        clis: FakeClis,
    ) -> Self {
        let office =
            Office::open_with_options_and_quiet_period(clis, short_typing_pause(), quiet_period_ms)
                .await;
        office.clis.add_session_cli(shape, office.records_path());
        office
            .clis
            .add("lead-cli", &lead_cli(office.records_path()));
        let mut client = office.client().await;
        let lead = client.create_agent(&office, "Lead", "lead-cli", None).await;
        let additions = startup_prompt.map(|prompt| json!({"startup_prompt": prompt}));
        let member = client
            .create_agent(&office, "Member", shape.program(), additions)
            .await;
        place(&office, &lead, Role::Ceo, None);
        place(&office, &member, Role::Lead, Some(&lead));
        // The test starts the lead itself after a restart, so the office must
        // not keep it awake (0088).
        let switched_off = client
            .ask(
                "agent.keep_awake.set",
                json!({"agent_id": lead, "on": false}),
            )
            .await;
        assert_eq!(switched_off["ok"], true, "{switched_off}");
        client.start(&member).await;
        client.wait_for_status(&member, "waiting_for_input").await;
        client.start(&lead).await;
        let (credential, server_file) = lead_credential(&office).await;
        Self {
            shape,
            office,
            client,
            lead,
            member,
            credential,
            server_file,
        }
    }

    fn runs(&self) -> Vec<Run> {
        runs_of(self.office.records_path())
    }

    /// Waits until the terminal of start `index` has received `typed`, besides
    /// a briefing that the office typed as an input of its own.
    async fn wait_for_typed(&self, index: usize, typed: &str) -> Vec<Run> {
        let deadline = Instant::now() + WAIT_LIMIT;
        loop {
            let runs = self.runs();
            if runs
                .get(index)
                .is_some_and(|run| typed_besides_briefing(run) == typed)
            {
                return runs;
            }
            assert!(
                Instant::now() < deadline,
                "start {index} never received {typed:?}; the starts are {runs:?}"
            );
            tokio::time::sleep(POLL).await;
        }
    }

    /// A person types a line into the member, so its run has had input. A
    /// briefing that the office types can come before or after it.
    async fn person_types(&mut self) {
        let before = self.runs().len();
        let typed = self
            .client
            .ask(
                "terminal.input",
                json!({"agent_id": self.member, "data": PERSON_LINE}),
            )
            .await;
        assert_eq!(typed["ok"], true, "{typed}");
        let last = before - 1;
        wait_for("the person's line", || {
            self.runs()
                .get(last)
                .is_some_and(|run| typed_besides_briefing(run).ends_with(PERSON_LINE_TYPED))
                .then_some(())
        })
        .await;
    }

    /// Sends a directive from the lead with `text` and the given task fields.
    async fn send(&self, text: &str, task: Value) -> Value {
        let mut request = json!({"target_agent_id": self.member, "text": text});
        for (key, value) in task.as_object().expect("task fields") {
            request[key] = value.clone();
        }
        let answer = call_helper(
            "directive.send",
            &self.credential,
            &self.server_file,
            &request,
        )
        .await;
        assert_eq!(answer["ok"], true, "{answer}");
        answer
    }

    async fn actions_of(&mut self, agent_id: &str) -> Vec<Value> {
        let actions = self
            .client
            .ask("agent.actions", json!({"agent_id": agent_id}))
            .await;
        assert_eq!(actions["ok"], true, "{actions}");
        actions["result"].as_array().expect("entries").clone()
    }

    /// The entries of `action` that the sender's and the target's records
    /// hold, as `(lead entries, member entries)`, once each holds `count`.
    async fn wait_for_entries(&mut self, action: &str, count: usize) -> (Vec<Value>, Vec<Value>) {
        let deadline = Instant::now() + WAIT_LIMIT;
        loop {
            let lead = self.entries_of(&self.lead.clone(), action).await;
            let member = self.entries_of(&self.member.clone(), action).await;
            if lead.len() >= count && member.len() >= count {
                return (lead, member);
            }
            assert!(
                Instant::now() < deadline,
                "wanted {count} {action} entries; lead {lead:?}, member {member:?}"
            );
            tokio::time::sleep(POLL).await;
        }
    }

    /// Waits until the member's record holds `count` entries of `action`:
    /// the record is written after the hook report is answered.
    async fn wait_for_member_entries(&mut self, action: &str, count: usize) -> Vec<Value> {
        let deadline = Instant::now() + WAIT_LIMIT;
        loop {
            let member = self.entries_of(&self.member.clone(), action).await;
            if member.len() >= count {
                return member;
            }
            assert!(
                Instant::now() < deadline,
                "wanted {count} {action} entries; member {member:?}"
            );
            tokio::time::sleep(POLL).await;
        }
    }

    async fn entries_of(&mut self, agent_id: &str, action: &str) -> Vec<Value> {
        let mut entries = self.actions_of(agent_id).await;
        entries.retain(|entry| entry["action"] == action);
        entries
    }

    /// Waits until the office knows the CLI session id of one of the
    /// member's sessions (`codex` has it only after the submit, A1).
    async fn wait_for_known_id(&mut self, cli_session_id: &str) {
        let deadline = Instant::now() + WAIT_LIMIT;
        loop {
            let sessions = self.client.sessions(&self.member.clone()).await;
            if sessions
                .iter()
                .any(|session| session["cli_session_id"] == cli_session_id)
            {
                return;
            }
            assert!(Instant::now() < deadline, "the office never found the id");
            tokio::time::sleep(POLL).await;
        }
    }

    /// Sends the first directive of a task, waits for its submit in the
    /// next start, and returns the starts and the id of that start's session.
    async fn first_task(&mut self, task: Value) -> (usize, String) {
        let index = self.runs().len();
        self.send(TASK_TEXT, task).await;
        let runs = self
            .wait_for_typed(index, &submitted(self.shape, TASK_TEXT))
            .await;
        let id = wait_for("the stored id", || {
            self.runs()
                .get(index)
                .and_then(|run| run.cli_session_id.clone())
        })
        .await;
        drop(runs);
        self.wait_for_known_id(&id).await;
        (index, id)
    }

    async fn stop(self) {
        self.office.serving.stop().await;
    }
}

fn detail_of(entry: &Value) -> &str {
    entry["detail"].as_str().unwrap_or_default()
}

fn result_of(entry: &Value) -> &str {
    entry["result"].as_str().unwrap_or_default()
}

/// US1 scenario 1: the new task run gets the startup prompt, an empty line,
/// and the task as its first input; claude names it at the start.
async fn a_task_directive_to_a_member_that_had_input_starts_a_task_run(shape: CliShape) {
    let mut office = TaskOffice::open(shape, Some(STARTUP_PROMPT)).await;
    office.person_types().await;

    let answer = office
        .send(TASK_TEXT, json!({"task_name": "fix login"}))
        .await;

    assert_eq!(answer["result"]["task_id"], "T-1", "{answer}");
    let runs = office.wait_for_typed(1, &prompt_and_task(shape)).await;
    assert_eq!(runs.len(), 2, "one new run: {runs:?}");
    let arguments = without_hook_settings(&runs[1].arguments);
    if matches!(shape, CliShape::Claude | CliShape::Pi) {
        assert_eq!(runs[1].argument_after("--name"), Some("fix login T-1"));
        assert_eq!(arguments.len(), 4, "{arguments:?}");
    } else {
        assert!(!arguments.iter().any(|argument| argument == "--name"));
    }
    let (lead_entries, member_entries) = office.wait_for_entries("task_session_opened", 1).await;
    for entry in lead_entries.iter().chain(&member_entries) {
        assert!(detail_of(entry).contains("T-1"), "{entry}");
        assert!(detail_of(entry).contains("new run"), "{entry}");
        assert!(!detail_of(entry).contains("retry"), "{entry}");
    }
    assert_eq!(lead_entries.len(), 1, "{lead_entries:?}");
    assert_eq!(member_entries.len(), 1, "{member_entries:?}");
    Box::pin(office.stop()).await;
}

macro_rules! per_shape {
    ($scenario:ident: $($shape:ident => $name:ident),+ $(,)?) => {
        $(
            #[tokio::test]
            async fn $name() {
                $scenario(CliShape::$shape).await;
            }
        )+
    };
}

per_shape!(a_task_directive_to_a_member_that_had_input_starts_a_task_run:
    Claude => a_claude_member_that_had_input_gets_a_named_task_run_with_the_prompt_and_the_task,
    Codex => a_codex_member_that_had_input_gets_a_task_run_with_the_prompt_and_the_task,
    Gemini => a_gemini_member_that_had_input_gets_a_task_run_with_the_prompt_and_the_task,
    Opencode => an_opencode_member_that_had_input_gets_a_task_run_with_the_prompt_and_the_task,
    Pi => a_pi_member_that_had_input_gets_a_named_task_run_with_the_prompt_and_the_task,
);

/// FR-005: T-1 is submitted, the member moves on to T-2, and a second task
/// directive for T-1 continues T-1's run by its session id and types the
/// text alone.
async fn a_second_directive_for_a_task_continues_its_session_by_id(shape: CliShape) {
    let mut office = TaskOffice::open(shape, None).await;
    office.person_types().await;
    let (_, first_id) = office.first_task(json!({"task_name": "fix login"})).await;
    office
        .send(TASK_TEXT, json!({"task_name": "add search"}))
        .await;
    office.wait_for_typed(2, &submitted(shape, TASK_TEXT)).await;

    office.send(FOLLOW_UP_TEXT, json!({"task_id": "T-1"})).await;

    let runs = office
        .wait_for_typed(3, &submitted(shape, FOLLOW_UP_TEXT))
        .await;
    assert_eq!(runs.len(), 4, "{runs:?}");
    assert!(
        runs[3].has_arguments(&continue_arguments(shape, &first_id)),
        "{:?}",
        runs[3].arguments
    );
    let (lead_entries, member_entries) = office.wait_for_entries("task_session_reopened", 1).await;
    for entry in lead_entries.iter().chain(&member_entries) {
        assert_eq!(result_of(entry), "ok", "{entry}");
        assert!(detail_of(entry).contains("T-1"), "{entry}");
        assert!(detail_of(entry).contains("reopened"), "{entry}");
    }
    Box::pin(office.stop()).await;
}

per_shape!(a_second_directive_for_a_task_continues_its_session_by_id:
    Claude => a_claude_task_directive_for_an_earlier_task_continues_it_with_resume,
    Codex => a_codex_task_directive_for_an_earlier_task_continues_it_with_resume,
    Gemini => a_gemini_task_directive_for_an_earlier_task_continues_it_with_resume,
    Opencode => an_opencode_task_directive_for_an_earlier_task_continues_it_with_session,
    Pi => a_pi_task_directive_for_an_earlier_task_continues_it_with_its_session_id,
);

/// 0057 T5a: a `codex` task run and the reopen of its session get the status
/// option last, after the `resume` words of the reopen.
#[tokio::test]
async fn a_codex_task_run_and_its_reopen_get_the_status_option_at_the_end() {
    let clis = FakeClis::new().with_cli_version("0.166.0");
    let mut office =
        TaskOffice::open_with_clis(CliShape::Codex, None, DEFAULT_QUIET_PERIOD_MS, clis).await;
    let offered = match office_harnessd::bridges::status_options_offer() {
        agent_application::common::hook_options_gate::StatusOptionsOffer::Value(value) => value,
        agent_application::common::hook_options_gate::StatusOptionsOffer::Unavailable(reason) => {
            panic!("this system offers no status options: {reason}")
        }
    };
    let option = ["-c".to_owned(), offered];
    office.person_types().await;
    let (index, first_id) = office.first_task(json!({"task_name": "fix login"})).await;
    office
        .send(TASK_TEXT, json!({"task_name": "add search"}))
        .await;
    office
        .wait_for_typed(index + 1, &submitted(CliShape::Codex, TASK_TEXT))
        .await;

    office.send(FOLLOW_UP_TEXT, json!({"task_id": "T-1"})).await;

    let runs = office
        .wait_for_typed(index + 2, &submitted(CliShape::Codex, FOLLOW_UP_TEXT))
        .await;
    assert_eq!(runs[index].arguments, option, "the new task run");
    let reopen = [
        continue_arguments(CliShape::Codex, &first_id),
        option.to_vec(),
    ]
    .concat();
    assert_eq!(runs[index + 2].arguments, reopen, "the reopen");
    Box::pin(office.stop()).await;
}

/// 0057 D11 part 4: a task run that `codex` ends early with the options is
/// not restarted. The start that follows runs without them, and when it lives
/// on, "not accepted" is kept for that release, so the start after it gets no
/// options either.
#[tokio::test]
async fn a_start_after_a_refused_task_run_that_lives_on_keeps_the_options_off() {
    const REFUSAL_LINE: &str = "Error loading config.toml: invalid hooks";
    const OPTION: &str = "-c";
    let clis = FakeClis::new().with_cli_version("0.166.0");
    let mut office =
        TaskOffice::open_with_clis(CliShape::Codex, None, DEFAULT_QUIET_PERIOD_MS, clis).await;
    office
        .office
        .clis
        .add_codex_refusing_options(office.office.records_path(), Some(REFUSAL_LINE));
    office.person_types().await;
    let member = office.member.clone();
    let has_option = |run: &Run| run.arguments.iter().any(|argument| argument == OPTION);

    office
        .send(TASK_TEXT, json!({"task_name": "fix login"}))
        .await;
    let refused = wait_for("the refused task run", || office.runs().into_iter().nth(1)).await;
    office.client.wait_for_status(&member, "failed").await;
    assert!(has_option(&refused), "{:?}", refused.arguments);
    office.client.start(&member).await;
    let without = wait_for("the start after it", || office.runs().into_iter().nth(2)).await;
    assert!(!has_option(&without), "{:?}", without.arguments);
    tokio::time::sleep(RETRY_WINDOW_PLUS_ONE).await;
    office
        .client
        .ask("agent.stop", json!({"agent_id": member}))
        .await;
    office.client.wait_for_status(&member, "stopped").await;

    office.client.start(&member).await;

    let later = wait_for("the later start", || office.runs().into_iter().nth(3)).await;
    assert!(!has_option(&later), "{:?}", later.arguments);
    Box::pin(office.stop()).await;
}

/// 0068, Deviation 6: a task run that `codex` ends early because of the
/// briefing key is not restarted. The start that follows runs without the
/// key and types the briefing.
#[tokio::test]
async fn a_task_run_whose_briefing_key_codex_refuses_is_not_restarted_and_the_next_start_types_it()
{
    const KEY: &str = "developer_instructions";
    const REFUSAL_LINE: &str =
        "Error: unknown configuration field developer_instructions for -c/--config.";
    const BRIEFING_START: &str = "You are Member,";
    let clis = FakeClis::new().with_cli_version("0.166.0");
    let mut office =
        TaskOffice::open_with_clis(CliShape::Codex, None, DEFAULT_QUIET_PERIOD_MS, clis).await;
    office.office.clis.add_codex_refusing_key(
        office.office.records_path(),
        KEY,
        Some(REFUSAL_LINE),
    );
    office.person_types().await;
    let member = office.member.clone();

    office
        .send(TASK_TEXT, json!({"task_name": "fix login"}))
        .await;
    office.client.wait_for_status(&member, "failed").await;
    tokio::time::sleep(NOTHING_MORE_WAIT).await;
    assert_eq!(office.runs().len(), 2, "the refused task run is the last");

    office.client.start(&member).await;

    wait_for("the typed briefing", || {
        office
            .runs()
            .get(2)
            .is_some_and(|run| run.typed().contains(BRIEFING_START))
            .then_some(())
    })
    .await;
    assert_eq!(office.runs().len(), 3, "the next start is not refused");
    Box::pin(office.stop()).await;
}

/// FR-005 failure: the CLI no longer has T-1's session, so the office starts
/// no continue, opens a new task session, lists the earlier one as "cannot
/// be reopened", and records why for the sender and the target.
async fn a_task_session_that_the_cli_lost_opens_a_new_one(shape: CliShape) {
    let mut office = TaskOffice::open(shape, None).await;
    office.person_types().await;
    let (_, first_id) = office.first_task(json!({"task_name": "fix login"})).await;
    office
        .send(TASK_TEXT, json!({"task_name": "add search"}))
        .await;
    office.wait_for_typed(2, &submitted(shape, TASK_TEXT)).await;
    office.office.clis.delete_session(&first_id);

    office.send(FOLLOW_UP_TEXT, json!({"task_id": "T-1"})).await;

    let runs = office
        .wait_for_typed(3, &submitted(shape, FOLLOW_UP_TEXT))
        .await;
    tokio::time::sleep(NOTHING_MORE_WAIT).await;
    let runs_later = office.runs();
    assert_eq!(
        runs.len(),
        runs_later.len(),
        "no more starts: {runs_later:?}"
    );
    assert_eq!(runs_later.len(), 4);
    let continues = continue_arguments(shape, &first_id);
    assert!(
        runs_later[3..]
            .iter()
            .all(|run| !run.has_arguments(&continues)),
        "no continue of the lost session: {runs_later:?}"
    );
    let sender = format!("agent:{}", office.lead);
    let (lead_entries, member_entries) = office.wait_for_entries("task_session_reopened", 1).await;
    for entry in lead_entries.iter().chain(&member_entries) {
        assert_eq!(entry["actor"], sender.as_str(), "the sender acts: {entry}");
        assert_ne!(result_of(entry), "ok", "the reason is the result: {entry}");
        assert!(detail_of(entry).contains("cannot be reopened"), "{entry}");
        assert!(detail_of(entry).contains("T-1"), "{entry}");
    }
    let (opened_by_lead, opened_for_member) =
        office.wait_for_entries("task_session_opened", 3).await;
    for entry in opened_by_lead.iter().chain(&opened_for_member) {
        assert_eq!(entry["actor"], sender.as_str(), "the sender acts: {entry}");
    }
    let new_run_of_t1 = opened_by_lead
        .iter()
        .filter(|entry| detail_of(entry).contains("T-1"))
        .count();
    assert_eq!(new_run_of_t1, 2, "{opened_by_lead:?}");
    let member = office.member.clone();
    let sessions = office.client.sessions(&member).await;
    let lost = sessions
        .iter()
        .filter(|session| session["task_id"] == "T-1" && session["can_reopen"] == false)
        .count();
    assert_eq!(lost, 1, "{sessions:?}");
    Box::pin(office.stop()).await;
}

per_shape!(a_task_session_that_the_cli_lost_opens_a_new_one:
    Claude => a_claude_task_session_deleted_in_the_cli_opens_a_new_session,
    Codex => a_codex_task_session_deleted_in_the_cli_opens_a_new_session,
    Gemini => a_gemini_task_session_deleted_in_the_cli_opens_a_new_session,
    Opencode => an_opencode_task_session_deleted_in_the_cli_opens_a_new_session_by_the_check,
    Pi => a_pi_task_session_deleted_in_the_cli_opens_a_new_session_by_the_check,
);

/// A reopen that the presence check refuses starts nothing, so the running
/// session keeps its call credential: the credential is issued at the spawn,
/// not when the start is prepared.
#[tokio::test]
async fn a_refused_reopen_keeps_the_call_credential_of_the_running_session() {
    let mut office = TaskOffice::open(CliShape::Claude, None).await;
    office.person_types().await;
    let (_, first_id) = office.first_task(json!({"task_name": "fix login"})).await;
    office
        .send(TASK_TEXT, json!({"task_name": "add search"}))
        .await;
    let runs = office.wait_for_typed(2, &format!("{TASK_TEXT}\r")).await;
    let credential = runs[2].credential.clone().expect("the running credential");
    office.office.clis.delete_session(&first_id);
    let member = office.member.clone();
    let sessions = office.client.sessions(&member).await;
    let lost = sessions
        .iter()
        .find(|session| session["task_id"] == "T-1")
        .expect("the line of T-1");

    let answer = office
        .client
        .ask("session.continue", json!({"session_id": lost["id"]}))
        .await;

    assert_eq!(answer["ok"], false, "{answer}");
    assert_eq!(office.runs().len(), 3, "no start");
    let whoami = call_helper("agent.whoami", &credential, &office.server_file, &json!({})).await;
    assert_eq!(whoami["ok"], true, "{whoami}");
    Box::pin(office.stop()).await;
}

/// What a withdrawn task directive leaves in a record.
const WITHDRAWN: &str = "withdrawn before typing";
/// The person's Enter, in base64.
const PERSON_ENTER: &str = "DQ==";
/// The person's unsent "p", in base64.
const PERSON_DRAFT: &str = "cA==";

impl TaskOffice {
    /// The `directive` entries that say the directive was withdrawn, in the
    /// sender's and the target's records, once each holds one.
    async fn wait_for_withdrawals(&mut self) -> (Vec<Value>, Vec<Value>) {
        let deadline = Instant::now() + WAIT_LIMIT;
        loop {
            let (lead, member) = (self.lead.clone(), self.member.clone());
            let mut found = Vec::new();
            for agent in [lead, member] {
                let mut entries = self.entries_of(&agent, "directive").await;
                entries.retain(|entry| result_of(entry).contains(WITHDRAWN));
                found.push(entries);
            }
            if found.iter().all(|entries| !entries.is_empty()) {
                let member = found.pop().expect("member entries");
                return (found.pop().expect("lead entries"), member);
            }
            assert!(Instant::now() < deadline, "no withdrawal: {found:?}");
            tokio::time::sleep(POLL).await;
        }
    }
}

/// FR-006 when no start works: the first task run fails to start, the
/// office tries once more, and the withdrawal says why in both records.
/// The failed start leaves the target stopped; the retry must start anyway.
#[tokio::test]
async fn a_task_run_that_fails_to_start_twice_withdraws_the_directive_and_says_why() {
    let mut office = TaskOffice::open(CliShape::Claude, None).await;
    office.person_types().await;
    fs::remove_file(office.office.clis.tool_folder().join("claude")).expect("remove the CLI");

    office
        .send(TASK_TEXT, json!({"task_name": "fix login"}))
        .await;

    let (lead_entries, member_entries) = office.wait_for_withdrawals().await;
    for entry in lead_entries.iter().chain(&member_entries) {
        assert!(result_of(entry).contains("was not found"), "{entry}");
    }
    // Each of the two starts says in both records that it failed, the
    // second one as the retry.
    let (lead_opened, member_opened) = office.wait_for_entries("task_session_opened", 2).await;
    for opened in [&lead_opened, &member_opened] {
        assert_eq!(opened.len(), 2, "{opened:?}");
        assert!(
            opened
                .iter()
                .all(|entry| result_of(entry).contains("was not found"))
        );
        assert!(opened.iter().all(|entry| {
            detail_of(entry).contains("the command reached the earlier session as input: no")
        }));
        let retries = opened
            .iter()
            .filter(|entry| detail_of(entry).contains("retry after a failed start"))
            .count();
        assert_eq!(retries, 1, "{opened:?}");
    }
    // A run that never started holds nothing of the task session, so both
    // are lines of their own and no line offers the task session.
    let member = office.member.clone();
    let sessions = office.client.sessions(&member).await;
    let failed: Vec<&Value> = sessions
        .iter()
        .filter(|session| {
            session["exit_result"]
                .as_str()
                .is_some_and(|result| result.starts_with("spawn-error"))
        })
        .collect();
    assert_eq!(failed.len(), 2, "{sessions:?}");
    assert!(
        failed
            .iter()
            .all(|session| session.get("task_id").is_none())
    );
    Box::pin(office.stop()).await;
}

/// FR-006 when the second run works: the open entry of both records says
/// "retry after a failed start", the reason, and that the command did not
/// reach the earlier session. The program comes back as soon as the failure
/// shows; a start that is tried again at once would race with that.
#[tokio::test]
async fn a_task_run_that_fails_to_start_once_is_tried_again_and_both_records_say_so() {
    let mut office = TaskOffice::open(CliShape::Claude, None).await;
    office.person_types().await;
    let program = office.office.clis.tool_folder().join("claude");
    let parked = program.with_extension("parked");
    fs::rename(&program, &parked).expect("park the CLI");
    let mut watcher = office.office.client().await;
    let restoring = tokio::spawn(async move {
        // The status event of a failed start carries the failure as `detail`.
        while watcher.next_event("agent.status").await["detail"].is_null() {}
        fs::rename(parked, program).expect("restore the CLI");
    });

    office
        .send(TASK_TEXT, json!({"task_name": "fix login"}))
        .await;

    restoring.await.expect("restore task");
    // The failed start and the retry each have an entry; the retry's says why.
    let (lead_entries, member_entries) = office.wait_for_entries("task_session_opened", 2).await;
    for entries in [&lead_entries, &member_entries] {
        let failed = entries
            .iter()
            .filter(|entry| result_of(entry) != "ok")
            .count();
        assert_eq!(failed, 1, "{entries:?}");
    }
    let opened = lead_entries
        .iter()
        .chain(&member_entries)
        .filter(|entry| result_of(entry) == "ok");
    for entry in opened {
        let detail = detail_of(entry);
        assert!(detail.contains("T-1"), "{entry}");
        assert!(detail.contains("retry after a failed start"), "{entry}");
        assert!(detail.contains("was not found"), "{entry}");
        assert!(
            detail.contains("the command reached the earlier session as input: no"),
            "{entry}"
        );
    }
    office.wait_for_typed(1, &format!("{TASK_TEXT}\r")).await;
    Box::pin(office.stop()).await;
}

/// A plain directive that queues behind a task directive goes into the new
/// task session, after the task.
#[tokio::test]
async fn a_plain_directive_queued_behind_a_task_directive_goes_into_the_task_session_after_it() {
    let mut office = TaskOffice::open(CliShape::Claude, None).await;
    office.person_types().await;

    office
        .send(TASK_TEXT, json!({"task_name": "fix login"}))
        .await;
    office.send(FOLLOW_UP_TEXT, json!({})).await;

    let runs = office
        .wait_for_typed(1, &format!("{TASK_TEXT}\r{FOLLOW_UP_TEXT}\r"))
        .await;
    assert_eq!(runs.len(), 2, "no run for the plain directive: {runs:?}");
    Box::pin(office.stop()).await;
}

/// D5: a run with no input holds the task session as it is, except where
/// the CLI can take its name only at its start.
async fn a_member_that_had_no_input_takes_the_task_in_its_run(shape: CliShape) {
    let mut office = TaskOffice::open(shape, Some(STARTUP_PROMPT)).await;

    office
        .send(TASK_TEXT, json!({"task_name": "fix login"}))
        .await;

    let restarts = starts_again(shape);
    let runs = office
        .wait_for_typed(usize::from(restarts), &prompt_and_task(shape))
        .await;
    assert_eq!(runs.len(), 1 + usize::from(restarts), "{runs:?}");
    let (lead_entries, member_entries) = office.wait_for_entries("task_session_opened", 1).await;
    for entry in lead_entries.iter().chain(&member_entries) {
        assert!(detail_of(entry).contains("T-1"), "{entry}");
    }
    let detail = detail_of(&member_entries[0]);
    if restarts {
        assert!(detail.contains("new run"), "{detail}");
    } else {
        assert!(detail.contains("the run's own session"), "{detail}");
    }
    // The startup prompt went in with the task, so it holds no later
    // directive back.
    office.send(FOLLOW_UP_TEXT, json!({})).await;
    office
        .wait_for_typed(
            usize::from(restarts),
            &format!(
                "{}{}",
                prompt_and_task(shape),
                submitted(shape, FOLLOW_UP_TEXT)
            ),
        )
        .await;
    Box::pin(office.stop()).await;
}

/// Whether the office starts a member that had no input again: `claude`
/// takes the name only at its start, `opencode` is titled by a command that
/// needs the run's launch (D5, D11), and a `codex` run has no session id
/// before its first submit, so a task run with its own tracking starts
/// (A1); only `gemini` keeps the run.
fn starts_again(shape: CliShape) -> bool {
    shape != CliShape::Gemini
}

per_shape!(a_member_that_had_no_input_takes_the_task_in_its_run:
    Claude => a_claude_member_that_had_no_input_starts_again_with_its_id_and_the_name,
    Codex => a_codex_member_that_had_no_input_starts_a_task_run_because_its_run_has_no_id,
    Gemini => a_gemini_member_that_had_no_input_keeps_its_run_and_types_the_task_after_its_prompt,
    Opencode => an_opencode_member_that_had_no_input_starts_again_and_types_the_prompt_and_the_task,
    Pi => a_pi_member_that_had_no_input_starts_again_and_types_the_prompt_and_the_task,
);

/// A focus report is no input of a person: the task still takes the run.
#[tokio::test]
async fn a_focus_report_leaves_a_member_without_input_for_a_task() {
    let mut office = TaskOffice::open(CliShape::Gemini, Some(STARTUP_PROMPT)).await;
    let focused = office
        .client
        .ask(
            "terminal.input",
            json!({"agent_id": office.member, "data": FOCUS_REPORT}),
        )
        .await;
    assert_eq!(focused["ok"], true, "{focused}");

    office
        .send(TASK_TEXT, json!({"task_name": "fix login"}))
        .await;

    let (_, member_entries) = office.wait_for_entries("task_session_opened", 1).await;
    let detail = detail_of(&member_entries[0]);
    assert!(detail.contains("the run's own session"), "{detail}");
    assert_eq!(office.runs().len(), 1, "{:?}", office.runs());
    Box::pin(office.stop()).await;
}

/// D5 for `opencode` (spec Deviation 8): it cannot start with a given id,
/// so the run starts again with a new session id, not the run's own.
#[tokio::test]
async fn an_opencode_member_that_had_no_input_starts_again_with_a_new_id() {
    let office = TaskOffice::open(CliShape::Opencode, Some(STARTUP_PROMPT)).await;

    office
        .send(TASK_TEXT, json!({"task_name": "fix login"}))
        .await;

    let runs = office.wait_for_typed(1, PROMPT_AND_TASK).await;
    let first_id = runs[0].argument_after("--session");
    assert!(first_id.is_some(), "{runs:?}");
    assert_ne!(runs[1].argument_after("--session"), first_id, "{runs:?}");
    Box::pin(office.stop()).await;
}

/// A briefing that is typed waits for the startup prompt, and the task that
/// joins this prompt does not wait for the briefing: the briefing follows the
/// task.
#[tokio::test]
async fn the_typed_briefing_of_an_opencode_member_follows_the_task_that_took_its_startup_prompt() {
    let office = TaskOffice::open(CliShape::Opencode, Some(STARTUP_PROMPT)).await;

    office
        .send(TASK_TEXT, json!({"task_name": "fix login"}))
        .await;

    let typed = wait_for("the briefing after the task", || {
        let runs = office.runs();
        let typed = runs.get(1)?.typed().to_owned();
        typed.contains(BRIEFING_NAME_LINE).then_some(typed)
    })
    .await;
    assert!(typed.starts_with(PROMPT_AND_TASK), "{typed}");
    assert_eq!(typed.matches(BRIEFING_NAME_LINE).count(), 1, "{typed}");
    assert_eq!(office.runs()[0].typed(), STARTUP_PROMPT);
    Box::pin(office.stop()).await;
}

/// D5 for `claude`: the run starts again with the same session id and the
/// name.
#[tokio::test]
async fn a_claude_member_that_had_no_input_keeps_its_session_id_when_it_starts_again() {
    let office = TaskOffice::open(CliShape::Claude, Some(STARTUP_PROMPT)).await;

    office
        .send(TASK_TEXT, json!({"task_name": "fix login"}))
        .await;

    let runs = office.wait_for_typed(1, PROMPT_AND_TASK).await;
    let first_id = runs[0].argument_after("--session-id");
    assert!(first_id.is_some(), "{:?}", runs[0].arguments);
    assert_eq!(runs[1].argument_after("--session-id"), first_id);
    assert_eq!(runs[1].argument_after("--name"), Some("fix login T-1"));
    Box::pin(office.stop()).await;
}

/// US4 scenario 5: a person types between the steps, so the submit waits
/// for them to send their line, and the task follows it. The slow quiet
/// period keeps the draft ahead of the submit, which waits for it.
#[tokio::test]
async fn a_person_who_types_between_the_steps_holds_the_submit_until_they_send_the_line() {
    let mut office =
        TaskOffice::open_with_quiet_period(CliShape::Claude, None, SLOW_QUIET_PERIOD_MS).await;
    office.person_types().await;
    office
        .send(TASK_TEXT, json!({"task_name": "fix login"}))
        .await;
    wait_for("the task run to be ready", || {
        let runs = office.runs();
        runs.get(1)
            .is_some_and(|run| run.typed.is_some())
            .then_some(())
    })
    .await;
    let draft = office
        .client
        .ask(
            "terminal.input",
            json!({"agent_id": office.member, "data": PERSON_DRAFT}),
        )
        .await;
    assert_eq!(draft["ok"], true, "{draft}");

    tokio::time::sleep(NOTHING_MORE_WAIT).await;
    assert_eq!(office.runs()[1].typed(), "p", "the draft holds the submit");
    let sent = office
        .client
        .ask(
            "terminal.input",
            json!({"agent_id": office.member, "data": PERSON_ENTER}),
        )
        .await;
    assert_eq!(sent["ok"], true, "{sent}");

    let runs = office.wait_for_typed(1, &format!("p\r{TASK_TEXT}\r")).await;
    assert_eq!(runs.len(), 2, "{runs:?}");
    Box::pin(office.stop()).await;
}

/// US4 scenario 6: a person starts another session between the steps, so
/// the office withdraws the directive, types nothing into the new run, and
/// keeps the task session in the list. The slow quiet period keeps the
/// new session ahead of the submit, which waits for it.
#[tokio::test]
async fn a_person_who_starts_another_session_between_the_steps_withdraws_the_directive() {
    let mut office =
        TaskOffice::open_with_quiet_period(CliShape::Claude, None, SLOW_QUIET_PERIOD_MS).await;
    office.person_types().await;
    office
        .send(TASK_TEXT, json!({"task_name": "fix login"}))
        .await;
    wait_for("the task run to be ready", || {
        let runs = office.runs();
        runs.get(1)
            .is_some_and(|run| run.typed.is_some())
            .then_some(())
    })
    .await;

    let restarted = office
        .client
        .ask("agent.new_task", json!({"agent_id": office.member}))
        .await;

    assert_eq!(restarted["ok"], true, "{restarted}");
    let (lead_entries, member_entries) = office.wait_for_withdrawals().await;
    for entry in lead_entries.iter().chain(&member_entries) {
        assert!(result_of(entry).contains("another session"), "{entry}");
    }
    tokio::time::sleep(NOTHING_MORE_WAIT).await;
    let runs = office.runs();
    assert_eq!(runs.len(), 3, "{runs:?}");
    assert_eq!(runs[2].typed(), "", "nothing is typed into the new run");
    assert!(!runs[1].typed().contains(TASK_TEXT), "{runs:?}");
    let member = office.member.clone();
    let sessions = office.client.sessions(&member).await;
    let kept = sessions
        .iter()
        .filter(|session| session["task_id"] == "T-1")
        .count();
    assert_eq!(kept, 1, "the task session stays listed: {sessions:?}");
    Box::pin(office.stop()).await;
}

/// The real git with no user configuration, for the repository of a temp.
fn git(folder: &Path, arguments: &[&str]) {
    let home = folder.parent().expect("parent").join("home");
    fs::create_dir_all(&home).expect("home");
    let output = Command::new("git")
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.com",
            "-C",
        ])
        .arg(folder)
        .args(arguments)
        .env("HOME", &home)
        .env("XDG_CONFIG_HOME", &home)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("git runs");
    assert!(
        output.status.success(),
        "git {arguments:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// PB-4: a temp that gets two task directives, each in a new run, is not
/// ended between them or after them.
#[tokio::test]
async fn a_temp_that_gets_two_task_directives_is_not_ended_between_them() {
    let clis = FakeClis::new();
    let environment = std::env::vars().collect();
    let git_program = find_program("git", &environment, Path::new("/")).expect("git is installed");
    clis.add("git", &format!("exec '{}' \"$@\"", git_program.display()));
    let options = ServerOptions {
        person_typing_pause: SHORT_TYPING_PAUSE,
        ..ServerOptions::default()
    };
    let office = Office::open_with_options(clis, options).await;
    office
        .clis
        .add_session_cli(CliShape::Claude, office.records_path());
    office
        .clis
        .add("lead-cli", &lead_cli(office.records_path()));
    let repository_folder = tempfile::tempdir().expect("repository folder");
    let repository = repository_folder.path().join("repo");
    fs::create_dir_all(&repository).expect("repository folder");
    git(&repository, &["init", "--quiet", "--initial-branch=main"]);
    fs::write(repository.join("a.txt"), "a\n").expect("file");
    git(&repository, &["add", "--all"]);
    git(&repository, &["commit", "--quiet", "-m", "first"]);
    let mut client = office.client().await;
    let lead = client.create_agent(&office, "Lead", "lead-cli", None).await;
    hierarchy_application::CreateTeamHandler::new(
        store_of(&office),
        Arc::new(office_harnessd::bridges::SystemClock),
    )
    .handle(
        &hierarchy_application::commands::create_team::CreateTeamRequest {
            name: "lead team".to_owned(),
            project_id: None,
            lead_agent_id: lead.parse().expect("agent id"),
        },
    )
    .expect("team");
    client.start(&lead).await;
    let (credential, server_file) = lead_credential(&office).await;
    let created = call_helper(
        "agent.create",
        &credential,
        &server_file,
        &json!({
            "name": "claude-temp",
            "command": "claude",
            "working_folder": repository,
            "temp": true,
            "objective": "look around",
        }),
    )
    .await;
    assert_eq!(created["ok"], true, "{created}");
    let temp = created["result"]["id"].as_str().expect("id").to_owned();
    let mut office = TaskOffice {
        shape: CliShape::Claude,
        office,
        client,
        lead,
        member: temp,
        credential,
        server_file,
    };
    office.wait_for_typed(0, "look around\r").await;
    office
        .client
        .wait_for_status(&office.member.clone(), "waiting_for_input")
        .await;

    office
        .send(TASK_TEXT, json!({"task_name": "fix login"}))
        .await;
    office.wait_for_typed(1, &format!("{TASK_TEXT}\r")).await;
    assert_eq!(office.temps().await, (1, 0), "after the first task");
    office
        .client
        .wait_for_status(&office.member.clone(), "waiting_for_input")
        .await;
    office
        .send(FOLLOW_UP_TEXT, json!({"task_name": "add search"}))
        .await;
    office
        .wait_for_typed(2, &format!("{FOLLOW_UP_TEXT}\r"))
        .await;

    tokio::time::sleep(NOTHING_MORE_WAIT).await;
    assert_eq!(office.temps().await, (1, 0), "after the second task");
    assert_eq!(office.runs().len(), 3);
    Box::pin(office.stop()).await;
}

impl TaskOffice {
    /// How many temps run and how many have ended.
    async fn temps(&mut self) -> (usize, usize) {
        let answer = self.client.ask("temp.list", json!({})).await;
        assert_eq!(answer["ok"], true, "{answer}");
        let count = |key: &str| answer["result"][key].as_array().expect(key).len();
        (count("temps"), count("finished"))
    }
}

/// The session title that `claude` shows for the task "fix login" of T-1.
const SHOWN_TITLE: &str = "fix login T-1";
const OTHER_TITLE: &str = "something the CLI made itself";
const FIRST_TASK_NAME: &str = "fix login";
const SECOND_TASK_NAME: &str = "add search";
/// An id that the senders of two agents give the same task name.
const SHARED_TASK_ID: &str = "issue-318";

fn title_field(title: &str) -> String {
    format!(r#""session_title":"{title}""#)
}

impl TaskOffice {
    /// A hook poster for the session of start `index`, as that start's CLI
    /// would post.
    fn hook_poster(&self, index: usize) -> HookPoster {
        let runs = self.runs();
        let run = runs.get(index).expect("the start");
        HookPoster::for_launched_session(
            &self.office,
            &run.hook_session().expect("the hook session of the start"),
            run.hook_secret.as_deref().expect("the hook secret"),
        )
    }

    /// Posts a prompt report with `title` and waits until the office took
    /// it: a prompt report brings the member to `working`.
    async fn report_prompt(&mut self, poster: &HookPoster, title: &str) {
        let status = poster.report("UserPromptSubmit", &title_field(title)).await;
        assert!((200..300).contains(&status), "status {status}");
        let member = self.member.clone();
        self.client.wait_for_status(&member, "working").await;
    }

    /// Posts the report that ends the turn and waits for the member to wait.
    async fn report_turn_end(&mut self, poster: &HookPoster) {
        let status = poster.report("Stop", "").await;
        assert!((200..300).contains(&status), "status {status}");
        let member = self.member.clone();
        self.client
            .wait_for_status(&member, "waiting_for_input")
            .await;
    }

    /// Whether the CLI shows the name of the member's session of `task_id`.
    async fn name_in_cli_of(&mut self, task_id: &str) -> bool {
        let member = self.member.clone();
        let sessions = self.client.sessions(&member).await;
        let line = sessions
            .iter()
            .find(|session| session["task_id"] == task_id)
            .expect("the line of the task");
        line["name_in_cli"].as_bool().expect("name_in_cli")
    }
}

/// D11: the first prompt report of a `claude` task run carries another
/// title than the name, so the office keeps the name in the office only and
/// says so in the target's record. The URL session of the report is the
/// run id of the start that holds the task session.
#[tokio::test]
async fn a_claude_task_run_whose_cli_shows_another_title_keeps_the_name_in_the_office() {
    let mut office = TaskOffice::open(CliShape::Claude, None).await;
    office.person_types().await;
    office
        .send(TASK_TEXT, json!({"task_name": FIRST_TASK_NAME}))
        .await;
    office.wait_for_typed(1, &format!("{TASK_TEXT}\r")).await;
    let poster = office.hook_poster(1);

    office.report_prompt(&poster, OTHER_TITLE).await;

    let kept = office
        .wait_for_member_entries("task_name_in_office", 1)
        .await;
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert!(detail_of(&kept[0]).contains("T-1"), "{}", kept[0]);
    assert!(
        detail_of(&kept[0]).contains("kept in the office"),
        "{}",
        kept[0]
    );
    assert!(result_of(&kept[0]).contains("another title"), "{}", kept[0]);
    assert!(!office.name_in_cli_of("T-1").await);
    Box::pin(office.stop()).await;
}

/// D11: the title that matches the name leaves the session as named in the
/// CLI. The check is spent by that first report, so a later report with
/// another title changes nothing.
#[tokio::test]
async fn a_claude_task_run_whose_cli_shows_the_name_keeps_it_named_in_the_cli() {
    let mut office = TaskOffice::open(CliShape::Claude, None).await;
    office.person_types().await;
    office
        .send(TASK_TEXT, json!({"task_name": FIRST_TASK_NAME}))
        .await;
    office.wait_for_typed(1, &format!("{TASK_TEXT}\r")).await;
    let poster = office.hook_poster(1);

    office.report_prompt(&poster, SHOWN_TITLE).await;
    office.report_turn_end(&poster).await;
    office.report_prompt(&poster, OTHER_TITLE).await;

    let member = office.member.clone();
    let kept = office.entries_of(&member, "task_name_in_office").await;
    assert!(kept.is_empty(), "{kept:?}");
    assert!(office.name_in_cli_of("T-1").await);
    Box::pin(office.stop()).await;
}

/// Past the 10-second time limit of the office's name check.
const PAST_NAME_TIME_LIMIT: Duration = Duration::from_secs(12);

/// D11: with hooks off no prompt report comes, so a `claude` task run that
/// started with the name option counts as named in the CLI, also after the
/// time limit of the name check.
#[tokio::test]
async fn a_claude_task_run_without_hooks_keeps_the_name_given_at_the_start() {
    let mut office = TaskOffice::open(CliShape::Claude, None).await;
    office.client.set_setting("hook_status", "off").await;
    office.person_types().await;
    office
        .send(TASK_TEXT, json!({"task_name": FIRST_TASK_NAME}))
        .await;
    let runs = office.wait_for_typed(1, &format!("{TASK_TEXT}\r")).await;
    assert!(
        !runs[1].arguments.iter().any(|word| word == SETTINGS_OPTION),
        "{:?}",
        runs[1].arguments
    );

    tokio::time::sleep(PAST_NAME_TIME_LIMIT).await;

    let member = office.member.clone();
    let kept = office.entries_of(&member, "task_name_in_office").await;
    assert!(kept.is_empty(), "{kept:?}");
    assert!(office.name_in_cli_of("T-1").await);
    Box::pin(office.stop()).await;
}

impl TaskOffice {
    /// Places and starts one more member of the same shape under the lead,
    /// and makes it the member that the next calls talk to. Returns its id.
    async fn add_member(&mut self, name: &str, shape: CliShape) -> String {
        let member = self
            .client
            .create_agent(&self.office, name, shape.program(), None)
            .await;
        place(&self.office, &member, Role::Lead, Some(&self.lead));
        self.client.start(&member).await;
        self.client
            .wait_for_status(&member, "waiting_for_input")
            .await;
        self.member.clone_from(&member);
        member
    }

    /// Waits for the start that continues `cli_session_id` and has received
    /// `typed`, and returns its place among the starts.
    async fn wait_for_continue(&self, shape: CliShape, cli_session_id: &str, typed: &str) -> usize {
        let continues = continue_arguments(shape, cli_session_id);
        wait_for("the continue of the session", || {
            self.runs().iter().position(|run| {
                run.has_arguments(&continues) && typed_besides_briefing(run) == typed
            })
        })
        .await
    }

    /// The member's first task `task_id` named `task_name` and a second task
    /// after it, so a follow-up for the first one has to reopen it. Returns
    /// the CLI session id of the first task.
    async fn two_tasks(&mut self, task_id: &str) -> String {
        self.person_types().await;
        let (_, first_id) = self
            .first_task(json!({"task_name": FIRST_TASK_NAME, "task_id": task_id}))
            .await;
        let index = self.runs().len();
        self.send(TASK_TEXT, json!({"task_name": SECOND_TASK_NAME}))
            .await;
        self.wait_for_typed(index, &submitted(self.shape, TASK_TEXT))
            .await;
        first_id
    }
}

/// US2 scenario 4: two `claude` agents have a task session with the same
/// session name; a follow-up for each reopens the session of that agent by
/// its CLI session id, never the other one's.
#[tokio::test]
async fn two_claude_agents_with_the_same_session_name_each_reopen_their_own_session() {
    let shape = CliShape::Claude;
    let mut office = TaskOffice::open(shape, None).await;
    let first_member = office.member.clone();
    let first_id = office.two_tasks(SHARED_TASK_ID).await;
    let second_member = office.add_member("Second", shape).await;
    let second_id = office.two_tasks(SHARED_TASK_ID).await;
    assert_ne!(first_id, second_id, "each agent has its own CLI session");

    for (member, own_id, other_id) in [
        (&first_member, &first_id, &second_id),
        (&second_member, &second_id, &first_id),
    ] {
        office.member.clone_from(member);
        office
            .send(FOLLOW_UP_TEXT, json!({"task_id": SHARED_TASK_ID}))
            .await;
        let index = office
            .wait_for_continue(shape, own_id, &format!("{FOLLOW_UP_TEXT}\r"))
            .await;
        let runs = office.runs();
        let other_continues = continue_arguments(shape, other_id);
        assert!(!runs[index].has_arguments(&other_continues), "{runs:?}");
    }
    Box::pin(office.stop()).await;
}

/// A stopped office that keeps what a restart needs of the test office.
struct StoppedTaskOffice {
    shape: CliShape,
    stopped: RunningOffice,
    clis: FakeClis,
    work_folder: tempfile::TempDir,
    records: tempfile::TempDir,
    lead: String,
    member: String,
}

impl TaskOffice {
    /// Stops the server, as a restart does, and keeps the data folder.
    async fn stop_for_restart(self) -> StoppedTaskOffice {
        let Self {
            shape,
            office,
            lead,
            member,
            ..
        } = self;
        let Office {
            serving,
            clis,
            work_folder,
            records,
        } = office;
        StoppedTaskOffice {
            shape,
            stopped: serving.stop().await,
            clis,
            work_folder,
            records,
            lead,
            member,
        }
    }
}

impl TaskOffice {
    /// Stops the server through the stop path of the process, which keeps
    /// the waiting entries (0063/D8), and keeps the data folder.
    async fn stop_normally_for_restart(self) -> StoppedTaskOffice {
        let running = &self.office.serving.office;
        bootstrap::interrupt_running_agents(&running.services, &running.log).await;
        Box::pin(self.stop_for_restart()).await
    }
}

impl StoppedTaskOffice {
    /// The kept rows, and how many of them have their typing begun.
    fn kept_rows(&self) -> (i64, i64) {
        let connection =
            rusqlite::Connection::open(self.stopped.config.database_path()).expect("database");
        connection
            .query_row(
                "SELECT COUNT(*), COALESCE(SUM(typing_begun), 0) FROM hierarchy_kept_entries",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .expect("kept rows")
    }

    /// Leaves the deliveries open, as a crash before the submit would.
    fn reopen_deliveries(&self) {
        let connection =
            rusqlite::Connection::open(self.stopped.config.database_path()).expect("database");
        connection
            .execute(
                "UPDATE agent_task_deliveries SET ended_at = NULL, end_reason = NULL",
                [],
            )
            .expect("open the deliveries");
    }

    /// Starts the server again on the same data folder.
    async fn start_again(self) -> TaskOffice {
        let serving = Box::pin(serve_again_with(
            self.stopped,
            self.clis.login_setup(),
            short_typing_pause(),
        ))
        .await;
        let office = Office {
            serving,
            clis: self.clis,
            work_folder: self.work_folder,
            records: self.records,
        };
        let client = office.client().await;
        TaskOffice {
            shape: self.shape,
            office,
            client,
            lead: self.lead,
            member: self.member,
            credential: String::new(),
            server_file: String::new(),
        }
    }
}

impl TaskOffice {
    /// Starts the lead and the member of a restarted office, and takes the
    /// new credential of the lead.
    async fn start_agents_again(&mut self) {
        fs::remove_file(self.office.records_path().join("env")).expect("the old environment");
        let (lead, member) = (self.lead.clone(), self.member.clone());
        self.client.start(&member).await;
        self.client
            .wait_for_status(&member, "waiting_for_input")
            .await;
        self.client.start(&lead).await;
        (self.credential, self.server_file) = lead_credential(&self.office).await;
    }
}

/// The task sessions of the member with their task id and name, oldest
/// first, from the session list.
fn task_lines(sessions: &[Value]) -> Vec<(&str, &str)> {
    sessions
        .iter()
        .filter_map(|session| {
            Some((
                session["task_id"].as_str()?,
                session["session_name"].as_str()?,
            ))
        })
        .collect()
}

/// US2 scenario 5 and SC-003: after the server restarts, the member's
/// session list still shows each task session with its name and task id and
/// says that the CLI can reopen it, and a follow-up reopens the stored CLI
/// session by its id.
#[tokio::test]
async fn a_restart_keeps_the_task_sessions_and_a_follow_up_reopens_the_stored_one_by_id() {
    let shape = CliShape::Claude;
    let mut office = TaskOffice::open(shape, None).await;
    let first_id = office.two_tasks(SHARED_TASK_ID).await;
    let stopped = Box::pin(office.stop_for_restart()).await;
    let mut office = Box::pin(stopped.start_again()).await;

    let member = office.member.clone();
    let sessions = office.client.sessions(&member).await;
    let lines = task_lines(&sessions);
    assert!(
        lines.contains(&(SHARED_TASK_ID, "fix login issue-318")),
        "{sessions:?}"
    );
    assert!(lines.contains(&("T-1", "add search T-1")), "{sessions:?}");
    assert!(
        sessions
            .iter()
            .filter(|session| session.get("task_id").is_some())
            .all(|session| session["can_reopen"] == true),
        "{sessions:?}"
    );

    office.start_agents_again().await;
    office
        .send(FOLLOW_UP_TEXT, json!({"task_id": SHARED_TASK_ID}))
        .await;
    office
        .wait_for_continue(shape, &first_id, &format!("{FOLLOW_UP_TEXT}\r"))
        .await;
    Box::pin(office.stop()).await;
}

/// US4 scenario 7, the session list half: the server ends without a normal
/// stop after the task session opened and before its task was submitted, so
/// when it starts again the list shows that task session, and both records
/// name the cut-off task directive with its task id.
#[tokio::test]
async fn a_restart_after_a_cut_off_delivery_lists_its_task_session_and_records_the_cut_off() {
    let mut office = TaskOffice::open(CliShape::Claude, None).await;
    office.person_types().await;
    office
        .first_task(json!({"task_name": FIRST_TASK_NAME}))
        .await;
    let stopped = Box::pin(office.stop_for_restart()).await;
    stopped.reopen_deliveries();

    let mut office = Box::pin(stopped.start_again()).await;

    let member = office.member.clone();
    let sessions = office.client.sessions(&member).await;
    assert!(
        task_lines(&sessions).contains(&("T-1", SHOWN_TITLE)),
        "{sessions:?}"
    );
    let (lead_entries, member_entries) = office.wait_for_entries("task_cut_off", 1).await;
    for entry in lead_entries.iter().chain(&member_entries) {
        assert!(detail_of(entry).contains("T-1"), "{entry}");
    }
    Box::pin(office.stop()).await;
}

const NORMAL_STOPS_DURING_A_TASK_STEP: usize = 5;

/// 0063 SC-006 and D8 step 3: a normal stop between the open step and the
/// submit of a task directive keeps the entry untyped; after the restart the
/// first step opens a task session again, not the abandoned one, and the task
/// is submitted once.
#[tokio::test]
async fn five_normal_stops_during_a_task_step_keep_the_directive_and_submit_it_once() {
    for round in 0..NORMAL_STOPS_DURING_A_TASK_STEP {
        Box::pin(a_normal_stop_during_a_task_step_keeps_the_directive(round)).await;
    }
}

async fn a_normal_stop_during_a_task_step_keeps_the_directive(round: usize) {
    let mut office =
        TaskOffice::open_with_quiet_period(CliShape::Claude, None, SLOW_QUIET_PERIOD_MS).await;
    office.person_types().await;
    office
        .send(TASK_TEXT, json!({"task_name": "fix login"}))
        .await;
    wait_for("the task run to be ready", || {
        let runs = office.runs();
        runs.get(1)
            .is_some_and(|run| run.typed.is_some())
            .then_some(())
    })
    .await;
    let abandoned = office.runs()[1]
        .argument_after("--session-id")
        .expect("the task session id")
        .to_owned();

    let stopped = Box::pin(office.stop_normally_for_restart()).await;
    assert_eq!(stopped.kept_rows(), (1, 0), "round {round}");
    let mut office = Box::pin(stopped.start_again()).await;
    office.start_agents_again().await;

    let submitted = wait_for("the task to be submitted", || {
        office
            .runs()
            .iter()
            .rposition(|run| run.typed().contains(TASK_TEXT))
    })
    .await;
    tokio::time::sleep(NOTHING_MORE_WAIT).await;
    let runs = office.runs();
    let submits: usize = runs
        .iter()
        .map(|run| run.typed().matches(TASK_TEXT).count())
        .sum();
    assert_eq!(submits, 1, "round {round}: {runs:?}");
    assert!(submitted >= 2, "round {round}: {runs:?}");
    let task_run = &runs[submitted];
    assert_ne!(
        task_run.argument_after("--session-id"),
        Some(abandoned.as_str()),
        "round {round}: {runs:?}"
    );
    assert!(
        !task_run.has_arguments(&continue_arguments(CliShape::Claude, &abandoned)),
        "round {round}: {runs:?}"
    );
    Box::pin(office.stop()).await;
}

/// D5 for `pi`: the run starts again with the same session id and the name.
#[tokio::test]
async fn a_pi_member_that_had_no_input_keeps_its_session_id_when_it_starts_again() {
    let office = TaskOffice::open(CliShape::Pi, Some(STARTUP_PROMPT)).await;

    office
        .send(TASK_TEXT, json!({"task_name": "fix login"}))
        .await;

    let runs = office
        .wait_for_typed(1, &prompt_and_task(CliShape::Pi))
        .await;
    let first_id = runs[0].argument_after("--session-id");
    assert!(first_id.is_some(), "{:?}", runs[0].arguments);
    assert_eq!(runs[1].argument_after("--session-id"), first_id);
    assert_eq!(runs[1].argument_after("--name"), Some("fix login T-1"));
    Box::pin(office.stop()).await;
}

/// The name that a task run of the task `task_id` carries as `--name`.
async fn name_sent_for(task_name: &str, task_id: &str) -> String {
    let mut office = TaskOffice::open(CliShape::Pi, None).await;
    office.person_types().await;
    office
        .send(
            TASK_TEXT,
            json!({"task_name": task_name, "task_id": task_id}),
        )
        .await;
    let runs = office
        .wait_for_typed(1, &submitted(CliShape::Pi, TASK_TEXT))
        .await;
    let name = runs[1].argument_after("--name").expect("a name").to_owned();
    Box::pin(office.stop()).await;
    name
}

/// 0052 FR-007 for `pi`, whose limit is 100 characters: a task name has 80
/// at most, so the id brings the name to the limit.
#[tokio::test]
async fn a_pi_task_name_of_100_characters_is_sent_whole_and_one_of_101_is_cut_to_100() {
    let task_name = "x".repeat(80);
    let whole = Box::pin(name_sent_for(&task_name, &"a".repeat(19))).await;
    let cut = Box::pin(name_sent_for(&task_name, &"a".repeat(20))).await;

    assert_eq!(whole, format!("{task_name} {}", "a".repeat(19)));
    assert_eq!(cut.chars().count(), 100, "{cut}");
    assert!(cut.ends_with(&"a".repeat(20)), "{cut}");
}

/// FR-004: the name counts as shown in the CLI once the office finds the
/// stored session after the submit.
#[tokio::test]
async fn a_pi_task_run_counts_as_named_when_the_stored_session_is_found_after_the_submit() {
    let mut office = TaskOffice::open(CliShape::Pi, None).await;
    office.person_types().await;
    let answer = office
        .send(TASK_TEXT, json!({"task_name": FIRST_TASK_NAME}))
        .await;
    assert_eq!(answer["ok"], true, "{answer}");
    office
        .wait_for_typed(1, &submitted(CliShape::Pi, TASK_TEXT))
        .await;

    let named = office
        .wait_for_member_entries("task_session_named", 1)
        .await;

    assert!(
        detail_of(&named[0]).contains("named in the CLI"),
        "{}",
        named[0]
    );
    assert!(office.name_in_cli_of("T-1").await);
    let kept = office
        .entries_of(&office.member.clone(), "task_name_in_office")
        .await;
    assert!(kept.is_empty(), "{kept:?}");
    Box::pin(office.stop()).await;
}

/// A project settings file that cannot be read makes every presence check
/// of `pi` unable to judge.
fn break_pi_settings(office: &Office) {
    let folder = Path::new(office.work_path()).join(".pi");
    fs::create_dir_all(&folder).expect("the settings folder");
    fs::write(folder.join("settings.json"), "{ not json").expect("settings");
}

/// FR-004: no stored session within 10 seconds keeps the name in the office.
#[tokio::test]
async fn a_pi_task_run_whose_stored_session_is_not_found_keeps_the_name_in_the_office() {
    let mut office = TaskOffice::open(CliShape::Pi, None).await;
    office.person_types().await;
    break_pi_settings(&office.office);
    office
        .send(TASK_TEXT, json!({"task_name": FIRST_TASK_NAME}))
        .await;
    office
        .wait_for_typed(1, &submitted(CliShape::Pi, TASK_TEXT))
        .await;

    let kept = office
        .wait_for_member_entries("task_name_in_office", 1)
        .await;

    assert!(
        detail_of(&kept[0]).contains("kept in the office"),
        "{}",
        kept[0]
    );
    assert!(!office.name_in_cli_of("T-1").await);
    Box::pin(office.stop()).await;
}

/// US1 scenario 4 for a task session: a check that cannot judge counts as
/// "cannot be reopened", and a new task session opens.
#[tokio::test]
async fn a_pi_task_session_that_the_check_cannot_judge_cannot_be_reopened() {
    let mut office = TaskOffice::open(CliShape::Pi, None).await;
    let first_id = office.two_tasks(SHARED_TASK_ID).await;
    break_pi_settings(&office.office);

    office
        .send(FOLLOW_UP_TEXT, json!({"task_id": SHARED_TASK_ID}))
        .await;

    office
        .wait_for_typed(3, &submitted(CliShape::Pi, FOLLOW_UP_TEXT))
        .await;
    let continues = continue_arguments(CliShape::Pi, &first_id);
    assert!(
        office.runs()[3..]
            .iter()
            .all(|run| !run.has_arguments(&continues)),
        "no continue of the unchecked session"
    );
    let (_, member_entries) = office.wait_for_entries("task_session_reopened", 1).await;
    assert!(
        detail_of(&member_entries[0]).contains("cannot be reopened"),
        "{}",
        member_entries[0]
    );
    Box::pin(office.stop()).await;
}

/// A real `pi` answers a bare version below the one that `claude` needs for
/// `--name`; the name still reaches the run, and the record says so.
#[tokio::test]
async fn a_pi_of_an_older_number_than_claude_takes_the_name_option() {
    let mut office = TaskOffice::open_with_clis(
        CliShape::Pi,
        None,
        DEFAULT_QUIET_PERIOD_MS,
        FakeClis::new().with_cli_version("1.9.1"),
    )
    .await;
    office.person_types().await;
    let answer = office
        .send(TASK_TEXT, json!({"task_name": FIRST_TASK_NAME}))
        .await;
    assert_eq!(answer["ok"], true, "{answer}");
    let runs = office
        .wait_for_typed(1, &submitted(CliShape::Pi, TASK_TEXT))
        .await;

    let named = office
        .wait_for_member_entries("task_session_named", 1)
        .await;

    assert!(runs[1].argument_after("--name").is_some(), "{:?}", runs[1]);
    assert!(
        detail_of(&named[0]).contains("named in the CLI"),
        "{}",
        named[0]
    );
    assert!(office.name_in_cli_of("T-1").await);
    Box::pin(office.stop()).await;
}

/// FR-004: the name does not count as shown before the check finds the
/// stored session, and does once it does.
#[tokio::test]
async fn a_pi_task_name_counts_only_after_the_slow_check_finds_the_stored_session() {
    let mut office = TaskOffice::open_with_clis(
        CliShape::Pi,
        None,
        DEFAULT_QUIET_PERIOD_MS,
        FakeClis::new().with_presence_delay(Duration::from_secs(3)),
    )
    .await;
    office.person_types().await;
    let answer = office
        .send(TASK_TEXT, json!({"task_name": FIRST_TASK_NAME}))
        .await;
    assert_eq!(answer["ok"], true, "{answer}");
    office
        .wait_for_typed(1, &submitted(CliShape::Pi, TASK_TEXT))
        .await;

    assert!(!office.name_in_cli_of("T-1").await);
    let member = office.member.clone();
    let before_check = office.entries_of(&member, "task_session_named").await;
    assert_eq!(before_check, Vec::<Value>::new());
    let named = office
        .wait_for_member_entries("task_session_named", 1)
        .await;

    assert!(detail_of(&named[0]).contains("named in the CLI"));
    assert!(office.name_in_cli_of("T-1").await);
    Box::pin(office.stop()).await;
}

/// SC-003 for a reopen: the presence check of the task session runs before
/// the status order, so it holds no other agent's status change.
#[tokio::test]
async fn a_slow_check_of_a_pi_reopen_holds_no_status_change_of_another_agent() {
    const CHECK_TIME: Duration = Duration::from_secs(3);
    const STATUS_WAIT_LIMIT: Duration = Duration::from_secs(1);
    let mut office = TaskOffice::open_with_clis(
        CliShape::Pi,
        None,
        DEFAULT_QUIET_PERIOD_MS,
        FakeClis::new().with_presence_delay(CHECK_TIME),
    )
    .await;
    office.office.clis.add("worker", "echo ready; sleep 30");
    let worker = office
        .client
        .create_agent(&office.office, "Bo", "worker", None)
        .await;
    office.client.start(&worker).await;
    office.two_tasks(SHARED_TASK_ID).await;
    let mut other_client = office.office.client().await;

    let follow_up = office.send(FOLLOW_UP_TEXT, json!({"task_id": SHARED_TASK_ID}));
    let stopped = async {
        tokio::time::sleep(Duration::from_millis(500)).await;
        let began = Instant::now();
        let answer = other_client
            .ask("agent.stop", json!({"agent_id": worker}))
            .await;
        (answer, began.elapsed())
    };
    let (_, (answer, waited)) = tokio::join!(follow_up, stopped);

    assert_eq!(answer["ok"], true, "{answer}");
    assert!(waited < STATUS_WAIT_LIMIT, "{waited:?}");
    Box::pin(office.stop()).await;
}

/// A `codex` that signs in, answers the version question only after a long
/// sleep, and notes that the question began.
fn slow_version_codex(records: &Path) -> String {
    let folder = records.display();
    format!(
        "case \"$1 $2\" in 'login status') exit 0;; esac\n\
         if [ \"$1\" = '--version' ]; then echo began > {folder}/slow-version-began; sleep 30 & wait; fi\n\
         sleep {LEAD_LIFETIME_SECONDS}"
    )
}

/// 0057 T3: the check before a task run of a `codex` member waits outside
/// the status order, so another agent's stop is not held by it.
#[tokio::test]
async fn a_task_run_waiting_on_a_slow_codex_check_holds_no_status_change_of_another_agent() {
    let clis = FakeClis::new().with_cli_version("0.166.0");
    let mut office = TaskOffice::open_with_clis(
        CliShape::Codex,
        Some(STARTUP_PROMPT),
        DEFAULT_QUIET_PERIOD_MS,
        clis,
    )
    .await;
    office.office.clis.add("worker", "sleep 600");
    let worker = office
        .client
        .create_agent(&office.office, "Bo", "worker", None)
        .await;
    office.client.start(&worker).await;
    office.person_types().await;
    // Renamed over the running script, which its shell reads as it runs.
    office.office.clis.add_raw(
        "codex-slow",
        &slow_version_codex(office.office.records_path()),
    );
    let tools = office.office.clis.tool_folder();
    fs::rename(tools.join("codex-slow"), tools.join("codex")).expect("replace the fake codex");

    office
        .send(TASK_TEXT, json!({"task_name": "fix login"}))
        .await;
    wait_for("the slow version question", || {
        fs::read_to_string(office.office.records_path().join("slow-version-began")).ok()
    })
    .await;
    let mut other_client = office.office.client().await;
    let stop_began = Instant::now();
    let stopped = other_client
        .ask("agent.stop", json!({"agent_id": worker}))
        .await;

    assert_eq!(stopped["ok"], true, "{stopped}");
    assert!(
        stop_began.elapsed() < Duration::from_secs(1),
        "{:?}",
        stop_began.elapsed()
    );
    Box::pin(office.stop()).await;
}

/// 0080/FR-010: the command that titles a task session and the one that
/// checks that a session is still there run hidden, as the session does.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn the_title_and_presence_commands_of_a_task_run_hidden() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let mut office = TaskOffice::open(CliShape::Opencode, None).await;
    let token = office
        .office
        .serving
        .office
        .config
        .data_folder
        .join("private/token");
    let seen = office.office.records_path().join("seen");
    office.office.clis.add(
        CliShape::Opencode.program(),
        &format!(
            "case \"$1\" in\nsession|api) if cat '{}' >/dev/null 2>&1; then v=read; else v=hidden; fi; echo \"$1-$2 $v\" >> '{}';;\nesac\n{}",
            token.display(),
            seen.display(),
            support::fake_cli::session_store_body(CliShape::Opencode, office.office.records_path()),
        ),
    );
    office.person_types().await;
    office.first_task(json!({"task_name": "fix login"})).await;
    office
        .send(TASK_TEXT, json!({"task_name": "add search"}))
        .await;
    office
        .wait_for_typed(2, &submitted(CliShape::Opencode, TASK_TEXT))
        .await;

    office.send(FOLLOW_UP_TEXT, json!({"task_id": "T-1"})).await;
    office
        .wait_for_typed(3, &submitted(CliShape::Opencode, FOLLOW_UP_TEXT))
        .await;

    let seen = fs::read_to_string(seen).expect("the commands ran");
    assert!(seen.contains("session-export "), "{seen}");
    assert!(seen.contains("api-PATCH "), "{seen}");
    assert!(!seen.contains(" read"), "ran outside the hiding: {seen}");
}

/// 0110/SC-002: the person's line and the briefing that an older `pi` gets
/// typed are two messages, whenever the line comes.
#[tokio::test]
async fn a_line_of_the_person_never_joins_a_typed_briefing() {
    const STARTS: u64 = 30;
    const DELAY_STEP: Duration = Duration::from_millis(10);
    let office = Office::open_with_options(
        FakeClis::new().with_cli_version("1.9.1"),
        short_typing_pause(),
    )
    .await;
    office
        .clis
        .add_session_cli(CliShape::Pi, office.records_path());
    let mut client = office.client().await;
    let chief = client.create_agent(&office, "Chief", "pi", None).await;
    place(&office, &chief, Role::Ceo, None);
    for start in 0..STARTS {
        let name = format!("Member{start}");
        let agent = client.create_agent(&office, &name, "pi", None).await;
        place(&office, &agent, Role::Lead, Some(&chief));
        let index = runs_of(office.records_path()).len();
        client.start(&agent).await;
        client.wait_for_status(&agent, "waiting_for_input").await;
        tokio::time::sleep(DELAY_STEP * u32::try_from(start).expect("a few starts")).await;
        let typed = client
            .ask(
                "terminal.input",
                json!({"agent_id": agent, "data": PERSON_LINE}),
            )
            .await;
        assert_eq!(typed["ok"], true, "{typed}");

        let messages = wait_for("both messages", || {
            let runs = runs_of(office.records_path());
            let typed = runs.get(index)?.typed();
            let messages: Vec<String> = typed.split_inclusive('\r').map(str::to_owned).collect();
            (messages.len() >= 2).then_some(messages)
        })
        .await;

        assert_eq!(messages.len(), 2, "start {start}: {messages:?}");
        assert!(
            messages.iter().any(|message| message == PERSON_LINE_TYPED),
            "start {start}: {messages:?}"
        );
        let stopped = client.ask("agent.stop", json!({"agent_id": agent})).await;
        assert_eq!(stopped["ok"], true, "{stopped}");
    }
    office.serving.stop().await;
}
