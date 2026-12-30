// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! A server with fake CLIs, and a client that numbers its own requests.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::time::{Duration, Instant};

use agent_application::common::interfaces::SleepGate;
use kernel::AgentId;
use office_harnessd::bootstrap::LoginSetup;
use office_harnessd::bridges::{NotHiddenReason, Protection};
use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use tempfile::TempDir;

use super::fake_cli::FakeClis;
use super::running_office::{
    CrashImage, ServingOffice, serve_again_with, serve_office_with, stop_normally,
};
use super::wire_client::{WireClient, archive_request};

const QUIET_PERIOD_MS: u64 = 400;
/// Generous, because a wait returns as soon as its condition holds: a cold
/// CI runner can take more than 20 s for the first helper process.
const WAIT_LIMIT: Duration = Duration::from_secs(60);
const POLL: Duration = Duration::from_millis(25);
/// A person's Enter alone, as `terminal.input` takes it in base64.
const PERSON_ENTER: &str = "DQ==";
/// A typing pause that no test outlasts, so the text that a person's input
/// holds back stays in the queue.
pub const ENDLESS_TYPING_PAUSE: Duration = Duration::from_secs(3600);
/// Why the office does not put an agent with a filled queue to sleep.
pub const QUEUE_KEEPS_AWAKE: &str = "a directive, a report, or an answer waits in its queue";
/// A batch file's `echo` ends the value with a line ending; a shell's `printf`
/// does not.
const LINE_ENDINGS: [char; 2] = ['\r', '\n'];

/// How the server of an office ends before it starts again on the same data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leave {
    /// The stop path: the agents are interrupted and the entries kept.
    Normally,
    /// As a kill leaves the data folder (see `CrashImage`).
    ByCrash,
}

/// A child writes the script, so no fork of this process holds it open.
fn write_shim_that_cannot_hide(program: &Path) {
    let code = office_harnessd::confine::cause::Cause::NamespacesOff.exit_code();
    let written = std::process::Command::new("sh")
        .args([
            "-c",
            "printf '#!/bin/sh\\nexit %s\\n' \"$1\" > \"$0\" && chmod 700 \"$0\"",
        ])
        .arg(program)
        .arg(code.to_string())
        .status()
        .expect("script");
    assert!(written.success());
}

pub struct Office {
    pub serving: ServingOffice,
    pub clis: FakeClis,
    pub work_folder: TempDir,
    /// Where the fake CLIs write what they received.
    pub records: TempDir,
}

impl Office {
    pub async fn open() -> Self {
        Self::open_with(FakeClis::new()).await
    }

    pub async fn open_with(clis: FakeClis) -> Self {
        Self::open_with_options(clis, ServerOptions::default()).await
    }

    pub async fn open_with_options(clis: FakeClis, options: ServerOptions) -> Self {
        Self::open_with_options_and_quiet_period(clis, options, QUIET_PERIOD_MS).await
    }

    /// An office on a system that cannot hide the private files (0080): its
    /// shim answers the probe as one there does, so sessions and helpers
    /// start without it. A test compares a session with it.
    pub async fn open_without_hiding(clis: FakeClis) -> Self {
        let records = tempfile::tempdir().expect("records");
        let shim = records.path().join("cannot-hide");
        write_shim_that_cannot_hide(&shim);
        let login = LoginSetup {
            session_shim: Some(shim),
            ..clis.login_setup()
        };
        let serving =
            serve_office_with(ServerOptions::default(), login, Some(QUIET_PERIOD_MS)).await;
        Self {
            serving,
            clis,
            work_folder: tempfile::tempdir().expect("work folder"),
            records,
        }
    }

    /// An office whose agents count as waiting after `quiet_period_ms` of
    /// silence, for a test that must not depend on the runner's scheduling.
    pub async fn open_with_quiet_period(clis: FakeClis, quiet_period_ms: u64) -> Self {
        Self::open_with_options_and_quiet_period(clis, ServerOptions::default(), quiet_period_ms)
            .await
    }

    pub async fn open_with_options_and_quiet_period(
        clis: FakeClis,
        options: ServerOptions,
        quiet_period_ms: u64,
    ) -> Self {
        let serving = serve_office_with(options, clis.login_setup(), Some(quiet_period_ms)).await;
        Self {
            serving,
            clis,
            work_folder: tempfile::tempdir().expect("work folder"),
            records: tempfile::tempdir().expect("records"),
        }
    }

    /// Ends the server the way `how` says and starts it again on the same
    /// data, with the same fake CLIs and records; `edit` changes the database
    /// file between the end and the start, as the wait of hours or minutes
    /// would have. Drop every client first.
    pub async fn restart_editing(
        self,
        how: Leave,
        options: ServerOptions,
        edit: impl FnOnce(&Path),
    ) -> Self {
        let Self {
            serving,
            clis,
            work_folder,
            records,
        } = self;
        let login = clis.login_setup();
        let serving = match how {
            Leave::Normally => {
                let stopped = Box::pin(stop_normally(serving)).await;
                edit(&stopped.config.database_path());
                Box::pin(serve_again_with(stopped, login, options)).await
            }
            Leave::ByCrash => {
                let image = CrashImage::of(&serving.office);
                drop(serving.stop().await);
                edit(&image.config.database_path());
                Box::pin(image.serve(login, options)).await
            }
        };
        Self {
            serving,
            clis,
            work_folder,
            records,
        }
    }

    /// Why the office would not put the agent to sleep now, whatever its idle
    /// time is, or `None` when it would.
    pub fn sleep_refusal(&self, agent_id: &str) -> Option<String> {
        self.serving
            .office
            .services
            .agent
            .sleep_gate
            .blocking_reason_except_idle(AgentId::from_str(agent_id).expect("agent id"))
    }

    /// Waits until the office knows how the running session started. Until
    /// then the shim of the session has its pid file in the hooks folder
    /// (0080 D3), beside the files that a test counts there.
    pub async fn wait_for_start_status(&self) {
        let confinement = &self.serving.office.services.confinement;
        let not_known_yet = Protection::NotHidden(NotHiddenReason::CheckTimedOut);
        wait_for("the status of the start", || {
            confinement
                .running()
                .iter()
                .any(|(_, protection)| *protection != not_known_yet)
                .then_some(())
        })
        .await;
    }

    pub async fn client(&self) -> Client {
        let wire =
            WireClient::authenticate_ok(self.serving.office.port, &self.serving.office.token())
                .await;
        Client::new(wire)
    }

    pub fn work_path(&self) -> &str {
        self.work_folder.path().to_str().expect("utf-8 path")
    }

    pub fn records_path(&self) -> &Path {
        self.records.path()
    }
}

pub struct Client {
    pub wire: WireClient,
    next_id: u32,
    /// Answers that arrived before the test asked for them: the server
    /// answers concurrent requests in any order, so a skipped answer is
    /// kept here instead of being dropped.
    answered: HashMap<u32, Value>,
    /// The agents that reported `working` since this client last changed
    /// something. Under load that status is over before a wait looks. The
    /// next change and each wait forget it, so a later wait never takes an
    /// old report.
    has_worked: HashSet<String>,
}

impl Client {
    #[must_use]
    pub fn new(wire: WireClient) -> Self {
        Self {
            wire,
            next_id: 1,
            answered: HashMap::new(),
            has_worked: HashSet::new(),
        }
    }

    /// Sends a request and returns its answer, skipping events that arrive
    /// first.
    pub async fn ask(&mut self, kind: &str, fields: Value) -> Value {
        let id = self.send(kind, fields).await;
        self.answer_of(id).await
    }

    /// Archives an agent as the person does: the first request names no set,
    /// the stale answer carries the current one, and the second request
    /// confirms it. Returns the answer of the archive, or the first answer
    /// when it was not a stale one.
    pub async fn archive(&mut self, agent_id: &str) -> Value {
        let first = self.ask_archive(agent_id, &Value::Null).await;
        match first["error"]["fields"].as_object() {
            Some(current) if current.contains_key("agent_ids") => {
                self.ask_archive(agent_id, &Value::Object(current.clone()))
                    .await
            }
            _ => first,
        }
    }

    /// Asks the question of an archive, then sends its confirm and returns
    /// the id of that request without waiting for the answer, for a test that
    /// stops the server in between.
    pub async fn begin_archive(&mut self, agent_id: &str) -> u32 {
        let question = self.ask_archive(agent_id, &Value::Null).await;
        let current = question["error"]["fields"].clone();
        assert!(
            current.is_object(),
            "the stale answer names the set: {question}"
        );
        self.send("agent.archive", archive_fields(agent_id, &current))
            .await
    }

    async fn ask_archive(&mut self, agent_id: &str, current: &Value) -> Value {
        self.ask("agent.archive", archive_fields(agent_id, current))
            .await
    }

    /// Sends a request without waiting for its answer.
    pub async fn send(&mut self, kind: &str, fields: Value) -> u32 {
        match (kind, fields["agent_id"].as_str()) {
            // A start leaves the reports of agents started before it.
            ("agent.start", Some(agent_id)) => {
                self.has_worked.remove(agent_id);
            }
            ("agent.list", _) => {}
            _ => self.has_worked.clear(),
        }
        let id = self.next_id;
        self.next_id += 1;
        let mut body = fields;
        body["id"] = json!(id);
        body["type"] = json!(kind);
        self.wire.send_text(&body.to_string()).await;
        id
    }

    pub async fn answer_of(&mut self, id: u32) -> Value {
        if let Some(answer) = self.answered.remove(&id) {
            return answer;
        }
        loop {
            let message = self.receive().await;
            let answer_id = message["id"]
                .as_u64()
                .and_then(|found| u32::try_from(found).ok());
            match answer_id {
                Some(found) if found == id => return message,
                Some(found) => {
                    self.answered.insert(found, message);
                }
                None => {}
            }
        }
    }

    /// The next message of the server.
    async fn receive(&mut self) -> Value {
        let message = self.wire.receive_json().await;
        if message["type"] == "agent.status"
            && message["status"] == "working"
            && let Some(agent_id) = message["agent_id"].as_str()
        {
            self.has_worked.insert(agent_id.to_owned());
        }
        message
    }

    /// Reads events until one of the type `kind` arrives. Answers that turn
    /// up meanwhile are kept for `answer_of`.
    pub async fn next_event(&mut self, kind: &str) -> Value {
        loop {
            let message = self.receive().await;
            if message["type"] == kind {
                return message;
            }
            if let Some(found) = message["id"].as_u64().and_then(|id| u32::try_from(id).ok()) {
                self.answered.insert(found, message);
            }
        }
    }

    /// Creates an agent in the office's work folder and returns its id.
    pub async fn create_agent(
        &mut self,
        office: &Office,
        name: &str,
        command: &str,
        additions: Option<Value>,
    ) -> String {
        let mut fields =
            json!({"name": name, "command": command, "working_folder": office.work_path()});
        if let Some(additions) = additions {
            fields["additions"] = additions;
        }
        let answer = self.ask("agent.create", fields).await;
        assert_eq!(answer["ok"], true, "{answer}");
        answer["result"]["id"].as_str().expect("id").to_owned()
    }

    pub async fn start(&mut self, agent_id: &str) -> Value {
        let answer = self.ask("agent.start", json!({"agent_id": agent_id})).await;
        assert_eq!(answer["ok"], true, "{answer}");
        answer["result"].clone()
    }

    pub async fn sessions(&mut self, agent_id: &str) -> Vec<Value> {
        let answer = self
            .ask("session.list", json!({"agent_id": agent_id}))
            .await;
        assert_eq!(answer["ok"], true, "{answer}");
        answer["result"].as_array().expect("sessions").clone()
    }

    /// Waits until the last session of the agent has ended: its exit has been
    /// handled, so the hook secrets of the agent are gone by then.
    pub async fn wait_for_session_end(&mut self, agent_id: &str) {
        let deadline = Instant::now() + WAIT_LIMIT;
        loop {
            let sessions = self.sessions(agent_id).await;
            if sessions
                .first()
                .is_some_and(|session| !session["ended_at"].is_null())
            {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "timed out waiting for the session end: {sessions:?}"
            );
            tokio::time::sleep(POLL).await;
        }
    }

    pub async fn status_of(&mut self, agent_id: &str) -> String {
        let listed = self.ask("agent.list", json!({})).await;
        listed["result"]
            .as_array()
            .expect("agents")
            .iter()
            .find(|agent| agent["id"] == agent_id)
            .and_then(|agent| agent["status"].as_str())
            .expect("the agent is listed")
            .to_owned()
    }

    /// Waits until the agent has the status `wanted`. A wait for `working`
    /// also ends when the agent has already reported it.
    pub async fn wait_for_status(&mut self, agent_id: &str, wanted: &str) {
        let deadline = Instant::now() + WAIT_LIMIT;
        loop {
            let status = self.status_of(agent_id).await;
            let has_worked = wanted == "working" && self.has_worked.contains(agent_id);
            if status == wanted || has_worked {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "the agent never became {wanted}, it is {status}"
            );
            tokio::time::sleep(POLL).await;
        }
        self.has_worked.remove(agent_id);
    }

    /// The Briefing section once it shows the briefing that the agent has. A
    /// briefing passed as start instructions shows some seconds after the
    /// start, when its CLI can no longer refuse it (0106/FR-003).
    pub async fn wait_for_given_briefing(&mut self, agent_id: &str) -> Value {
        self.wait_for_briefing_given_since(agent_id, 0).await
    }

    /// As [`Self::wait_for_given_briefing`], and not one from before
    /// `since_millis`, such as the same text of an earlier start.
    pub async fn wait_for_briefing_given_since(
        &mut self,
        agent_id: &str,
        since_millis: i64,
    ) -> Value {
        let deadline = Instant::now() + WAIT_LIMIT;
        loop {
            let view = self
                .ask("agent.briefing.get", json!({"agent_id": agent_id}))
                .await;
            let given_at = view["result"]["given_at"].as_i64();
            if view["result"]["state"] == "briefed" && given_at >= Some(since_millis) {
                return view["result"].clone();
            }
            assert!(Instant::now() < deadline, "no given briefing: {view}");
            tokio::time::sleep(POLL).await;
        }
    }

    /// What the Briefing section of the agent shows now.
    pub async fn briefing_section(&mut self, agent_id: &str) -> Value {
        let view = self
            .ask("agent.briefing.get", json!({"agent_id": agent_id}))
            .await;
        assert_eq!(view["ok"], true, "{view}");
        view["result"].clone()
    }

    /// Presses Enter as a person, who then counts as typing for the typing
    /// pause: the office types nothing, and no text waits at the input line.
    pub async fn press_enter(&mut self, agent_id: &str) {
        let typed = self
            .ask(
                "terminal.input",
                json!({"agent_id": agent_id, "data": PERSON_ENTER}),
            )
            .await;
        assert_eq!(typed["ok"], true, "{typed}");
    }

    /// Stores one office setting and asserts that the server took it.
    pub async fn set_setting(&mut self, key: &str, value: &str) {
        let answer = self
            .ask("settings.set", json!({"key": key, "value": value}))
            .await;
        assert_eq!(answer["ok"], true, "{answer}");
    }

    /// Waits for the agent's Needs you item, which every new `waiting for
    /// input` brings, and dismisses it.
    pub async fn dismiss_needs_you(&mut self, agent_id: &str) {
        let deadline = Instant::now() + WAIT_LIMIT;
        loop {
            let listed = self.ask("needs_you.list", json!({})).await;
            let has_item = listed["result"]["items"]
                .as_array()
                .expect("items")
                .iter()
                .any(|item| item["agent_id"] == agent_id);
            if has_item {
                let dismissed = self
                    .ask("needs_you.dismiss", json!({"agent_id": agent_id}))
                    .await;
                if dismissed["ok"] == true {
                    return;
                }
                // Text that reached the terminal since the list ended that
                // wait and its item; the next wait brings another one.
                assert_eq!(error_text(&dismissed).0, "not_found", "{dismissed}");
            }
            assert!(
                Instant::now() < deadline,
                "no Needs you item for {agent_id}"
            );
            tokio::time::sleep(POLL).await;
        }
    }
}

/// The fields of an `agent.archive` request for the set that `current` names.
fn archive_fields(agent_id: &str, current: &Value) -> Value {
    let mut fields = archive_request(agent_id, current);
    fields.as_object_mut().expect("an object").remove("type");
    fields
}

/// The additions that the first session of a test starts with.
pub fn first_additions() -> Value {
    json!({
        "flags": ["--first"],
        "env": [{"name": "OFFICE_KEY", "value": "one"}],
        "startup_prompt": "prompt one",
    })
}

/// The additions that an edit gives, for the next session.
pub fn second_additions() -> Value {
    json!({
        "flags": ["--second"],
        "env": [{"name": "OFFICE_KEY", "value": "two"}],
        "startup_prompt": "prompt two",
    })
}

pub fn error_text(answer: &Value) -> (&str, &str) {
    (
        answer["error"]["code"].as_str().expect("code"),
        answer["error"]["message"].as_str().expect("message"),
    )
}

/// The sweep settles the processes of a session at the same time, and the end
/// of the CLI takes the helper of its PID namespace with it. The helper is then
/// "ended" or, when the CLI went first, "not running", so an `ended` finding of
/// the plan counts one process or two.
pub fn finding_matches(actual: &Value, expected: &Value) -> bool {
    match expected["ended"].as_u64() {
        Some(most) => (1..=most).any(|count| *actual == json!({ "ended": count })),
        None => actual == expected,
    }
}

/// Waits until `check` gives a value.
pub async fn wait_for<T>(what: &str, mut check: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + WAIT_LIMIT;
    loop {
        if let Some(found) = check() {
            return found;
        }
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        tokio::time::sleep(POLL).await;
    }
}

/// What one fake CLI start wrote: its arguments, one in each line, and the
/// value of `OFFICE_KEY`.
#[derive(Debug, PartialEq, Eq)]
pub struct Record {
    pub arguments: Vec<String>,
    pub key: String,
}

/// The fake script body that writes a `Record` and then runs `rest`. The
/// arguments file comes last, so its existence means the record is whole: a
/// redirect creates an empty file before it writes, so the test would read a
/// record without arguments at that instant; the write goes to a temporary
/// name that is renamed into place when whole.
#[cfg(unix)]
pub fn recording_body(records: &Path, rest: &str) -> String {
    let folder = records.display();
    format!(
        "printf '%s' \"$OFFICE_KEY\" > {folder}/key-$unique\nprintf '%s\\n' \"$@\" > {folder}/partial-$unique && mv {folder}/partial-$unique {folder}/args-$unique\n{rest}"
    )
}

/// As on Unix, for a batch file. A batch file has no process id, so a random
/// number names the record; `%RANDOM%` repeats within one second, so the
/// number is claimed with `mkdir`, which fails when another run holds it, and
/// a taken number is drawn again. It writes each argument on its own line to a
/// temporary file and moves that file into place, so the arguments file
/// appears whole, empty when the start has no arguments (the loop then writes
/// nothing, and a missing file would hide the start). A redirection comes
/// first in each command, so a digit that ends a value is never read as a
/// handle number.
#[cfg(windows)]
pub fn recording_body(records: &Path, rest: &str) -> String {
    let folder = records.display();
    format!(
        ":pick_record\nset RECORD=%RANDOM%%RANDOM%\nmkdir \"{folder}\\claim-%RECORD%\" 2>nul || goto pick_record\n>\"{folder}\\key-%RECORD%\" echo %OFFICE_KEY%\n>\"{folder}\\partial-%RECORD%\" type nul\nfor %%a in (%*) do >>\"{folder}\\partial-%RECORD%\" echo %%a\nmove /y \"{folder}\\partial-%RECORD%\" \"{folder}\\args-%RECORD%\" >nul\n{rest}"
    )
}

/// The records so far, oldest first.
pub fn records_of(records: &Path) -> Vec<Record> {
    let mut files: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(records)
        .expect("records folder")
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("args-"))
        .map(|entry| {
            (
                entry
                    .metadata()
                    .and_then(|meta| meta.modified())
                    .expect("mtime"),
                entry.path(),
            )
        })
        .collect();
    files.sort();
    files
        .into_iter()
        .map(|(_, path)| {
            let pid = path
                .file_name()
                .expect("name")
                .to_string_lossy()
                .replace("args-", "");
            Record {
                arguments: std::fs::read_to_string(&path)
                    .expect("arguments")
                    .lines()
                    .map(str::to_owned)
                    .collect(),
                key: std::fs::read_to_string(records.join(format!("key-{pid}")))
                    .expect("key")
                    .trim_end_matches(LINE_ENDINGS)
                    .to_owned(),
            }
        })
        .collect()
}

pub async fn wait_for_records(records: &Path, count: usize) -> Vec<Record> {
    let deadline = Instant::now() + WAIT_LIMIT;
    loop {
        let found = records_of(records);
        if found.len() >= count {
            return found;
        }
        assert!(
            Instant::now() < deadline,
            "timed out waiting for {count} fake CLI records; the folder holds {:?}",
            record_folder_names(records)
        );
        tokio::time::sleep(POLL).await;
    }
}

/// The file names in the records folder, so a timeout says how far the fake
/// script got.
fn record_folder_names(records: &Path) -> Vec<String> {
    std::fs::read_dir(records)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect()
}
