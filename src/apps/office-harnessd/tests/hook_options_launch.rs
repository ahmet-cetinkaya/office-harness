// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! 0057 T5a at protocol level: a `codex` start gets the status option at the
//! end of its command line and the two environment values, writes no file,
//! and its reports reach the status of the agent. The fake `codex` records
//! its arguments and its environment.

mod support;

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use agent_application::common::hook_options_gate::StatusOptionsOffer;
use office_harnessd::bridges::status_options_offer;
use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use support::fake_cli::{CliShape, FakeClis};
use support::hook_client::HookPoster;
use support::office_client::{Client, Office, wait_for};
use support::session_runs::{Run, runs_of};

const CODEX_VERSION: &str = "0.166.0";
const QUIET_PERIOD_MS: u64 = 400;
const CONFIG_OPTION: &str = "-c";
const SECRET_VARIABLE: &str = "OFFICE_HARNESS_HOOK_SECRET";
const URL_VARIABLE: &str = "OFFICE_HARNESS_HOOK_URL";
const AGENT_TOKEN_VARIABLE: &str = "OFFICE_HARNESS_AGENT_TOKEN";
/// "x" and Enter (byte 13), the line that makes the fake store its session.
const PERSON_LINE: &str = "eA0=";
const POLL: Duration = Duration::from_millis(25);
const REPORT_LIMIT: Duration = Duration::from_secs(1);
const CHECK_PERIOD: Duration = Duration::from_secs(2);
const SLEEP_MINUTE: Duration = Duration::from_millis(100);
const IDLE_MINUTES: u32 = 5;
const NEVER_IDLE_MINUTES: u32 = 1440;
/// Each command costs two real starts of the fake, so the count is what the
/// whole file's run time grows with on a slow runner.
const GENERATED_COMMANDS: usize = 40;
/// Arguments of a person that pass the scan of the office: no hook option,
/// no `--`, no way to run without the interactive screen.
const HARMLESS_ARGUMENTS: [&[&str]; 9] = [
    &["--search"],
    &["--model", "gpt-5"],
    &["-m", "gpt-5-mini"],
    &["-c", "model=gpt-5"],
    &["--config=model_reasoning_effort=high"],
    &["-s", "read-only"],
    &["--add-dir", "/tmp"],
    &["-a", "never"],
    &["--oss"],
];

fn option_value() -> String {
    match status_options_offer() {
        StatusOptionsOffer::Value(value) => value,
        StatusOptionsOffer::Unavailable(reason) => {
            panic!("this system offers no status options: {reason}")
        }
    }
}

async fn open_codex_office() -> Office {
    open_codex_office_with(ServerOptions::default()).await
}

async fn open_codex_office_with(options: ServerOptions) -> Office {
    let clis = FakeClis::new().with_cli_version(CODEX_VERSION);
    let office = Office::open_with_options_and_quiet_period(clis, options, QUIET_PERIOD_MS).await;
    office
        .clis
        .add_session_cli(CliShape::Codex, office.records_path());
    office
}

/// Waits for the `index`th start of the fake, with its environment.
async fn run_at(office: &Office, index: usize) -> Run {
    wait_for("the start of the fake", || {
        runs_of(office.records_path())
            .into_iter()
            .nth(index)
            .filter(|run| !run.environment.is_empty())
    })
    .await
}

fn hooks_folder_entries(office: &Office) -> Vec<PathBuf> {
    std::fs::read_dir(office.serving.office.config.hooks_folder_path())
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .collect()
}

/// Every folder that a `codex` run could have changed because of the
/// office: the fake home and its XDG folders, and the project folder.
fn watched_folders(office: &Office) -> Vec<PathBuf> {
    let mut folders = vec![office.clis.home_folder(), PathBuf::from(office.work_path())];
    folders.extend(office.clis.xdg_folders());
    folders
        .into_iter()
        .filter(|folder| folder.exists())
        .collect()
}

fn entries_of(folders: &[PathBuf]) -> std::collections::BTreeMap<PathBuf, Option<Vec<u8>>> {
    let paths: Vec<&std::path::Path> = folders.iter().map(PathBuf::as_path).collect();
    support::entries_under(&paths)
}

/// Types a line, so that the fake stores its session, and waits until the
/// office knows the session's id.
async fn store_session(client: &mut Client, office: &Office, agent: &str) -> String {
    let index = runs_of(office.records_path())
        .len()
        .checked_sub(1)
        .expect("a start");
    // The fake sets up its terminal after it records its arguments, and a
    // line typed before that is dropped. Its input file exists once it is
    // ready, so the line is typed only then.
    wait_for("the fake to be ready for input", || {
        runs_of(office.records_path())
            .get(index)
            .and_then(|current| current.typed.clone())
    })
    .await;
    let typed = client
        .ask(
            "terminal.input",
            json!({"agent_id": agent, "data": PERSON_LINE}),
        )
        .await;
    assert_eq!(typed["ok"], true, "{typed}");
    let id = wait_for("the stored id", || {
        runs_of(office.records_path())
            .get(index)
            .and_then(|current| current.cli_session_id.clone())
    })
    .await;
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let sessions = client.sessions(agent).await;
        if sessions
            .iter()
            .any(|session| session["cli_session_id"] == id)
        {
            break;
        }
        assert!(Instant::now() < deadline, "the office never found {id}");
        tokio::time::sleep(POLL).await;
    }
    id
}

fn with_option(arguments: &[&str]) -> Vec<String> {
    arguments
        .iter()
        .map(|argument| (*argument).to_owned())
        .chain([CONFIG_OPTION.to_owned(), option_value()])
        .collect()
}

#[tokio::test]
async fn a_new_codex_start_gets_the_option_at_the_end_and_the_two_values_and_writes_no_file() {
    let office = open_codex_office().await;
    let mut client = office.client().await;
    let agent = client
        .create_agent(&office, "Ana", "codex --model gpt-5", None)
        .await;
    let folders = watched_folders(&office);
    let before = entries_of(&folders);

    client.start(&agent).await;
    let run = run_at(&office, 0).await;

    assert_eq!(run.arguments, with_option(&["--model", "gpt-5"]));
    let session = client.sessions(&agent).await[0]["id"]
        .as_str()
        .expect("session id")
        .to_owned();
    let url = format!(
        "http://127.0.0.1:{}/v1/hook/{session}",
        office.serving.office.port
    );
    assert_eq!(run.variable(URL_VARIABLE), Some(url.as_str()));
    let secret = run.variable(SECRET_VARIABLE).expect("the secret");
    assert_ne!(secret, "");
    assert!(
        run.arguments
            .iter()
            .all(|argument| !argument.contains(secret)),
        "the secret is in no argument"
    );
    office.wait_for_start_status().await;
    assert_eq!(hooks_folder_entries(&office), Vec::<PathBuf>::new());
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(entries_of(&folders), before);
    office.serving.stop().await;
}

#[tokio::test]
async fn a_continue_puts_the_option_after_the_resume_words() {
    let office = open_codex_office().await;
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "codex", None).await;
    client.start(&agent).await;
    run_at(&office, 0).await;
    let id = store_session(&mut client, &office, &agent).await;
    client.ask("agent.stop", json!({"agent_id": agent})).await;
    client.wait_for_status(&agent, "stopped").await;
    let session = client.sessions(&agent).await[0]["id"]
        .as_str()
        .expect("session id")
        .to_owned();

    let answer = client
        .ask("session.continue", json!({"session_id": session}))
        .await;

    assert_eq!(answer["ok"], true, "{answer}");
    let second = run_at(&office, 1).await;
    assert_eq!(second.arguments, with_option(&["resume", &id]));
    office.serving.stop().await;
}

#[tokio::test]
async fn a_wake_puts_the_option_after_the_resume_words() {
    let office = open_codex_office_with(ServerOptions {
        resume_check_period: CHECK_PERIOD,
        idle_sleep_tick: Duration::from_millis(50),
        idle_sleep_minute: SLEEP_MINUTE,
        ..ServerOptions::default()
    })
    .await;
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "codex", None).await;
    client.start(&agent).await;
    run_at(&office, 0).await;
    let id = store_session(&mut client, &office, &agent).await;
    client.wait_for_status(&agent, "waiting_for_input").await;
    client.dismiss_needs_you(&agent).await;
    client
        .set_setting("idle_sleep_minutes", &IDLE_MINUTES.to_string())
        .await;
    client.wait_for_status(&agent, "asleep").await;
    client
        .set_setting("idle_sleep_minutes", &NEVER_IDLE_MINUTES.to_string())
        .await;

    let request = client.send("wake.start", json!({"agent_id": agent})).await;
    let answer = client.answer_of(request).await;

    assert_eq!(answer["ok"], true, "{answer}");
    let second = run_at(&office, 1).await;
    assert_eq!(second.arguments, with_option(&["resume", &id]));
    office.serving.stop().await;
}

/// A small generator of repeatable choices, so that the commands differ from
/// one another and from run to run of the suite in nothing.
struct Choices(u64);

impl Choices {
    fn next(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % u64::try_from(bound).expect("bound")).expect("index")
    }

    /// A command of the person: some harmless options and, once in a while,
    /// a first word that is a prompt.
    fn person_arguments(&mut self) -> Vec<String> {
        let mut words: Vec<String> = Vec::new();
        for _ in 0..self.next(5) {
            let group = HARMLESS_ARGUMENTS[self.next(HARMLESS_ARGUMENTS.len())];
            words.extend(group.iter().map(|word| (*word).to_owned()));
        }
        if self.next(4) == 0 {
            words.push("hello".to_owned());
        }
        words
    }
}

/// How many starts the fake recorded, by the names of their argument files.
fn start_count(office: &Office) -> usize {
    std::fs::read_dir(office.records_path())
        .expect("records folder")
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("args-"))
        .count()
}

async fn wait_for_starts(office: &Office, count: usize) {
    wait_for("the starts of the fake", || {
        (start_count(office) >= count).then_some(())
    })
    .await;
}

/// The fake lists no argument as one empty line.
fn recorded_arguments(run: &Run) -> Vec<String> {
    run.arguments
        .iter()
        .filter(|argument| !argument.is_empty())
        .cloned()
        .collect()
}

fn variable_names(run: &Run) -> BTreeSet<&str> {
    run.environment
        .iter()
        .map(|(name, _)| name.as_str())
        .collect()
}

#[tokio::test]
async fn the_whole_difference_to_a_start_with_hook_status_off_is_the_option_and_two_values() {
    let office = open_codex_office().await;
    let mut client = office.client().await;
    let mut choices = Choices(0x9E37_79B9_7F4A_7C15);
    let commands: Vec<Vec<String>> = (0..GENERATED_COMMANDS)
        .map(|_| choices.person_arguments())
        .collect();
    let mut agents = Vec::new();
    for (index, arguments) in commands.iter().enumerate() {
        let command = format!("codex {}", arguments.join(" "));
        agents.push(
            client
                .create_agent(&office, &format!("Agent{index}"), command.trim(), None)
                .await,
        );
    }
    client.set_setting("hook_status", "off").await;
    for (index, agent) in agents.iter().enumerate() {
        client.start(agent).await;
        wait_for_starts(&office, index + 1).await;
        let stopped = client.ask("agent.stop", json!({"agent_id": agent})).await;
        assert_eq!(stopped["ok"], true, "{stopped}");
    }
    client.set_setting("hook_status", "on").await;
    for (index, agent) in agents.iter().enumerate() {
        client.wait_for_status(agent, "stopped").await;
        client.start(agent).await;
        wait_for_starts(&office, GENERATED_COMMANDS + index + 1).await;
    }
    let mut runs = runs_of(office.records_path());
    assert_eq!(runs.len(), 2 * GENERATED_COMMANDS);
    let on = runs.split_off(GENERATED_COMMANDS);
    let off = runs;

    let value = option_value();
    for ((without, with), arguments) in off.iter().zip(&on).zip(&commands) {
        assert_eq!(&recorded_arguments(without), arguments);
        let mut expected = arguments.clone();
        expected.extend([CONFIG_OPTION.to_owned(), value.clone()]);
        assert_eq!(with.arguments, expected);
        let added: BTreeSet<&str> = variable_names(with)
            .difference(&variable_names(without))
            .copied()
            .collect();
        assert_eq!(added, BTreeSet::from([SECRET_VARIABLE, URL_VARIABLE]));
        assert!(variable_names(without).is_subset(&variable_names(with)));
        for (name, text) in &without.environment {
            if name != AGENT_TOKEN_VARIABLE {
                assert_eq!(with.variable(name), Some(text.as_str()), "{name}");
            }
        }
    }
    office.serving.stop().await;
}

#[tokio::test]
async fn a_new_task_ends_the_secret_of_the_run_before_whether_the_next_run_has_hooks_or_not() {
    for (setting, reason) in [
        ("off", "hook status is off"),
        ("on", "no report has arrived yet"),
    ] {
        let (office, mut client, agent, late_poster) = reporting_agent().await;
        client.set_setting("hook_status", setting).await;

        let answer = client
            .ask("agent.new_task", json!({"agent_id": agent}))
            .await;

        assert_eq!(answer["ok"], true, "{answer}");
        run_at(&office, 1).await;
        assert_eq!(late_poster.report("UserPromptSubmit", "").await, 404);
        assert_eq!(late_poster.report("Stop", "").await, 404);
        tokio::time::sleep(Duration::from_millis(300)).await;
        let listed = client.ask("agent.list", json!({})).await;
        let hook = listed["result"]
            .as_array()
            .expect("agents")
            .iter()
            .find(|entry| entry["id"] == agent)
            .map(|entry| entry["hook"].clone())
            .expect("the agent is listed");
        assert_eq!(hook["reason"], reason, "{setting}");
        office.serving.stop().await;
    }
}

/// The runs of an agent that reports as a `codex` session does.
async fn reporting_agent() -> (Office, Client, String, HookPoster) {
    let office = open_codex_office().await;
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "codex", None).await;
    client.start(&agent).await;
    let run = run_at(&office, 0).await;
    client.wait_for_status(&agent, "waiting_for_input").await;
    let session = run
        .variable(URL_VARIABLE)
        .and_then(|url| url.rsplit('/').next())
        .expect("the session in the address")
        .to_owned();
    let secret = run.variable(SECRET_VARIABLE).expect("the secret");
    let poster = HookPoster::for_launched_session(&office, &session, secret);
    (office, client, agent, poster)
}

async fn wait_for_status_within(client: &mut Client, agent: &str, wanted: &str) {
    let deadline = Instant::now() + REPORT_LIMIT;
    while client.status_of(agent).await != wanted {
        assert!(
            Instant::now() < deadline,
            "the agent did not become {wanted} within {REPORT_LIMIT:?}"
        );
        tokio::time::sleep(POLL).await;
    }
}

async fn wait_for_item_of_kind(client: &mut Client, kind: &str, detail: Option<&str>) -> Value {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let answer = client.ask("needs_you.list", json!({})).await;
        let listed = answer["result"]["items"].as_array().expect("items").clone();
        if let Some(item) = listed.iter().find(|item| {
            item["kind"] == kind && detail.is_none_or(|detail| item["detail"] == detail)
        }) {
            return item.clone();
        }
        assert!(Instant::now() < deadline, "no {kind} item: {listed:?}");
        tokio::time::sleep(POLL).await;
    }
}

#[tokio::test]
async fn a_post_tool_use_of_the_main_conversation_ends_an_ask_with_working() {
    let (office, mut client, agent, poster) = reporting_agent().await;
    assert_eq!(poster.report("UserPromptSubmit", "").await, 200);
    wait_for_status_within(&mut client, &agent, "working").await;
    assert_eq!(poster.report("PermissionRequest", "").await, 200);
    wait_for_status_within(&mut client, &agent, "waiting_for_input").await;

    assert_eq!(poster.report("PostToolUse", "").await, 200);

    wait_for_status_within(&mut client, &agent, "working").await;
    office.serving.stop().await;
}

#[tokio::test]
async fn a_helper_permission_ask_opens_an_ask_in_a_codex_session() {
    let (office, mut client, agent, poster) = reporting_agent().await;
    poster.report("UserPromptSubmit", "").await;
    wait_for_status_within(&mut client, &agent, "working").await;

    let code = poster
        .report("PermissionRequest", r#""agent_id":"helper""#)
        .await;

    assert_eq!(code, 200);
    wait_for_status_within(&mut client, &agent, "waiting_for_input").await;
    wait_for_item_of_kind(&mut client, "permission_asked", None).await;
    office.serving.stop().await;
}

#[tokio::test]
async fn a_helper_permission_ask_changes_nothing_in_a_claude_session() {
    let office = Office::open_with_quiet_period(FakeClis::new(), QUIET_PERIOD_MS).await;
    office.clis.add("claude", "echo ready; sleep 60");
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "claude", None).await;
    client.start(&agent).await;
    client.wait_for_status(&agent, "waiting_for_input").await;
    let poster = HookPoster::for_agent(&office, &agent);
    poster.report("UserPromptSubmit", "").await;
    wait_for_status_within(&mut client, &agent, "working").await;

    poster
        .report("PermissionRequest", r#""agent_id":"helper""#)
        .await;

    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(client.status_of(&agent).await, "working");
    office.serving.stop().await;
}

#[tokio::test]
async fn other_helper_reports_change_nothing_in_a_codex_session() {
    let (office, mut client, agent, poster) = reporting_agent().await;
    poster.report("UserPromptSubmit", "").await;
    wait_for_status_within(&mut client, &agent, "working").await;

    for event in ["Stop", "PreCompact", "PostToolUse", "Interrupt"] {
        assert_eq!(poster.report(event, r#""agent_id":"helper""#).await, 200);
    }

    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(client.status_of(&agent).await, "working");
    office.serving.stop().await;
}

#[tokio::test]
async fn an_interrupt_closes_a_turn_with_the_item_that_says_it_finished() {
    let (office, mut client, agent, poster) = reporting_agent().await;
    client.dismiss_needs_you(&agent).await;
    poster.report("UserPromptSubmit", "").await;
    wait_for_status_within(&mut client, &agent, "working").await;

    assert_eq!(poster.report("Interrupt", "").await, 200);

    wait_for_status_within(&mut client, &agent, "waiting_for_input").await;
    wait_for_item_of_kind(&mut client, "waiting_for_input", Some("turn_stopped")).await;
    office.serving.stop().await;
}

#[tokio::test]
async fn the_end_of_the_session_revokes_the_secret_and_a_report_with_it_is_refused() {
    let (office, mut client, agent, poster) = reporting_agent().await;

    let stopped = client.ask("agent.stop", json!({"agent_id": agent})).await;
    assert_eq!(stopped["ok"], true, "{stopped}");
    client.wait_for_session_end(&agent).await;

    assert_eq!(poster.report("UserPromptSubmit", "").await, 404);
    office.serving.stop().await;
}
