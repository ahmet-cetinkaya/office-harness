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
use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use support::fake_cli::{CliShape, FakeClis};
use support::office_client::{Client, Office, wait_for};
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
/// A person's "x" and Enter, and an unsent "p", as `terminal.input` takes
/// them in base64.
const PERSON_LINE: &str = "eA0=";
const PERSON_LINE_TYPED: &str = "x\r";
/// A short typing pause for the test office, so a hold ends in seconds.
const SHORT_TYPING_PAUSE: Duration = Duration::from_secs(1);
/// How long a test watches a terminal to see that nothing more arrives.
const NOTHING_MORE_WAIT: Duration = Duration::from_millis(1500);
const WAIT_LIMIT: Duration = Duration::from_secs(45);
const POLL: Duration = Duration::from_millis(50);

/// What one fake CLI start recorded.
#[derive(Debug)]
struct Run {
    arguments: Vec<String>,
    /// Every byte the start's terminal received; none until it was ready.
    typed: Option<String>,
    /// The session id the start stored, once its first input was submitted.
    cli_session_id: Option<String>,
    /// The call credential the start got in its environment.
    credential: Option<String>,
}

impl Run {
    fn typed(&self) -> &str {
        self.typed.as_deref().unwrap_or_default()
    }

    fn has_arguments(&self, sequence: &[String]) -> bool {
        self.arguments
            .windows(sequence.len())
            .any(|window| window == sequence)
    }

    fn argument_after(&self, option: &str) -> Option<&str> {
        let at = self
            .arguments
            .iter()
            .position(|argument| argument == option)?;
        self.arguments.get(at + 1).map(String::as_str)
    }
}

/// The starts so far, oldest first. The arguments file comes last in a
/// record, so a listed start has them whole.
fn runs_of(records: &Path) -> Vec<Run> {
    let mut starts: Vec<_> = fs::read_dir(records)
        .expect("records folder")
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("args-"))
        .map(|entry| {
            let modified = entry.metadata().and_then(|meta| meta.modified());
            (modified.expect("mtime"), entry.path())
        })
        .collect();
    starts.sort();
    starts
        .into_iter()
        .map(|(_, path)| {
            let sibling = |kind: &str| {
                let name = path.to_string_lossy().replace("args-", &format!("{kind}-"));
                fs::read_to_string(name).ok()
            };
            Run {
                arguments: fs::read_to_string(&path)
                    .expect("arguments")
                    .lines()
                    .map(str::to_owned)
                    .collect(),
                typed: sibling("typed"),
                cli_session_id: sibling("id").filter(|id| !id.is_empty()),
                credential: sibling("token").filter(|token| !token.is_empty()),
            }
        })
        .collect()
}

/// The arguments with which the shape's adapter continues a session.
fn continue_arguments(shape: CliShape, cli_session_id: &str) -> Vec<String> {
    let arguments: &[&str] = match shape {
        CliShape::Claude | CliShape::Gemini => &["--resume"],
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

/// A lead over a member whose fake CLI has the shape of one adapter.
struct TaskOffice {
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
        let options = ServerOptions {
            person_typing_pause: SHORT_TYPING_PAUSE,
            ..ServerOptions::default()
        };
        let office = Office::open_with_options(FakeClis::new(), options).await;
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
        client.start(&member).await;
        client.wait_for_status(&member, "waiting_for_input").await;
        client.start(&lead).await;
        let (credential, server_file) = lead_credential(&office).await;
        Self {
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

    /// Waits until the terminal of start `index` has received `typed`.
    async fn wait_for_typed(&self, index: usize, typed: &str) -> Vec<Run> {
        let deadline = Instant::now() + WAIT_LIMIT;
        loop {
            let runs = self.runs();
            if runs.get(index).is_some_and(|run| run.typed() == typed) {
                return runs;
            }
            assert!(
                Instant::now() < deadline,
                "start {index} never received {typed:?}; the starts are {runs:?}"
            );
            tokio::time::sleep(POLL).await;
        }
    }

    /// A person types a line into the member, so its run has had input.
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
                .is_some_and(|run| run.typed().ends_with(PERSON_LINE_TYPED))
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
        let runs = self.wait_for_typed(index, &format!("{TASK_TEXT}\r")).await;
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
    let runs = office.wait_for_typed(1, PROMPT_AND_TASK).await;
    assert_eq!(runs.len(), 2, "one new run: {runs:?}");
    let arguments = without_hook_settings(&runs[1].arguments);
    if shape == CliShape::Claude {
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
    office.wait_for_typed(2, &format!("{TASK_TEXT}\r")).await;

    office.send(FOLLOW_UP_TEXT, json!({"task_id": "T-1"})).await;

    let runs = office
        .wait_for_typed(3, &format!("{FOLLOW_UP_TEXT}\r"))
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
);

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
    office.wait_for_typed(2, &format!("{TASK_TEXT}\r")).await;
    office.office.clis.delete_session(&first_id);

    office.send(FOLLOW_UP_TEXT, json!({"task_id": "T-1"})).await;

    let runs = office
        .wait_for_typed(3, &format!("{FOLLOW_UP_TEXT}\r"))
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
        .wait_for_typed(usize::from(restarts), PROMPT_AND_TASK)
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
            &format!("{PROMPT_AND_TASK}{FOLLOW_UP_TEXT}\r"),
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
);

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
/// for them to send their line, and the task follows it.
#[tokio::test]
async fn a_person_who_types_between_the_steps_holds_the_submit_until_they_send_the_line() {
    let mut office = TaskOffice::open(CliShape::Claude, None).await;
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
/// keeps the task session in the list.
#[tokio::test]
async fn a_person_who_starts_another_session_between_the_steps_withdraws_the_directive() {
    let mut office = TaskOffice::open(CliShape::Claude, None).await;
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
