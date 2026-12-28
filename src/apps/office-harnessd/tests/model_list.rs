// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]
#![cfg(unix)]

//! `agent.model_list` (0103/FR-006 to FR-008) with fake programs that write
//! down what they get.

mod support;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use support::fake_cli::{OWN_PROCESS, host_pid};
use support::office_client::{Client, Office, error_text, first_additions, wait_for};

const LIST: &str = "agent.model_list";
const ONE_CODEX_MODEL: &str = r#"echo '{"models":[{"slug":"m-1","display_name":"M One","visibility":"list","default_reasoning_level":"low","supported_reasoning_levels":[{"effort":"low"},{"effort":"high"}]}]}'"#;
/// Twice the time limit of a list command: the login shell runs before that
/// limit starts, which a slow runner pays for. The command itself sleeps far
/// longer, so only its limit can end it in time.
const ANSWERED_WITHIN: Duration = Duration::from_secs(20);
/// How soon another request has its answer while a list command hangs.
const NOT_HELD_UP: Duration = Duration::from_secs(8);

/// A program that writes its arguments, its folder, and its environment down
/// before `rest` runs, and one line for each run.
fn add_recording(office: &Office, program: &str, rest: &str) {
    let records = office.records_path().display();
    office.clis.add(
        program,
        &format!(
            "echo run >> {records}/list-runs\nprintf '%s\\n' \"$*\" > {records}/list-args\npwd > {records}/list-folder\nenv > {records}/list-env\n{rest}"
        ),
    );
}

fn runs(office: &Office) -> usize {
    fs::read_to_string(office.records_path().join("list-runs"))
        .map_or(0, |runs| runs.lines().count())
}

fn record(office: &Office, name: &str) -> String {
    fs::read_to_string(office.records_path().join(name)).expect(name)
}

async fn list(client: &mut Client, fields: Value) -> Value {
    let answer = client.ask(LIST, fields).await;
    assert_eq!(answer["ok"], true, "{answer}");
    answer["result"].clone()
}

#[tokio::test]
async fn a_known_list_answers_every_window_until_a_refresh() {
    let office = Office::open().await;
    add_recording(&office, "codex", ONE_CODEX_MODEL);
    let mut first = office.client().await;
    let mut second = office.client().await;

    let asked = list(&mut first, json!({"preset": "codex"})).await;
    let known = list(&mut second, json!({"preset": "codex"})).await;

    assert_eq!(
        asked["models"],
        json!([{"name": "m-1", "label": "M One", "levels": ["low", "high"], "default_level": "low"}])
    );
    assert!(asked["read_at"].is_i64(), "{asked}");
    assert_eq!(asked.get("failure"), None);
    assert_eq!(known, asked);
    assert_eq!(runs(&office), 1);
    list(&mut second, json!({"preset": "codex", "refresh": true})).await;
    assert_eq!(runs(&office), 2);
    office.serving.stop().await;
}

#[tokio::test]
async fn two_windows_that_ask_at_the_same_time_share_one_run() {
    let office = Office::open().await;
    add_recording(&office, "codex", &format!("sleep 1\n{ONE_CODEX_MODEL}"));
    let mut first = office.client().await;
    let mut second = office.client().await;

    let (one, other) = tokio::join!(
        list(&mut first, json!({"preset": "codex"})),
        list(&mut second, json!({"preset": "codex"}))
    );

    assert_eq!(one["models"][0]["name"], "m-1");
    assert_eq!(other, one);
    assert_eq!(runs(&office), 1);
    office.serving.stop().await;
}

#[tokio::test]
async fn each_failure_has_its_own_reason_and_keeps_the_last_known_list() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let not_found = list(&mut client, json!({"preset": "codex"})).await;
    assert_eq!(not_found, json!({"failure": "not_found"}));
    add_recording(&office, "codex", ONE_CODEX_MODEL);
    let known = list(&mut client, json!({"preset": "codex"})).await;

    for (preset, program, body, reason) in [
        ("codex", "codex", "echo 'not json'", "unreadable"),
        ("codex", "codex", "exit 3", "ended_with_error"),
        (
            "codex",
            "codex",
            "head -c 5000000 /dev/zero | tr '\\0' ' '",
            "unreadable",
        ),
        (
            "antigravity",
            "agy",
            "echo 'Please sign in to continue'; exit 1",
            "not_signed_in",
        ),
        (
            "opencode",
            "opencode",
            "echo 'fetch failed' >&2; exit 1",
            "no_connection",
        ),
        (
            "pi",
            "pi",
            "echo 'No models available. Use /login'",
            "no_models",
        ),
    ] {
        add_recording(&office, program, body);
        let answer = list(&mut client, json!({"preset": preset, "refresh": true})).await;

        assert_eq!(answer["failure"], reason, "{preset}: {body}");
        let models = (preset == "codex").then_some(&known["models"]);
        assert_eq!(answer.get("models"), models, "{preset}: {body}");
    }
    office.serving.stop().await;
}

#[tokio::test]
async fn a_program_that_gives_no_answer_ends_in_time_and_holds_up_no_other_request() {
    let office = Office::open().await;
    let child = office.records_path().join("child");
    let body = format!("{}wait", leave_behind("", &child));
    add_recording(&office, "codex", &body);
    office.clis.add("quick-cli", "sleep 30");
    let mut client = office.client().await;
    let began = Instant::now();

    let asked = client.send(LIST, json!({"preset": "codex"})).await;
    let agent = client
        .create_agent(&office, "Ana", "quick-cli --model typed", None)
        .await;
    client.start(&agent).await;

    assert!(began.elapsed() < NOT_HELD_UP, "{:?}", began.elapsed());
    let answer = client.answer_of(asked).await;
    assert_eq!(answer["result"], json!({"failure": "timed_out"}));
    assert!(began.elapsed() < ANSWERED_WITHIN, "{:?}", began.elapsed());
    assert_gone(&child).await;
    office.serving.stop().await;
}

async fn assert_gone(named_process: &Path) {
    let named = fs::read_to_string(named_process).expect("process");
    // A cut name would match no process and so read as gone.
    #[cfg(target_os = "linux")]
    assert_eq!(named.split_whitespace().count(), 3, "{named}");
    wait_for(&format!("the end of {named}"), || {
        let is_running = host_pid(&named).is_some_and(|pid| {
            std::process::Command::new("kill")
                .args(["-0", &pid.to_string()])
                .status()
                .is_ok_and(|status| status.success())
        });
        (!is_running).then_some(())
    })
    .await;
}

/// Two namespaces can have the same number, one after the other, so a check
/// that a process is gone must not find a later one with its pid.
#[cfg(target_os = "linux")]
#[test]
fn a_later_process_with_the_same_pid_and_namespace_is_another_one() {
    let mut process = std::process::Command::new("sh")
        .args(["-c", &format!("echo {OWN_PROCESS}; exec sleep 300")])
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("process");
    let mut named = String::new();
    let output = process.stdout.take().expect("output");
    std::io::BufRead::read_line(&mut std::io::BufReader::new(output), &mut named).expect("name");
    let (pid_and_namespace, _) = named.trim_end().rsplit_once(' ').expect("start time");

    let same = host_pid(&named);
    let earlier = host_pid(&format!("{pid_and_namespace} 1"));

    let _ = process.kill();
    let _ = process.wait();
    assert_eq!(same, Some(process.id()));
    assert_eq!(earlier, None);
}

/// Starts a process that names itself in `name` and outlives the program.
fn leave_behind(start: &str, name: &Path) -> String {
    format!(
        "{start} sh -c 'printf \"%s\" {OWN_PROCESS} > {}; exec sleep 300' > /dev/null 2>&1 < /dev/null &\n",
        name.display()
    )
}

#[tokio::test]
async fn a_process_that_the_program_leaves_behind_is_ended() {
    let office = Office::open().await;
    let records = office.records_path();
    let in_group = records.join("in-group");
    let outside_group = records.join("outside-group");
    let in_group_start = leave_behind("", &in_group);
    let outside_group_start = if support::sessions_start_hidden() {
        leave_behind("setsid", &outside_group)
    } else {
        String::new()
    };
    // The program waits until the ones it leaves behind have named themselves.
    let body = format!("{in_group_start}{outside_group_start}sleep 1\n{ONE_CODEX_MODEL}");
    add_recording(&office, "codex", &body);
    let mut client = office.client().await;

    let answer = list(&mut client, json!({"preset": "codex"})).await;

    assert_eq!(answer["models"][0]["name"], "m-1");
    assert_gone(&in_group).await;
    if support::sessions_start_hidden() {
        assert_gone(&outside_group).await;
    }
    office.serving.stop().await;
}

#[tokio::test]
async fn the_program_runs_in_the_home_folder_with_its_fixed_arguments_and_no_secret() {
    let office = Office::open().await;
    let planted = office.records_path().join("planted-ran");
    plant_program(
        &Path::new(office.work_path()).join("codex"),
        &format!("touch {}", planted.display()),
    );
    add_recording(&office, "codex", ONE_CODEX_MODEL);
    let mut client = office.client().await;
    let agent = client
        .create_agent(
            &office,
            "Ana",
            "codex --own-argument",
            Some(first_additions()),
        )
        .await;

    list(&mut client, json!({"preset": "codex"})).await;
    let general_environment = record(&office, "list-env");
    list(&mut client, json!({"preset": "codex", "agent_id": agent})).await;
    let environment = record(&office, "list-env");

    assert_eq!(runs(&office), 2);
    assert_eq!(record(&office, "list-args"), "debug models\n");
    let home = std::env::var("HOME").expect("home");
    let folder = record(&office, "list-folder");
    assert_eq!(
        fs::canonicalize(folder.trim_end()).expect("folder"),
        fs::canonicalize(home).expect("home")
    );
    assert!(!general_environment.contains("OFFICE_KEY"));
    assert!(environment.contains("OFFICE_KEY=one"), "{environment}");
    for text in [&general_environment, &environment] {
        assert!(!text.contains("OFFICE_HARNESS_"), "{text}");
        assert!(!text.contains("prompt one"), "{text}");
    }
    assert!(!planted.exists(), "the program of the chosen folder ran");
    office.serving.stop().await;
}

fn plant_program(program: &Path, body: &str) {
    fs::write(program, format!("#!/bin/sh\n{body}\n")).expect("script");
    fs::set_permissions(program, fs::Permissions::from_mode(0o755)).expect("executable");
}

#[tokio::test]
async fn the_private_folder_is_hidden_from_the_program_as_from_a_session() {
    if !support::sessions_start_hidden() {
        return;
    }
    let office = Office::open().await;
    let seen = office.records_path().join("seen");
    let private = office.serving.office.config.private_folder_path();
    add_recording(
        &office,
        "codex",
        &format!(
            "ls -A '{}' > {} 2>/dev/null\n{ONE_CODEX_MODEL}",
            private.display(),
            seen.display()
        ),
    );
    assert!(fs::read_dir(&private).expect("private").next().is_some());
    let mut client = office.client().await;

    list(&mut client, json!({"preset": "codex"})).await;

    let seen = wait_for("what the program saw", || fs::read_to_string(&seen).ok()).await;
    assert_eq!(seen, "");
    office.serving.stop().await;
}

#[tokio::test]
async fn only_a_known_preset_picks_a_program_and_nothing_else_reaches_it() {
    let office = Office::open().await;
    add_recording(&office, "codex", ONE_CODEX_MODEL);
    let mut client = office.client().await;

    for fields in [
        json!({}),
        json!({"preset": "claude"}),
        json!({"preset": "/usr/bin/codex"}),
        json!({"preset": "codex", "arguments": ["--x"]}),
        json!({"preset": "codex", "folder": office.work_path()}),
        json!({"preset": "codex", "agent_id": "not an id"}),
    ] {
        let refused = client.ask(LIST, fields.clone()).await;

        assert_eq!(refused["ok"], false, "{fields}: {refused}");
        assert_eq!(error_text(&refused).0, "invalid", "{fields}");
    }
    assert_eq!(runs(&office), 0);
    office.serving.stop().await;
}
