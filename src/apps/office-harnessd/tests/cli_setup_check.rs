// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]
#![cfg(unix)]

//! The CLI check of the first-run setup (0078 T2) through a real client
//! against a real server: the four answers, the rules of the sign-in check
//! of a start (0019), and that no agent, session, or file of the CLI comes of
//! it. Fake CLIs named `claude` and others stand in for the real ones.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use serde_json::{Value, json};
use support::office_client::{Client, Office, error_text};

const NOT_SIGNED_IN: &str = "printf 'Not logged in. Run claude auth login.\\n' >&2; exit 1";
const SIGNED_IN: &str = "exit 0";
const NO_ANSWER: &str = "echo 'something else'; exit 2";
/// A session of a fake CLI; a check must never reach it.
const SESSION: &str = "echo session >> SESSIONS_FILE; sleep 30";
const ANSWERED_WITHIN: Duration = Duration::from_secs(6);
const HANGING_RUNS: usize = 3;

/// A `claude` stand-in: `auth status` counts the run, keeps the names of
/// its environment, and runs `on_status`; any other call is a session.
fn add_claude(office: &Office, on_status: &str) {
    let records = office.records_path().display().to_string();
    office.clis.add_with_status_answer(
        "claude",
        &format!(
            "if [ \"$1 $2\" = 'auth status' ]; then echo \"$*\" >> {records}/status-runs; env | cut -d= -f1 > {records}/status-env; {on_status}; fi"
        ),
        &SESSION.replace("SESSIONS_FILE", &format!("{records}/sessions")),
    );
}

async fn check(client: &mut Client, command: &str) -> Value {
    client
        .ask("agent.cli_check", json!({"command": command}))
        .await
}

fn status_runs(office: &Office) -> Vec<String> {
    fs::read_to_string(office.records_path().join("status-runs"))
        .map_or_default(|runs| runs.lines().map(str::to_owned).collect())
}

/// Every file and folder under `folder` with its size and change time.
fn snapshot(folder: &Path) -> Vec<(PathBuf, u64, SystemTime)> {
    let mut entries = Vec::new();
    let mut pending = vec![folder.to_path_buf()];
    while let Some(current) = pending.pop() {
        let Ok(listing) = fs::read_dir(&current) else {
            continue;
        };
        for entry in listing {
            let path = entry.expect("entry").path();
            let metadata = fs::symlink_metadata(&path).expect("metadata");
            if metadata.is_dir() {
                pending.push(path.clone());
            }
            entries.push((path, metadata.len(), metadata.modified().expect("time")));
        }
    }
    entries.sort();
    entries
}

fn is_running(pid: i32) -> bool {
    std::process::Command::new("kill")
        .args(["-0", &pid.to_string()])
        .status()
        .is_ok_and(|status| status.success())
}

#[tokio::test]
async fn the_four_answers_of_a_check_name_the_outcome_the_program_and_the_reason() {
    let office = Office::open().await;
    let mut client = office.client().await;

    add_claude(&office, SIGNED_IN);
    let signed_in = check(&mut client, "claude").await;
    add_claude(&office, NOT_SIGNED_IN);
    let not_signed_in = check(&mut client, "claude").await;
    add_claude(&office, NO_ANSWER);
    let cannot_check = check(&mut client, "claude").await;
    let not_found = check(&mut client, "no-such-cli").await;

    assert_eq!(
        signed_in["result"],
        json!({"outcome": "signed_in", "program": "claude"})
    );
    assert_eq!(not_signed_in["result"]["outcome"], "not_signed_in");
    assert_eq!(not_signed_in["result"]["program"], "claude");
    let reason = not_signed_in["result"]["reason"].as_str().expect("reason");
    assert!(
        reason.starts_with("claude is not signed in")
            && reason.ends_with("Not logged in. Run claude auth login."),
        "{reason}"
    );
    assert_eq!(
        cannot_check["result"],
        json!({"outcome": "cannot_check", "program": "claude", "reason": "unclear"})
    );
    assert_eq!(
        not_found["result"],
        json!({"outcome": "not_found", "program": "no-such-cli"})
    );

    office.serving.stop().await;
}

#[tokio::test]
async fn a_check_starts_no_agent_or_session_and_writes_no_file_of_the_cli() {
    let office = Office::open().await;
    add_claude(&office, SIGNED_IN);
    let mut client = office.client().await;
    let folders: Vec<PathBuf> = std::iter::once(office.clis.home_folder())
        .chain(office.clis.xdg_folders())
        .collect();
    let before: Vec<_> = folders.iter().map(|folder| snapshot(folder)).collect();

    let answer = check(&mut client, "claude").await;

    assert_eq!(answer["result"]["outcome"], "signed_in", "{answer}");
    let agents = client.ask("agent.list", json!({})).await;
    assert_eq!(agents["result"], json!([]), "{agents}");
    assert!(
        !office.records_path().join("sessions").exists(),
        "a session of the CLI started"
    );
    assert_eq!(status_runs(&office), ["auth status --text"]);
    let after: Vec<_> = folders.iter().map(|folder| snapshot(folder)).collect();
    assert_eq!(after, before, "the check changed a file of the CLI");
    let names = fs::read_to_string(office.records_path().join("status-env")).expect("env names");
    assert!(
        !names
            .lines()
            .any(|name| name.starts_with("OFFICE_HARNESS_")),
        "{names}"
    );

    office.serving.stop().await;
}

#[tokio::test]
async fn own_arguments_and_unknown_checks_run_nothing_and_a_bad_command_is_refused() {
    let office = Office::open().await;
    add_claude(&office, NOT_SIGNED_IN);
    office.clis.add("opencode", "sleep 30");
    office.clis.add("my-own-cli", "sleep 30");
    let mut client = office.client().await;

    let own_arguments = check(&mut client, "claude --settings x").await;
    let opencode = check(&mut client, "opencode").await;
    let custom = check(&mut client, "my-own-cli").await;
    let missing_with_arguments = check(&mut client, "no-such-cli --model x").await;
    let unparsable = check(&mut client, "claude \"unclosed").await;
    let empty = check(&mut client, "  ").await;

    assert_eq!(
        own_arguments["result"],
        json!({"outcome": "cannot_check", "program": "claude", "reason": "own_arguments"})
    );
    for (answer, program) in [(&opencode, "opencode"), (&custom, "my-own-cli")] {
        assert_eq!(
            answer["result"],
            json!({"outcome": "cannot_check", "program": program, "reason": "no_known_check"})
        );
    }
    assert_eq!(missing_with_arguments["result"]["outcome"], "not_found");
    for refused in [&unparsable, &empty] {
        assert_eq!(refused["ok"], false, "{refused}");
        assert_eq!(error_text(refused).0, "invalid", "{refused}");
    }
    assert_eq!(status_runs(&office), Vec::<String>::new());

    office.serving.stop().await;
}

/// A model and a level do not change the sign-in (0103, 0019/FR-010).
#[tokio::test]
async fn a_command_with_only_a_model_and_a_level_is_checked_without_them() {
    let office = Office::open().await;
    add_claude(&office, NOT_SIGNED_IN);
    let mut client = office.client().await;

    let answer = check(&mut client, "claude --model opus --effort high").await;

    assert_eq!(answer["result"]["outcome"], "not_signed_in", "{answer}");
    assert_eq!(status_runs(&office), ["auth status --text"]);
    let gateway = check(&mut client, "claude --model my-gateway-model").await;
    assert_eq!(gateway["result"]["reason"], "own_arguments", "{gateway}");
    assert_eq!(status_runs(&office).len(), 1);
    office.serving.stop().await;
}

#[tokio::test]
async fn a_status_command_that_never_ends_gives_cannot_check_in_time_and_leaves_no_process() {
    let office = Office::open().await;
    let records = office.records_path().display().to_string();
    let mut client = office.client().await;

    for run in 0..HANGING_RUNS {
        add_claude(
            &office,
            &format!("sleep 30 & echo $! > {records}/child-{run}; wait"),
        );

        let began = Instant::now();
        let answer = check(&mut client, "claude").await;

        assert!(began.elapsed() < ANSWERED_WITHIN, "{:?}", began.elapsed());
        assert_eq!(
            answer["result"],
            json!({"outcome": "cannot_check", "program": "claude", "reason": "timed_out"}),
            "run {run}"
        );
        let child: i32 = fs::read_to_string(office.records_path().join(format!("child-{run}")))
            .expect("pid")
            .trim()
            .parse()
            .expect("number");
        tokio::time::sleep(Duration::from_secs(1)).await;
        assert!(
            !is_running(child),
            "the child {child} of run {run} still runs"
        );
    }

    office.serving.stop().await;
}

#[tokio::test]
async fn two_checks_at_once_run_two_status_commands_and_answer_both() {
    let office = Office::open().await;
    add_claude(&office, "sleep 1; exit 0");
    let mut client = office.client().await;

    let first = client
        .send("agent.cli_check", json!({"command": "claude"}))
        .await;
    let second = client
        .send("agent.cli_check", json!({"command": "claude"}))
        .await;
    let first = client.answer_of(first).await;
    let second = client.answer_of(second).await;

    for answer in [&first, &second] {
        assert_eq!(answer["result"]["outcome"], "signed_in", "{answer}");
    }
    assert_eq!(status_runs(&office).len(), 2);

    office.serving.stop().await;
}
