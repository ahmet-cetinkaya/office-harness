// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(feature = "backup-failpoints")]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The office import and export against a real server process that a failpoint
//! stops (0061 SC-006, US1 s3): an abort inside the import transaction leaves
//! the office empty, an abort after the commit leaves the whole office with
//! its action record entries, and an export keeps one moment while another
//! request waits for the lock. The in-process rollback of a failing write is
//! tested next to the bridge.

mod support;

use std::ffi::OsStr;
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};
use support::fake_cli::FakeClis;
use support::office_client::Client;
use support::scratch_office::ScratchOffice;
use support::server_process::{ServerProcess, connect, wait_until_started};
use wire::CHUNK_BYTES;

const ABORT_AFTER: &str = "OFFICE_HARNESS_IMPORT_ABORT_AFTER";
const ABORT_AFTER_COMMIT: &str = "OFFICE_HARNESS_IMPORT_ABORT_AFTER_COMMIT";
const PAUSE_FILE: &str = "OFFICE_HARNESS_EXPORT_PAUSE_FILE";
const AGENT_COUNT: usize = 12;
/// The import writes 37 rows before the commit: two for each agent (the agent
/// and its additions), the `import` entry, and one `create` entry for each
/// agent. The points run from the first row to the last one before the commit.
const ABORT_POINTS: [u64; 10] = [1, 4, 9, 16, 24, 25, 26, 30, 34, 37];
/// What a process that the failpoint aborted ends with on a Unix system.
#[cfg(unix)]
const SIGABRT: i32 = 6;
const WAIT_LIMIT: Duration = Duration::from_secs(60);
const POLL: Duration = Duration::from_millis(25);
const LOCK_WAIT_PROOF: Duration = Duration::from_millis(750);

/// A hand-made file of twelve agents and nothing else.
fn twelve_agents_file() -> Vec<u8> {
    let agents: Vec<Value> = (0..AGENT_COUNT)
        .map(|index| {
            json!({
                "ref": format!("a{index}"),
                "name": format!("Agent {index}"),
                "command": "claude",
                "working_folder": "/work/alpha",
                "project": null,
                "role": null,
                "parent": null,
                "team": null,
                "created_at": 1_700_000_000_000_u64 + index as u64,
                "flags": [],
                "startup_prompt": null,
                "env_names": [],
                "holds": [],
                "archive": null,
                "worktree_branch": null,
            })
        })
        .collect();
    json!({
        "format": "office-harness-office",
        "version": 1,
        "counts": {
            "projects": 0, "agents": AGENT_COUNT, "teams": 0, "templates": 0,
            "schedules": 0, "cards": 0, "tasks": 0, "task_sessions": 0,
        },
        "settings": {},
        "projects": [],
        "agents": agents,
        "teams": [],
        "templates": [],
        "schedules": [],
        "cards": [],
        "tasks": [],
        "task_sessions": [],
    })
    .to_string()
    .into_bytes()
}

async fn ok(client: &mut Client, kind: &str, fields: Value) -> Value {
    let answer = client.ask(kind, fields).await;
    assert_eq!(answer["ok"], true, "{kind}: {answer}");
    answer["result"].clone()
}

/// Uploads the file and asks for its preview; returns the import id that
/// `confirm` takes.
async fn preview_import(client: &mut Client, bytes: &[u8]) -> String {
    let chunks: Vec<&[u8]> = bytes.chunks(CHUNK_BYTES).collect();
    let mut upload_id = Value::Null;
    for (index, chunk) in chunks.iter().enumerate() {
        let result = ok(
            client,
            "office.import.chunk",
            json!({
                "upload_id": upload_id,
                "index": index,
                "data": STANDARD.encode(chunk),
                "last": index + 1 == chunks.len(),
            }),
        )
        .await;
        upload_id = result["upload_id"].clone();
    }
    let previewed = ok(
        client,
        "office.import.preview",
        json!({"upload_id": upload_id}),
    )
    .await;
    previewed["import_id"]
        .as_str()
        .expect("import id")
        .to_owned()
}

/// Reads the whole exported file of an export that `prepare` announced.
async fn export_chunks(client: &mut Client, export_id: &str) -> Value {
    let mut bytes = Vec::new();
    for index in 0.. {
        let chunk = ok(
            client,
            "office.export.chunk",
            json!({"export_id": export_id, "index": index}),
        )
        .await;
        bytes.extend(
            STANDARD
                .decode(chunk["data"].as_str().expect("data"))
                .expect("base64"),
        );
        if chunk["last"] == true {
            break;
        }
    }
    ok(
        client,
        "office.export.done",
        json!({"export_id": export_id}),
    )
    .await;
    serde_json::from_slice(&bytes).expect("the exported file parses")
}

fn names_of(agents: &Value) -> Vec<String> {
    let mut names: Vec<String> = agents
        .as_array()
        .expect("agents")
        .iter()
        .map(|agent| agent["name"].as_str().expect("name").to_owned())
        .collect();
    names.sort();
    names
}

async fn listed_names(client: &mut Client) -> Vec<String> {
    names_of(&ok(client, "agent.list", json!({})).await)
}

/// Waits until the server process has ended and returns whether the failpoint
/// ended it: on a Unix system the abort signal, elsewhere any failure.
async fn aborted(server: &mut ServerProcess) -> bool {
    let deadline = Instant::now() + WAIT_LIMIT;
    loop {
        if let Some(status) = server.0.try_wait().expect("the server's status") {
            return ended_by_failpoint(status);
        }
        assert!(Instant::now() < deadline, "the server did not end");
        tokio::time::sleep(POLL).await;
    }
}

#[cfg(unix)]
fn ended_by_failpoint(status: std::process::ExitStatus) -> bool {
    use std::os::unix::process::ExitStatusExt;
    status.signal() == Some(SIGABRT)
}

#[cfg(not(unix))]
fn ended_by_failpoint(status: std::process::ExitStatus) -> bool {
    !status.success()
}

/// Starts a server with the failpoint, sends the import, and returns once the
/// process has ended on the failpoint.
async fn import_until_abort(scratch: &ScratchOffice, clis: &FakeClis, variable: (&str, &str)) {
    let mut server = scratch.spawn_server_with(clis, &[(variable.0, OsStr::new(variable.1))]);
    wait_until_started(&scratch.config(), 1).await;
    let mut client = connect(&scratch.config()).await;
    let import_id = preview_import(&mut client, &twelve_agents_file()).await;
    client
        .send("office.import.confirm", json!({"import_id": import_id}))
        .await;
    assert!(aborted(&mut server).await, "the failpoint ended the server");
}

#[tokio::test]
async fn an_abort_inside_the_import_transaction_leaves_the_office_empty_at_ten_points() {
    for point in ABORT_POINTS {
        let scratch = ScratchOffice::new();
        let clis = FakeClis::new();
        import_until_abort(&scratch, &clis, (ABORT_AFTER, &point.to_string())).await;

        let _restarted = scratch.spawn_server(&clis);
        wait_until_started(&scratch.config(), 2).await;
        let mut client = connect(&scratch.config()).await;

        assert!(
            listed_names(&mut client).await.is_empty(),
            "an abort after row {point} left agents"
        );
        let records = ok(&mut client, "office.actions", json!({})).await;
        assert!(
            records.as_array().expect("entries").is_empty(),
            "an abort after row {point} left action entries"
        );
    }
}

#[tokio::test]
async fn an_abort_after_the_commit_leaves_the_whole_office_with_its_action_entries() {
    let scratch = ScratchOffice::new();
    let clis = FakeClis::new();
    import_until_abort(&scratch, &clis, (ABORT_AFTER_COMMIT, "1")).await;

    let _restarted = scratch.spawn_server(&clis);
    wait_until_started(&scratch.config(), 2).await;
    let mut client = connect(&scratch.config()).await;

    let agents = ok(&mut client, "agent.list", json!({})).await;
    assert_eq!(names_of(&agents).len(), AGENT_COUNT);
    let records = ok(&mut client, "office.actions", json!({})).await;
    let imports = records
        .as_array()
        .expect("entries")
        .iter()
        .filter(|entry| entry["action"] == "import")
        .count();
    assert_eq!(imports, 1);
    for agent in agents.as_array().expect("agents") {
        let own = ok(
            &mut client,
            "agent.actions",
            json!({"agent_id": agent["id"]}),
        )
        .await;
        let creates = own
            .as_array()
            .expect("entries")
            .iter()
            .filter(|entry| entry["action"] == "create")
            .count();
        assert_eq!(creates, 1, "one create entry for {}", agent["name"]);
    }
}

/// Waits for a file that the server writes.
async fn wait_for_file(path: &Path) {
    let deadline = Instant::now() + WAIT_LIMIT;
    while !path.exists() {
        assert!(
            Instant::now() < deadline,
            "{} did not appear",
            path.display()
        );
        tokio::time::sleep(POLL).await;
    }
}

async fn create_agent(client: &mut Client, name: &str) -> u32 {
    client
        .send(
            "agent.create",
            json!({
                "name": name,
                "command": "claude",
                "working_folder": std::env::temp_dir(),
            }),
        )
        .await
}

#[tokio::test]
async fn a_create_sent_while_the_export_holds_the_lock_waits_and_the_file_shows_one_moment() {
    let scratch = ScratchOffice::new();
    let clis = FakeClis::new();
    let release = scratch.side_file("release-export");
    let holding = scratch.side_file("release-export.holding");
    let _server = scratch.spawn_server_with(&clis, &[(PAUSE_FILE, release.as_os_str())]);
    wait_until_started(&scratch.config(), 1).await;
    let mut exporter = connect(&scratch.config()).await;
    let mut creator = connect(&scratch.config()).await;
    let before = create_agent(&mut creator, "Before").await;
    assert_eq!(creator.answer_of(before).await["ok"], true);

    let prepare = exporter.send("office.export.prepare", json!({})).await;
    wait_for_file(&holding).await;
    let during = create_agent(&mut creator, "During").await;
    let early = tokio::time::timeout(LOCK_WAIT_PROOF, creator.answer_of(during)).await;
    assert!(
        early.is_err(),
        "the create was answered while the lock was held"
    );

    fs::write(&release, b"").expect("the release file");
    let prepared = exporter.answer_of(prepare).await;
    assert_eq!(prepared["ok"], true, "{prepared}");
    let created = creator.answer_of(during).await;
    assert_eq!(created["ok"], true, "{created}");
    let export_id = prepared["result"]["export_id"].as_str().expect("export id");
    let file = export_chunks(&mut exporter, export_id).await;
    assert_eq!(names_of(&file["agents"]), ["Before"]);
}
