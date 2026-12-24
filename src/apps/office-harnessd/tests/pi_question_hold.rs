// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! 0053 T7 at protocol level: a Pi question holds all office typing (the
//! startup prompt and directives) until a person answers it, with the status
//! reports on or off, and idle sleep never takes an agent that shows one.
//! The fake `pi` draws the trust question, reports `blocked`, and closes the
//! question on a signal file of the test.

mod support;

use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};

use agent_infrastructure::persistence::SharedConnection;
use hierarchy_application::commands::place_agent::{PlaceAgentHandler, PlaceAgentRequest};
use hierarchy_application::commands::send_directive::QUEUE_LIMIT;
use hierarchy_application::common::interfaces::HierarchyStore;
use hierarchy_domain::Role;
use hierarchy_infrastructure::persistence::repositories::hierarchy_repository::HierarchyRepository;
use hierarchy_infrastructure::services::agent_places::AgentPlaces;
use office_harnessd::bridges::NOT_TYPED_NOTE;
use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use support::fake_cli::{FakeClis, PiScript};
use support::office_client::{Client, Office, wait_for};

const QUIET_PERIOD_MS: u64 = 400;
const POLL: Duration = Duration::from_millis(25);
const LIMIT: Duration = Duration::from_secs(10);
/// How long a test watches a terminal to see that nothing more arrives.
const NOTHING_MORE_WAIT: Duration = Duration::from_millis(1500);
/// The question appears this long after the first output: well inside the
/// quiet period, so a late runner still draws it before one quiet period
/// releases the startup prompt onto a screen that shows no question yet.
const QUESTION_DELAY_MS: u32 = 50;
/// The prompt of three lines.
const PROMPT: &str = "line one\nline two\nline three";
const LAST_PROMPT_LINE: &str = "line three";
/// The key the person presses on the question: an arrow key, `ESC [ B`.
const ARROW_DOWN: &str = "G1tC";
/// A person's digit, as the terminal gets it.
const DIGIT_ONE: &str = "MQ==";
/// Enter, as the terminal gets it.
const ENTER: &str = "DQ==";
const CLOSED_SIGNAL: &str = "question-closed";
const HELPER: &str = env!("CARGO_BIN_EXE_office-harnessd");
const DIRECTIVE_COUNT: usize = 50;
/// One minute of the idle sleep setting, so five idle minutes pass quickly.
const MINUTE: Duration = Duration::from_millis(100);
const IDLE_MINUTES: &str = "5";

struct PiOffice {
    office: Office,
    client: Client,
}

impl PiOffice {
    async fn open(build: impl FnOnce(PiScript, &Path) -> PiScript) -> Self {
        Self::open_with(ServerOptions::default(), build).await
    }

    async fn open_with(
        options: ServerOptions,
        build: impl FnOnce(PiScript, &Path) -> PiScript,
    ) -> Self {
        let office =
            Office::open_with_options_and_quiet_period(FakeClis::new(), options, QUIET_PERIOD_MS)
                .await;
        let signal = office.records_path().join(CLOSED_SIGNAL);
        let script = build(PiScript::default(), &signal);
        office.clis.add_pi_cli(office.records_path(), &script);
        let client = office.client().await;
        Self { office, client }
    }

    fn signal(&self) -> std::path::PathBuf {
        self.office.records_path().join(CLOSED_SIGNAL)
    }

    /// Creates and starts a `pi` agent with the prompt and the additions.
    async fn start_agent(&mut self, channel_on: bool, prompt: Option<&str>) -> String {
        let mut additions = json!({});
        if !channel_on {
            additions["env"] = json!([{"name": "PI_PROGRAM_STATUS", "value": "0"}]);
        }
        if let Some(prompt) = prompt {
            additions["startup_prompt"] = json!(prompt);
        }
        let agent = self
            .client
            .create_agent(&self.office, "Ana", "pi", Some(additions))
            .await;
        self.client.start(&agent).await;
        agent
    }

    /// Everything the fake `pi` received on its terminal.
    fn typed(&self) -> Vec<u8> {
        let mut all = Vec::new();
        for entry in fs::read_dir(self.office.records_path())
            .expect("records")
            .flatten()
            .filter(|entry| entry.file_name().to_string_lossy().starts_with("typed-"))
        {
            all.extend(fs::read(entry.path()).unwrap_or_default());
        }
        all
    }

    fn typed_text(&self) -> String {
        String::from_utf8_lossy(&self.typed()).into_owned()
    }

    async fn wait_for_prompt(&self) -> String {
        wait_for("the pasted startup prompt", || {
            Some(self.typed_text()).filter(|text| text.contains(LAST_PROMPT_LINE))
        })
        .await
    }

    async fn assert_nothing_typed_for(&self, wait: Duration) {
        tokio::time::sleep(wait).await;
        assert_eq!(self.typed_text(), "", "the office typed into the question");
    }

    /// Waits until exactly one entry waits for `agent`.
    async fn wait_for_one_waiting(&mut self, agent: &str) {
        let deadline = Instant::now() + LIMIT;
        loop {
            let answer = self
                .client
                .ask("directive.waiting.list", json!({"agent_id": agent}))
                .await;
            let waiting = answer["result"]["entries"].as_array().map_or(0, Vec::len);
            if waiting == 1 {
                return;
            }
            assert!(Instant::now() < deadline, "no entry waits: {answer}");
            tokio::time::sleep(POLL).await;
        }
    }

    async fn person_types(&mut self, agent: &str, data: &str) {
        let typed = self
            .client
            .ask("terminal.input", json!({"agent_id": agent, "data": data}))
            .await;
        assert_eq!(typed["ok"], true, "{typed}");
    }

    fn close_question(&self) {
        fs::write(self.signal(), b"").expect("signal");
    }

    async fn hook_of(&mut self, agent: &str) -> Value {
        let listed = self.client.ask("agent.list", json!({})).await;
        listed["result"]
            .as_array()
            .expect("agents")
            .iter()
            .find(|entry| entry["id"] == agent)
            .map(|entry| entry["hook"].clone())
            .expect("the agent is listed")
    }

    async fn wait_for_hook(&mut self, agent: &str, wanted: impl Fn(&Value) -> bool) {
        let deadline = Instant::now() + LIMIT;
        loop {
            let hook = self.hook_of(agent).await;
            if wanted(&hook) {
                return;
            }
            assert!(Instant::now() < deadline, "no wanted hook state: {hook}");
            tokio::time::sleep(POLL).await;
        }
    }
}

fn trust_question(script: PiScript, signal: &Path) -> PiScript {
    script
        .asking_after_ms(QUESTION_DELAY_MS)
        .closing_the_question_when(signal)
}

#[tokio::test]
async fn with_the_channel_off_a_trust_question_drawn_after_the_first_output_gets_no_prompt() {
    let mut pi = PiOffice::open(trust_question).await;
    let agent = pi.start_agent(false, Some(PROMPT)).await;
    pi.client.wait_for_status(&agent, "waiting_for_input").await;

    pi.assert_nothing_typed_for(NOTHING_MORE_WAIT).await;

    // The person answers and Pi shows its editor again.
    pi.person_types(&agent, DIGIT_ONE).await;
    pi.close_question();
    let typed = pi.wait_for_prompt().await;
    assert!(typed.contains(PROMPT), "{typed:?}");
    assert!(!typed.contains('\r'), "the prompt was submitted: {typed:?}");
    pi.office.serving.stop().await;
}

#[tokio::test]
async fn with_the_channel_on_a_blocked_question_holds_the_prompt_until_input_and_a_report_follow() {
    let mut pi = PiOffice::open(trust_question).await;
    let agent = pi.start_agent(true, Some(PROMPT)).await;
    pi.wait_for_hook(&agent, |hook| hook["ask_open"] == true)
        .await;
    assert_eq!(pi.client.status_of(&agent).await, "waiting_for_input");

    pi.assert_nothing_typed_for(NOTHING_MORE_WAIT).await;

    // An arrow key ends the ask of the status, and the hold stays.
    pi.person_types(&agent, ARROW_DOWN).await;
    pi.wait_for_hook(&agent, |hook| hook["ask_open"] == false)
        .await;
    tokio::time::sleep(NOTHING_MORE_WAIT).await;
    assert_eq!(pi.typed_text(), "\u{1b}[B");

    // The report that is not blocked comes after the input.
    pi.close_question();
    let typed = pi.wait_for_prompt().await;
    assert!(typed.contains(PROMPT), "{typed:?}");
    assert!(!typed.contains('\r'), "the prompt was submitted: {typed:?}");
    pi.office.serving.stop().await;
}

#[tokio::test]
async fn a_report_that_is_not_blocked_without_a_person_input_keeps_the_hold() {
    let mut pi = PiOffice::open(trust_question).await;
    let agent = pi.start_agent(true, Some(PROMPT)).await;
    pi.wait_for_hook(&agent, |hook| hook["ask_open"] == true)
        .await;

    // The question closes by itself, as an extension dialog with a time
    // limit does, and Pi reports idle.
    pi.close_question();
    pi.assert_nothing_typed_for(NOTHING_MORE_WAIT).await;
    pi.office.serving.stop().await;
}

#[tokio::test]
async fn a_custom_dialog_with_no_blocked_report_that_the_screen_check_finds_gets_no_prompt() {
    let mut pi = PiOffice::open(|script, signal| PiScript {
        trust_reports_blocked: false,
        ..trust_question(script, signal)
    })
    .await;
    let agent = pi.start_agent(true, Some(PROMPT)).await;
    pi.client.wait_for_status(&agent, "waiting_for_input").await;

    pi.assert_nothing_typed_for(NOTHING_MORE_WAIT).await;
    assert_eq!(pi.hook_of(&agent).await["ask_open"], false);
    pi.office.serving.stop().await;
}

#[tokio::test]
async fn a_list_dialog_with_no_title_no_hint_and_no_report_gets_no_prompt_and_no_directive() {
    let mut pi =
        PiOffice::open(|script, _| script.asking_custom_dialog_after_ms(QUESTION_DELAY_MS)).await;
    let agent = pi.start_agent(true, Some(PROMPT)).await;
    pi.client.wait_for_status(&agent, "waiting_for_input").await;
    let sender = pi.sender_over(&agent).await;

    let answer = sender.send(&agent, "directive-000").await;

    assert_eq!(answer["result"]["delivery"], "waiting", "{answer}");
    pi.assert_nothing_typed_for(NOTHING_MORE_WAIT).await;
    pi.office.serving.stop().await;
}

#[tokio::test]
async fn without_a_report_the_prompt_follows_the_screen_check_after_one_quiet_period() {
    let mut pi = PiOffice::open(|script, _| script).await;
    pi.start_agent(true, Some(PROMPT)).await;

    let typed = pi.wait_for_prompt().await;

    assert!(typed.contains(PROMPT), "{typed:?}");
    assert!(!typed.contains('\r'), "the prompt was submitted: {typed:?}");
    pi.office.serving.stop().await;
}

#[tokio::test]
async fn the_first_report_that_is_not_blocked_releases_the_prompt() {
    let mut pi = PiOffice::open(|script, _| script.reporting_at_start(&["idle"])).await;
    pi.start_agent(true, Some(PROMPT)).await;

    let typed = pi.wait_for_prompt().await;

    assert!(!typed.contains('\r'), "the prompt was submitted: {typed:?}");
    pi.office.serving.stop().await;
}

/// The hold that a dropped report opens ends once the screen shows no
/// question, so a lost report does not keep the prompt back for good.
#[tokio::test]
async fn a_report_that_the_rate_limit_drops_holds_the_prompt_until_the_screen_is_clear() {
    let mut states = vec!["working"; 55];
    states.push("blocked:kind=permission");
    let mut pi = PiOffice::open(|script, _| script.reporting_at_start(&states)).await;
    pi.start_agent(true, Some(PROMPT)).await;

    let typed = pi.wait_for_prompt().await;

    assert!(!typed.contains('\r'), "the prompt was submitted: {typed:?}");
    pi.office.serving.stop().await;
}

#[tokio::test]
async fn without_bracketed_paste_nothing_is_typed_and_the_reason_shows_after_30_seconds() {
    const WAIT: Duration = Duration::from_secs(33);
    let mut pi = PiOffice::open(|script, _| {
        script
            .without_bracketed_paste()
            .reporting_at_start(&["idle"])
    })
    .await;
    let agent = pi.start_agent(true, Some(PROMPT)).await;

    tokio::time::sleep(WAIT).await;

    assert_eq!(pi.typed_text(), "");
    let hook = pi.hook_of(&agent).await;
    assert_eq!(hook["note"], NOT_TYPED_NOTE, "{hook}");
    assert_eq!(hook["source"], "exact", "{hook}");
    pi.office.serving.stop().await;
}

/// A started lead whose credential the test uses to send directives.
struct Sender {
    token: String,
    server_file: String,
}

fn place(office: &Office, agent_id: &str, role: Role, parent: Option<&str>) {
    let connection =
        rusqlite::Connection::open(office.serving.office.config.database_path()).expect("database");
    let store: Arc<dyn HierarchyStore> = Arc::new(HierarchyRepository::new(
        SharedConnection::new(connection).handle(),
        AgentPlaces::new(),
    ));
    PlaceAgentHandler::new(store)
        .handle(PlaceAgentRequest {
            agent_id: agent_id.parse().expect("agent id"),
            role,
            parent_agent_id: parent.map(|id| id.parse().expect("agent id")),
            team_id: None,
        })
        .expect("placement");
}

impl PiOffice {
    /// Places `member` under a started lead and returns the lead's credential.
    async fn sender_over(&mut self, member: &str) -> Sender {
        let folder = self.office.records_path().display();
        self.office.clis.add(
            "lead-cli",
            &format!("env > {folder}/env.part\nmv {folder}/env.part {folder}/env\nsleep 600\n"),
        );
        let lead = self
            .client
            .create_agent(&self.office, "Lead", "lead-cli", None)
            .await;
        place(&self.office, &lead, Role::Ceo, None);
        place(&self.office, member, Role::Lead, Some(&lead));
        self.client.start(&lead).await;
        let env = wait_for("the lead's environment", || {
            fs::read_to_string(self.office.records_path().join("env")).ok()
        })
        .await;
        let value = |name: &str| {
            env.lines()
                .find_map(|line| line.strip_prefix(&format!("{name}=")))
                .expect(name)
                .to_owned()
        };
        for limit in ["limit_directives_per_agent", "limit_directives_per_target"] {
            self.client.set_setting(limit, "1000").await;
        }
        Sender {
            token: value("OFFICE_HARNESS_AGENT_TOKEN"),
            server_file: value("OFFICE_HARNESS_SERVER_FILE"),
        }
    }
}

impl Sender {
    async fn send(&self, target: &str, text: &str) -> Value {
        let request = json!({"target_agent_id": target, "text": text}).to_string();
        let (token, server_file) = (self.token.clone(), self.server_file.clone());
        let output = tokio::task::spawn_blocking(move || {
            Command::new(HELPER)
                .args(["agent-call", "directive.send", &request])
                .env("OFFICE_HARNESS_AGENT_TOKEN", token)
                .env("OFFICE_HARNESS_SERVER_FILE", server_file)
                .output()
                .expect("helper")
        })
        .await
        .expect("helper task");
        serde_json::from_str(String::from_utf8_lossy(&output.stdout).trim()).expect("json")
    }
}

/// The directives that the queue took did not come out as typed text.
fn directive_texts() -> Vec<String> {
    (0..DIRECTIVE_COUNT)
        .map(|number| format!("directive-{number:03}"))
        .collect()
}

#[tokio::test]
async fn fifty_directives_during_a_blocked_question_type_nothing_and_wait_in_the_queue() {
    let mut pi = PiOffice::open(trust_question).await;
    let agent = pi.start_agent(true, None).await;
    pi.wait_for_hook(&agent, |hook| hook["ask_open"] == true)
        .await;
    let sender = pi.sender_over(&agent).await;
    pi.wait_for_one_waiting(&agent).await;

    let (mut waiting, mut refused, mut delivered) = (0, 0, 0);
    for text in directive_texts() {
        let answer = sender.send(&agent, &text).await;
        match answer["result"]["delivery"].as_str() {
            Some("waiting") => waiting += 1,
            Some(_) => delivered += 1,
            None if answer["error"]["message"]
                .as_str()
                .is_some_and(|message| message.contains("is full")) =>
            {
                refused += 1;
            }
            None => panic!("an unexpected answer: {answer}"),
        }
    }

    // The note about the new place of the agent waits as well.
    let free_places = QUEUE_LIMIT - 1;
    assert_eq!(
        (waiting, refused, delivered),
        (free_places, DIRECTIVE_COUNT - free_places, 0)
    );
    pi.assert_nothing_typed_for(NOTHING_MORE_WAIT).await;
    pi.office.serving.stop().await;
}

#[tokio::test]
async fn a_directive_during_a_custom_dialog_with_no_blocked_report_types_nothing() {
    let mut pi = PiOffice::open(|script, signal| PiScript {
        trust_reports_blocked: false,
        ..trust_question(script, signal)
    })
    .await;
    let agent = pi.start_agent(true, None).await;
    pi.client.wait_for_status(&agent, "waiting_for_input").await;
    let sender = pi.sender_over(&agent).await;

    for text in directive_texts().iter().take(10) {
        let answer = sender.send(&agent, text).await;
        assert_eq!(answer["result"]["delivery"], "waiting", "{answer}");
    }

    pi.assert_nothing_typed_for(NOTHING_MORE_WAIT).await;
    pi.office.serving.stop().await;
}

#[tokio::test]
async fn a_question_that_closes_with_no_input_keeps_directives_waiting() {
    let mut pi = PiOffice::open(trust_question).await;
    let agent = pi.start_agent(true, None).await;
    pi.wait_for_hook(&agent, |hook| hook["ask_open"] == true)
        .await;
    let sender = pi.sender_over(&agent).await;
    let answer = sender.send(&agent, "directive-000").await;
    assert_eq!(answer["result"]["delivery"], "waiting", "{answer}");

    pi.close_question();

    pi.assert_nothing_typed_for(NOTHING_MORE_WAIT).await;
    pi.office.serving.stop().await;
}

fn sleeping_options() -> ServerOptions {
    ServerOptions {
        idle_sleep_tick: Duration::from_millis(50),
        idle_sleep_minute: MINUTE,
        ..ServerOptions::default()
    }
}

#[tokio::test]
async fn with_the_channel_off_a_pi_agent_with_a_question_is_refused_sleep_but_another_cli_is_not() {
    let mut pi = PiOffice::open_with(sleeping_options(), trust_question).await;
    pi.office.clis.add(
        "plain-cli",
        "printf 'Trust project folder?\\r\\n  1. Yes, trust this folder\\r\\n  2. No\\r\\n'; sleep 60",
    );
    let pi_agent = pi.start_agent(false, None).await;
    let plain = pi
        .client
        .create_agent(&pi.office, "Bob", "plain-cli", None)
        .await;
    pi.client.start(&plain).await;
    pi.client
        .wait_for_status(&pi_agent, "waiting_for_input")
        .await;
    pi.client.wait_for_status(&plain, "waiting_for_input").await;
    pi.client
        .set_setting("idle_sleep_minutes", IDLE_MINUTES)
        .await;

    pi.client.wait_for_status(&plain, "asleep").await;
    tokio::time::sleep(NOTHING_MORE_WAIT).await;
    assert_eq!(pi.client.status_of(&pi_agent).await, "waiting_for_input");
    pi.office.serving.stop().await;
}

#[tokio::test]
async fn with_the_channel_on_an_arrow_key_does_not_make_a_pi_agent_sleepable_until_the_hold_closes()
{
    let mut pi = PiOffice::open_with(sleeping_options(), trust_question).await;
    let agent = pi.start_agent(true, None).await;
    pi.wait_for_hook(&agent, |hook| hook["ask_open"] == true)
        .await;
    pi.client.dismiss_needs_you(&agent).await;
    pi.client
        .set_setting("idle_sleep_minutes", IDLE_MINUTES)
        .await;
    pi.person_types(&agent, ARROW_DOWN).await;
    pi.wait_for_hook(&agent, |hook| hook["ask_open"] == false)
        .await;
    // Enter ends the unsent line that an arrow key leaves (0018/FR-002 e), so
    // only the hold keeps the agent awake.
    pi.person_types(&agent, ENTER).await;

    // Five idle minutes pass in half a second, three times over.
    tokio::time::sleep(Duration::from_millis(2000)).await;
    assert_eq!(pi.client.status_of(&agent).await, "waiting_for_input");

    // A report that is not blocked after the input closes the hold.
    pi.close_question();
    pi.client.wait_for_status(&agent, "asleep").await;
    pi.office.serving.stop().await;
}

#[tokio::test]
async fn a_pi_agent_at_its_idle_editor_sleeps_as_before() {
    let mut pi = PiOffice::open_with(sleeping_options(), |script, _| {
        script.reporting_at_start(&["idle"])
    })
    .await;
    let agent = pi.start_agent(true, None).await;
    pi.client.wait_for_status(&agent, "waiting_for_input").await;
    pi.client
        .set_setting("idle_sleep_minutes", IDLE_MINUTES)
        .await;

    pi.client.wait_for_status(&agent, "asleep").await;
    pi.office.serving.stop().await;
}
