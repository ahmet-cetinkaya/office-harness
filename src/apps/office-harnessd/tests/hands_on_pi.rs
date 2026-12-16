// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! 0053 T8 hands-on run with the real `pi` (D11): SC-002, SC-003 (20
//! turns), SC-004 (the trust question and an extension dialog), and SC-006
//! (task names in Pi's session store, which `/resume` lists). Pi runs in a
//! scratch home with a local stub model that this test serves, so no
//! account, key, or configuration of the person is read. It needs `pi` and
//! `node` on the `PATH` of the test, so it is ignored by default:
//!
//! `cargo test -p office-harnessd --test hands_on_pi -- --ignored --test-threads=1`

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use support::fake_cli::FakeClis;
use support::lead::start_lead_over;
use support::office_client::{Client, Office, wait_for};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::{TcpListener, TcpStream};

const QUIET_PERIOD_MS: u64 = 400;
const POLL: Duration = Duration::from_millis(25);
/// A real Pi starts in well under this time on a warm machine.
const START_LIMIT: Duration = Duration::from_secs(30);
/// The exact status shows within a second of the report (SC-003).
const REPORT_LIMIT: Duration = Duration::from_secs(1);
/// How long the test watches to see that nothing more happens.
const NOTHING_MORE_WAIT: Duration = Duration::from_millis(1500);
/// The stub sends its answer one word at a time with this pause, so that a
/// turn stays working long enough to be seen.
const WORD_PAUSE: Duration = Duration::from_millis(300);
const ANSWER_WORDS: [&str; 3] = ["Stub", "answer", "one."];
const TURN_COUNT: usize = 20;
/// "say ok" and Enter, base64 as the terminal input request takes it.
const PROMPT: &str = "c2F5IG9rDQ==";
const ENTER: &str = "DQ==";
/// Ctrl+C, which clears Pi's editor.
const CLEAR_EDITOR: &str = "Aw==";
/// "/flavor" and Enter: the command of the scratch extension's dialog.
const FLAVOR_COMMAND: &str = "L2ZsYXZvcg0=";
const STARTUP_PROMPT: &str = "review the readme";
const TASK_TEXT: &str = "fix the login form";
const TASK_NAME: &str = "web fix login";
const PI_PROGRAM: &str = "pi";
const NODE_PROGRAM: &str = "node";
/// The stub model, as Pi's `models.json` declares a custom provider.
const PROVIDER: &str = "stub";
const MODEL: &str = "stub-1";
/// A Pi extension whose command `/flavor` shows a select dialog, which
/// reports itself as a question.
const FLAVOR_EXTENSION: &str = r#"export default function (pi) {
  pi.registerCommand("flavor", {
    description: "pick a flavor",
    handler: async (_args, ctx) => {
      const flavor = await ctx.ui.select("Pick a flavor", ["Vanilla", "Chocolate"]);
      ctx.ui.notify(`flavor ${flavor}`, "info");
    },
  });
}
"#;

/// A model server on the loopback address that answers every chat request
/// with the same short streamed answer, and counts the requests.
struct StubModel {
    port: u16,
    record: Arc<StubRecord>,
}

/// What the stub model saw: the chat requests, and when it sent the end of
/// its last answer.
#[derive(Default)]
struct StubRecord {
    requests: AtomicUsize,
    last_answer_end: Mutex<Option<Instant>>,
}

impl StubModel {
    async fn serve() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("stub port");
        let port = listener.local_addr().expect("stub address").port();
        let record = Arc::new(StubRecord::default());
        let shared = Arc::clone(&record);
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                tokio::spawn(answer(stream, Arc::clone(&shared)));
            }
        });
        Self { port, record }
    }

    fn requests(&self) -> usize {
        self.record.requests.load(Ordering::SeqCst)
    }

    fn last_answer_end(&self) -> Instant {
        self.record
            .last_answer_end
            .lock()
            .expect("stub record")
            .expect("an answer ended")
    }
}

/// Reads one request and answers it: a chat request with the streamed
/// answer, anything else with an empty object. The connection then closes.
async fn answer(mut stream: TcpStream, record: Arc<StubRecord>) {
    let Some(head) = read_request(&mut stream).await else {
        return;
    };
    if !head.starts_with("POST") {
        let _ = stream
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}")
            .await;
        return;
    }
    record.requests.fetch_add(1, Ordering::SeqCst);
    let header = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n";
    if stream.write_all(header.as_bytes()).await.is_err() {
        return;
    }
    for word in ANSWER_WORDS {
        let chunk = json!({"id": "c1", "object": "chat.completion.chunk", "created": 1, "model": MODEL,
            "choices": [{"index": 0, "delta": {"role": "assistant", "content": format!("{word} ")}, "finish_reason": null}]});
        if stream
            .write_all(format!("data: {chunk}\n\n").as_bytes())
            .await
            .is_err()
        {
            return;
        }
        tokio::time::sleep(WORD_PAUSE).await;
    }
    let stop = json!({"id": "c1", "object": "chat.completion.chunk", "created": 1, "model": MODEL,
        "choices": [{"index": 0, "delta": {}, "finish_reason": "stop"}],
        "usage": {"prompt_tokens": 5, "completion_tokens": 3, "total_tokens": 8}});
    let _ = stream
        .write_all(format!("data: {stop}\n\ndata: [DONE]\n\n").as_bytes())
        .await;
    *record.last_answer_end.lock().expect("stub record") = Some(Instant::now());
}

/// Reads the head and the body of one request, and returns the head.
async fn read_request(stream: &mut TcpStream) -> Option<String> {
    let mut received = Vec::new();
    let mut buffer = [0_u8; 8192];
    loop {
        let count = stream.read(&mut buffer).await.ok()?;
        if count == 0 {
            return None;
        }
        received.extend_from_slice(&buffer[..count]);
        let text = String::from_utf8_lossy(&received);
        let Some(end) = text.find("\r\n\r\n") else {
            continue;
        };
        let head = text[..end].to_owned();
        let body_length = head
            .lines()
            .find_map(|line| {
                let (name, value) = line.split_once(':')?;
                name.eq_ignore_ascii_case("content-length")
                    .then(|| value.trim().parse::<usize>().ok())?
            })
            .unwrap_or(0);
        if received.len() >= end + 4 + body_length {
            return Some(head);
        }
    }
}

/// The folder of `program` on the `PATH` of the test.
fn folder_of(program: &str) -> PathBuf {
    let path = std::env::var_os("PATH").expect("a PATH");
    std::env::split_paths(&path)
        .map(|folder| folder.join(program))
        .find(|candidate| candidate.is_file())
        .unwrap_or_else(|| panic!("{program} is not on the PATH"))
}

fn write_file(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("a parent")).expect("folder");
    fs::write(path, text).expect("file");
}

/// The fake CLIs' scratch home, with Pi set up to use the stub model and
/// the scratch extension, and a `pi` on the login `PATH` that runs the real
/// one with `node` and nothing else of the test's `PATH`.
fn scratch_pi(stub: &StubModel) -> FakeClis {
    let clis = FakeClis::new();
    let agent_folder = clis.home_folder().join(".pi").join("agent");
    let models = json!({"providers": {PROVIDER: {
        "baseUrl": format!("http://127.0.0.1:{}/v1", stub.port),
        "api": "openai-completions",
        "apiKey": "scratch",
        "models": [{"id": MODEL, "name": "Stub", "contextWindow": 8000, "maxTokens": 1000}],
    }}});
    write_file(&agent_folder.join("models.json"), &models.to_string());
    let real_pi = fs::canonicalize(folder_of(PI_PROGRAM)).expect("pi");
    let node_folder = folder_of(NODE_PROGRAM)
        .parent()
        .expect("node folder")
        .to_path_buf();
    clis.add_raw(
        PI_PROGRAM,
        &format!(
            "export PATH=\"{}:$PATH\"\nPI_OFFLINE=1 exec \"{}\" \"$@\"",
            node_folder.display(),
            real_pi.display()
        ),
    );
    let version = scratch_version(&clis);
    let settings = json!({"defaultProvider": PROVIDER, "defaultModel": MODEL,
        "defaultProjectTrust": "ask",
        "lastChangelogVersion": version});
    write_file(&agent_folder.join("settings.json"), &settings.to_string());
    write_file(
        &agent_folder.join("extensions").join("flavor.js"),
        FLAVOR_EXTENSION,
    );
    clis
}

/// The version of Pi, asked through the scratch `pi` with only the scratch
/// home in its environment, as the office asks it.
fn scratch_version(clis: &FakeClis) -> String {
    let home = clis.home_folder();
    let output = std::process::Command::new(clis.tool_folder().join(PI_PROGRAM))
        .arg("--version")
        .env_clear()
        .env("HOME", &home)
        .current_dir(&home)
        .output()
        .expect("pi --version");
    assert!(output.status.success(), "pi --version: {output:?}");
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

async fn open_office(stub: &StubModel) -> Office {
    let options = ServerOptions {
        person_typing_pause: Duration::from_secs(1),
        ..ServerOptions::default()
    };
    Office::open_with_options_and_quiet_period(scratch_pi(stub), options, QUIET_PERIOD_MS).await
}

/// The session file that Pi stored for `cli_session_id`, under the scratch
/// home's session folders.
fn session_file_of(office: &Office, cli_session_id: &str) -> Option<PathBuf> {
    let suffix = format!("_{cli_session_id}.jsonl");
    session_files(office)
        .into_iter()
        .find(|path| path.to_string_lossy().ends_with(&suffix))
}

fn session_files(office: &Office) -> Vec<PathBuf> {
    let root = office
        .clis
        .home_folder()
        .join(".pi")
        .join("agent")
        .join("sessions");
    let mut found = Vec::new();
    for folder in fs::read_dir(root).into_iter().flatten().flatten() {
        for file in fs::read_dir(folder.path()).into_iter().flatten().flatten() {
            found.push(file.path());
        }
    }
    found
}

fn lines_of(file: &Path) -> Vec<Value> {
    fs::read_to_string(file)
        .expect("session file")
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect()
}

/// The texts that the person (or the office) submitted in the session.
fn user_texts(file: &Path) -> Vec<String> {
    lines_of(file)
        .iter()
        .filter(|line| line["message"]["role"] == "user")
        .map(|line| text_of(&line["message"]["content"]))
        .collect()
}

/// The text of a message's content: a string, or the text parts of a list.
fn text_of(content: &Value) -> String {
    if let Some(text) = content.as_str() {
        return text.to_owned();
    }
    content
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|part| part["text"].as_str())
        .collect()
}

fn stored_name(file: &Path) -> Option<String> {
    lines_of(file)
        .iter()
        .find(|line| line["type"] == "session_info")
        .and_then(|line| line["name"].as_str().map(str::to_owned))
}

/// Everything the office's terminals received, as one text.
fn terminal_output(office: &Office) -> String {
    fs::read_dir(office.serving.office.config.output_folder_path())
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| {
            String::from_utf8_lossy(&fs::read(entry.path()).unwrap_or_default()).into_owned()
        })
        .collect()
}

async fn type_in(client: &mut Client, agent: &str, data: &str) {
    let typed = client
        .ask("terminal.input", json!({"agent_id": agent, "data": data}))
        .await;
    assert_eq!(typed["ok"], true, "{typed}");
}

async fn hook_of(client: &mut Client, agent: &str) -> Value {
    let listed = client.ask("agent.list", json!({})).await;
    listed["result"]
        .as_array()
        .expect("agents")
        .iter()
        .find(|entry| entry["id"] == agent)
        .map(|entry| entry["hook"].clone())
        .expect("the agent is listed")
}

async fn wait_until(what: &str, limit: Duration, mut done: impl AsyncFnMut() -> bool) {
    let deadline = Instant::now() + limit;
    while !done().await {
        assert!(
            Instant::now() < deadline,
            "{what} did not happen within {limit:?}"
        );
        tokio::time::sleep(POLL).await;
    }
}

async fn wait_for_status_within(client: &mut Client, agent: &str, wanted: &str, limit: Duration) {
    wait_until(&format!("status {wanted}"), limit, async || {
        client.status_of(agent).await == wanted
    })
    .await;
}

async fn wait_for_ask(client: &mut Client, agent: &str, open: bool) {
    wait_until(&format!("ask_open {open}"), START_LIMIT, async || {
        hook_of(client, agent).await["ask_open"] == open
    })
    .await;
}

/// One turn: the prompt is submitted, the status is working within a
/// second, and waiting for input again when the answer ends; both exact.
async fn run_turn(client: &mut Client, stub: &StubModel, agent: &str, turn: usize) {
    type_in(client, agent, PROMPT).await;
    wait_for_status_within(client, agent, "working", REPORT_LIMIT).await;
    assert_eq!(
        hook_of(client, agent).await["source"],
        "exact",
        "turn {turn}"
    );
    wait_for_status_within(client, agent, "waiting_for_input", START_LIMIT).await;
    let after_the_answer = stub.last_answer_end().elapsed();
    assert!(
        after_the_answer <= REPORT_LIMIT + POLL,
        "turn {turn}: waiting for input showed {after_the_answer:?} after the answer"
    );
    assert_eq!(
        hook_of(client, agent).await["source"],
        "exact",
        "turn {turn}"
    );
}

async fn cli_session_id_of(client: &mut Client, agent: &str) -> String {
    let sessions = client.sessions(agent).await;
    sessions[0]["cli_session_id"]
        .as_str()
        .expect("a recorded id")
        .to_owned()
}

/// SC-002 and SC-003: a session starts on the id that the office recorded,
/// 20 turns show working and waiting for input from Pi's own reports, and a
/// continue from the session list goes on in the same stored session.
#[tokio::test]
#[ignore = "runs the real pi with a scratch home and a stub model"]
async fn a_real_pi_answers_twenty_turns_exactly_and_continues_its_own_session() {
    let stub = StubModel::serve().await;
    let office = open_office(&stub).await;
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", PI_PROGRAM, None).await;
    client.start(&agent).await;
    wait_for_status_within(&mut client, &agent, "waiting_for_input", START_LIMIT).await;

    for turn in 1..=TURN_COUNT {
        run_turn(&mut client, &stub, &agent, turn).await;
    }
    assert_eq!(stub.requests(), TURN_COUNT);
    let id = cli_session_id_of(&mut client, &agent).await;
    let file = session_file_of(&office, &id).expect("Pi stored the office's id");
    assert_eq!(lines_of(&file)[0]["id"], id.as_str());
    assert_eq!(user_texts(&file).len(), TURN_COUNT);

    let stopped = client.ask("agent.stop", json!({"agent_id": agent})).await;
    assert_eq!(stopped["ok"], true, "{stopped}");
    let session = client.sessions(&agent).await[0]["id"]
        .as_str()
        .expect("session")
        .to_owned();
    let continued = client
        .ask("session.continue", json!({"session_id": session}))
        .await;
    assert_eq!(continued["ok"], true, "{continued}");
    wait_for_status_within(&mut client, &agent, "waiting_for_input", START_LIMIT).await;
    run_turn(&mut client, &stub, &agent, TURN_COUNT + 1).await;
    assert_eq!(user_texts(&file).len(), TURN_COUNT + 1);
    assert_eq!(
        session_files(&office).len(),
        1,
        "a continue made a new session"
    );
    office.serving.stop().await;
}

/// SC-004: in a project that Pi asks to trust, the office types none of the
/// startup prompt while the question shows and Pi sends no request; after
/// the person answers, the prompt is in the editor, unsent. An extension's
/// select dialog is an ask too, until the person picks.
#[tokio::test]
#[ignore = "runs the real pi with a scratch home and a stub model"]
async fn a_real_pi_trust_question_and_extension_dialog_hold_the_office() {
    let stub = StubModel::serve().await;
    let office = open_office(&stub).await;
    write_file(
        &Path::new(office.work_path())
            .join(".pi")
            .join("settings.json"),
        "{}",
    );
    let mut client = office.client().await;
    let agent = client
        .create_agent(
            &office,
            "Ana",
            PI_PROGRAM,
            Some(json!({"startup_prompt": STARTUP_PROMPT})),
        )
        .await;
    client.start(&agent).await;

    wait_for_ask(&mut client, &agent, true).await;
    assert_eq!(client.status_of(&agent).await, "waiting_for_input");
    assert_eq!(hook_of(&mut client, &agent).await["source"], "exact");
    tokio::time::sleep(NOTHING_MORE_WAIT).await;
    assert!(
        !terminal_output(&office).contains(STARTUP_PROMPT),
        "the office typed into the trust question"
    );

    type_in(&mut client, &agent, ENTER).await;
    wait_for_ask(&mut client, &agent, false).await;
    wait_for("the startup prompt in the editor", || {
        terminal_output(&office)
            .contains(STARTUP_PROMPT)
            .then_some(())
    })
    .await;
    tokio::time::sleep(NOTHING_MORE_WAIT).await;
    assert_eq!(stub.requests(), 0, "the startup prompt was submitted");

    type_in(&mut client, &agent, CLEAR_EDITOR).await;
    type_in(&mut client, &agent, FLAVOR_COMMAND).await;
    wait_for_ask(&mut client, &agent, true).await;
    assert_eq!(client.status_of(&agent).await, "waiting_for_input");
    assert_eq!(hook_of(&mut client, &agent).await["source"], "exact");
    type_in(&mut client, &agent, ENTER).await;
    wait_for_ask(&mut client, &agent, false).await;
    assert_eq!(stub.requests(), 0);
    office.serving.stop().await;
}

/// SC-006: a task directive opens a new Pi session whose first submitted
/// input is the task text, under its session name: the `session_info` line
/// that Pi's `/resume` list reads.
#[tokio::test]
#[ignore = "runs the real pi with a scratch home and a stub model"]
async fn a_real_pi_task_session_holds_its_name_and_the_task_as_first_input() {
    let stub = StubModel::serve().await;
    let office = open_office(&stub).await;
    let mut client = office.client().await;
    let member = client
        .create_agent(&office, "Member", PI_PROGRAM, None)
        .await;
    let sender = start_lead_over(&office, &mut client, std::slice::from_ref(&member)).await;
    client.start(&member).await;
    wait_for_status_within(&mut client, &member, "waiting_for_input", START_LIMIT).await;

    let answer = sender
        .send(json!({"target_agent_id": member, "text": TASK_TEXT, "task_name": TASK_NAME}))
        .await;
    assert_eq!(answer["ok"], true, "{answer}");
    let task_id = answer["result"]["task_id"]
        .as_str()
        .expect("task id")
        .to_owned();
    let file = wait_for("the task's stored session", || {
        session_files(&office)
            .into_iter()
            .find(|file| !user_texts(file).is_empty())
    })
    .await;
    assert_eq!(
        stored_name(&file).as_deref(),
        Some(format!("{TASK_NAME} {task_id}").as_str())
    );
    let first = user_texts(&file).into_iter().next().expect("a first input");
    assert_eq!(first.trim(), TASK_TEXT);
    let task_line = client
        .sessions(&member)
        .await
        .into_iter()
        .find(|session| session["task_id"] == task_id.as_str())
        .expect("the line of the task");
    assert_eq!(lines_of(&file)[0]["id"], task_line["cli_session_id"]);
    office.serving.stop().await;
}
