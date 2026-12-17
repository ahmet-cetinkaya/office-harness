// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]
#![allow(clippy::print_stderr, reason = "the run prints its timeline")]

//! 0057 hands-on run with a real `codex` (plan T7, D13, OD-13). It needs the
//! `codex` program, so it is ignored by default:
//!
//! `cargo test -p office-harnessd --test hands_on_codex -- --ignored --nocapture`
//!
//! `HANDS_ON_CODEX_PROGRAM` names the program (default `codex`), which makes
//! this test the check of a new release before `CHECKED_UP_TO` is raised.
//! Everything is scratch: `CODEX_HOME` lies in the fake home, the project is
//! the office's work folder, and the model is a stub server on 127.0.0.1
//! that answers every turn with a fixed text. No account, credential, or
//! network provider is used.

mod support;

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};
use support::fake_cli::FakeClis;
use support::office_client::{Client, Office};

const QUIET_PERIOD_MS: u64 = 5_000;
const OFFICE_PROGRAM: &str = env!("CARGO_BIN_EXE_office-harnessd");
const PROGRAM_VARIABLE: &str = "HANDS_ON_CODEX_PROGRAM";
const DEFAULT_PROGRAM: &str = "codex";
const TURNS: usize = 5;
const TURN_LIMIT: Duration = Duration::from_secs(60);
const START_LIMIT: Duration = Duration::from_secs(60);
const TYPE_PAUSE: Duration = Duration::from_millis(400);
const POLL: Duration = Duration::from_millis(100);

/// A Responses API stand-in: every request gets one assistant message.
fn spawn_stub_model() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind the stub");
    let port = listener.local_addr().expect("stub address").port();
    std::thread::spawn(move || {
        for (count, stream) in listener.incoming().flatten().enumerate() {
            std::thread::spawn(move || answer(stream, count));
        }
    });
    port
}

fn answer(mut stream: TcpStream, count: usize) {
    let mut reader = BufReader::new(stream.try_clone().expect("clone the stream"));
    let mut length = 0_usize;
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).is_err() {
        return;
    }
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("content-length")
        {
            length = value.trim().parse().unwrap_or(0);
        }
    }
    let mut body = vec![0; length];
    let _ = reader.read_exact(&mut body);
    if !request_line.contains("/responses") {
        let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
        return;
    }
    let id = format!("resp_{count}");
    let events = [
        json!({"type": "response.created", "response": {"id": id}}),
        json!({"type": "response.output_item.done", "item": {
            "type": "message", "role": "assistant", "id": format!("msg_{count}"),
            "content": [{"type": "output_text", "text": "stub answer"}]}}),
        json!({"type": "response.completed", "response": {"id": id, "usage": {
            "input_tokens": 1, "input_tokens_details": null, "output_tokens": 1,
            "output_tokens_details": null, "total_tokens": 2}}}),
    ];
    let stream_text = events.iter().fold(String::new(), |mut text, event| {
        use std::fmt::Write as _;
        let name = event["type"].as_str().unwrap_or_default();
        let _ = write!(text, "event: {name}\ndata: {event}\n\n");
        text
    });
    let text = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n{stream_text}"
    );
    let _ = stream.write_all(text.as_bytes());
}

fn scratch_config(port: u16, project: &str) -> String {
    format!(
        concat!(
            "model = \"stub-model\"\nmodel_provider = \"stub\"\n",
            "approval_policy = \"on-request\"\nsandbox_mode = \"workspace-write\"\n",
            "check_for_update_on_startup = false\n\n",
            "[model_providers.stub]\nname = \"Stub\"\nbase_url = \"http://127.0.0.1:{port}/v1\"\n",
            "wire_api = \"responses\"\nrequires_openai_auth = false\nsupports_websockets = false\n\n",
            "[projects.\"{project}\"]\ntrust_level = \"trusted\"\n\n",
            "[features]\nplugins = false\nremote_plugin = false\nplugin_discovery_prefetch = false\n",
            "plugin_sharing = false\napps = false\nin_app_updates = false\n\n",
            "[analytics]\nenabled = false\n\n[feedback]\nenabled = false\n",
        ),
        port = port,
        project = project,
    )
}

async fn open_office() -> Office {
    let office = Office::open_with_quiet_period(FakeClis::new(), QUIET_PERIOD_MS).await;
    let program = std::env::var(PROGRAM_VARIABLE).unwrap_or_else(|_| DEFAULT_PROGRAM.to_owned());
    let real = which(&program);
    // The office program stands where `OFFICE_HARNESS_CLI` points in a
    // session of the packaged office. The stub model needs no account, so
    // the sign-in question gets a signed-in answer.
    office.clis.add_raw(
        DEFAULT_PROGRAM,
        &format!(
            "if [ \"$1 $2\" = 'login status' ]; then echo 'Logged in using an API key'; exit 0; fi\nOFFICE_HARNESS_CLI='{OFFICE_PROGRAM}' exec '{}' \"$@\"",
            real.display()
        ),
    );
    let codex_home = office.clis.home_folder().join(".codex");
    std::fs::create_dir_all(&codex_home).expect("scratch CODEX_HOME");
    std::fs::write(
        codex_home.join("config.toml"),
        scratch_config(spawn_stub_model(), office.work_path()),
    )
    .expect("scratch config");
    office
}

fn which(program: &str) -> PathBuf {
    let path = std::env::var_os("PATH").expect("PATH");
    std::env::split_paths(&path)
        .map(|folder| folder.join(program))
        .find(|candidate| candidate.is_file())
        .unwrap_or_else(|| panic!("{program} is not on PATH"))
}

async fn type_text(client: &mut Client, agent: &str, text: &str) {
    let typed = client
        .ask(
            "terminal.input",
            json!({"agent_id": agent, "data": STANDARD.encode(text)}),
        )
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

async fn wait_for(client: &mut Client, agent: &str, wanted: &str, exact: bool, limit: Duration) {
    let deadline = Instant::now() + limit;
    loop {
        let status = client.status_of(agent).await;
        let hook = hook_of(client, agent).await;
        if status == wanted && (!exact || hook["source"] == "exact") {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "not {wanted} within {limit:?}: {status} {hook}"
        );
        tokio::time::sleep(POLL).await;
    }
}

#[tokio::test]
#[ignore = "needs the codex program"]
async fn a_real_codex_reports_each_turn_with_no_hook_notice() {
    let office = open_office().await;
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "codex", None).await;
    let started = Instant::now();

    client.start(&agent).await;
    wait_for(&mut client, &agent, "waiting_for_input", false, START_LIMIT).await;
    let hook = hook_of(&mut client, &agent).await;
    eprintln!("{:6.2}s started: {hook}", started.elapsed().as_secs_f64());
    assert_eq!(hook["reason"], "no report has arrived yet", "{hook}");

    for turn in 1..=TURNS {
        type_text(&mut client, &agent, &format!("say hello {turn}")).await;
        tokio::time::sleep(TYPE_PAUSE).await;
        type_text(&mut client, &agent, "\r").await;
        wait_for(&mut client, &agent, "waiting_for_input", true, TURN_LIMIT).await;
        eprintln!(
            "{:6.2}s turn {turn} ended exact",
            started.elapsed().as_secs_f64()
        );
    }
    let hooks_folder = office.serving.office.config.hooks_folder_path();
    let office_files = std::fs::read_dir(&hooks_folder).map_or(0, Iterator::count);
    assert_eq!(office_files, 0, "the office made no status hook file");
    office.serving.stop().await;
}
