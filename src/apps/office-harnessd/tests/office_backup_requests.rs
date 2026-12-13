// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The office export and import requests (0061), through a real client
//! against a real server: the contract's answers, the chunked and paged
//! transfer under the frame limit, and the action record.

mod support;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};
use support::office_client::{Client, Office, error_text, recording_body, wait_for_records};
use wire::{CHUNK_BYTES, MAX_FILE_BYTES, MAX_FRAME_BYTES, PAGE_BYTES};

const MARKER_PROMPT: &str = "marker-prompt-0061";
const MARKER_ENV_VALUE: &str = "marker-env-value-0061";
const MARKER_SECRET_NAME: &str = "MARKER_SECRET_NAME";
const MARKER_SECRET_VALUE: &str = "marker-secret-value-0061";
const TWO_MIB: usize = 2 * 1024 * 1024;
const SCHEDULE_COUNT: usize = 200;
const SCHEDULE_TEXT_CHARS: usize = 8192;
const SCHEDULES_PER_AGENT: usize = 50;
const AGENTS_FOR_SCHEDULES: usize = SCHEDULE_COUNT / SCHEDULES_PER_AGENT;

/// Sends a request that must succeed and returns its result. Every answer
/// stays under the frame limit of the desktop socket.
async fn ok(client: &mut Client, kind: &str, fields: Value) -> Value {
    let answer = client.ask(kind, fields).await;
    assert!(
        answer.to_string().len() < MAX_FRAME_BYTES,
        "{kind}: an answer passed the frame limit"
    );
    assert_eq!(answer["ok"], true, "{kind}: {answer}");
    answer["result"].clone()
}

/// The reason name of a refused request.
fn reason_of(answer: &Value) -> &str {
    assert_eq!(answer["ok"], false, "{answer}");
    answer["error"]["fields"]["reason"]
        .as_str()
        .expect("reason")
}

/// Exports the office the way the desktop core does, and returns the text and
/// what `prepare` answered.
async fn export_text(client: &mut Client) -> (String, Value) {
    let prepared = ok(client, "office.export.prepare", json!({})).await;
    let export_id = prepared["export_id"]
        .as_str()
        .expect("export id")
        .to_owned();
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
    assert_eq!(prepared["size_bytes"], bytes.len());
    ok(
        client,
        "office.export.done",
        json!({"export_id": export_id}),
    )
    .await;
    (String::from_utf8(bytes).expect("text"), prepared)
}

/// Uploads a file the way the desktop core does, and returns the upload id.
async fn upload(client: &mut Client, bytes: &[u8]) -> String {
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
    upload_id.as_str().expect("upload id").to_owned()
}

/// Pulls every page of a preview or result and joins the slices. Every page
/// but the last is a whole `PAGE_BYTES`.
async fn joined_pages(client: &mut Client, kind: &str, import_id: &str, count: u64) -> String {
    let mut joined = Vec::new();
    for index in 0..count {
        let page = ok(
            client,
            kind,
            json!({"import_id": import_id, "index": index}),
        )
        .await;
        let slice = STANDARD
            .decode(page["page"].as_str().expect("page"))
            .expect("base64");
        let is_last = index + 1 == count;
        assert_eq!(page["last"], is_last);
        assert!(slice.len() <= PAGE_BYTES);
        assert!(
            is_last || slice.len() == PAGE_BYTES,
            "a short page before the last"
        );
        joined.extend(slice);
    }
    String::from_utf8(joined).expect("text")
}

/// The whole import of a file into an empty office; returns the preview
/// text, the result text, and what `confirm` answered.
async fn import_text(client: &mut Client, bytes: &[u8]) -> (Value, Value) {
    let upload_id = upload(client, bytes).await;
    let previewed = ok(
        client,
        "office.import.preview",
        json!({"upload_id": upload_id}),
    )
    .await;
    let import_id = previewed["import_id"]
        .as_str()
        .expect("import id")
        .to_owned();
    let preview_text = joined_pages(
        client,
        "office.import.preview_page",
        &import_id,
        previewed["preview_pages"].as_u64().expect("pages"),
    )
    .await;
    let preview: Value = serde_json::from_str(&preview_text).expect("the preview parses");
    let confirmed = ok(
        client,
        "office.import.confirm",
        json!({"import_id": import_id}),
    )
    .await;
    let result_pages = confirmed["result_pages"].as_u64().expect("result pages");
    assert_eq!(result_pages, 1, "a small result is one page");
    let first = STANDARD
        .decode(confirmed["page"].as_str().expect("page"))
        .expect("base64");
    let result: Value = serde_json::from_slice(&first).expect("the result parses");
    (preview, result)
}

async fn actions(client: &mut Client, kind: &str) -> Vec<Value> {
    let listed = ok(client, "office.actions", json!({})).await;
    listed
        .as_array()
        .expect("entries")
        .iter()
        .filter(|entry| entry["action"] == kind)
        .cloned()
        .collect()
}

fn not_holding(text: &str, markers: &[&str]) {
    for marker in markers {
        assert_eq!(text.matches(marker).count(), 0, "{marker} is in {text}");
    }
}

/// Asserts that each agent has one `create` entry by the person, and
/// returns the entries of every agent as text.
async fn one_create_each(client: &mut Client, agents: &Value) -> Vec<String> {
    let mut written = Vec::new();
    for agent in agents.as_array().expect("agents") {
        let own = ok(client, "agent.actions", json!({"agent_id": agent["id"]})).await;
        let creates: Vec<&Value> = own
            .as_array()
            .expect("entries")
            .iter()
            .filter(|entry| entry["action"] == "create")
            .collect();
        assert_eq!(creates.len(), 1, "one create for {}", agent["name"]);
        assert_eq!(creates[0]["actor"], "user");
        written.push(own.to_string());
    }
    written
}

#[tokio::test]
async fn an_export_round_trips_into_an_empty_office_and_the_record_holds_counts_only() {
    let source = Office::open().await;
    let mut client = source.client().await;
    ok(
        &mut client,
        "secret.set",
        json!({"name": MARKER_SECRET_NAME, "value": MARKER_SECRET_VALUE}),
    )
    .await;
    let additions = json!({
        "flags": ["--first"],
        "env": [{"name": "OFFICE_KEY", "value": MARKER_ENV_VALUE}],
        "startup_prompt": format!("{MARKER_PROMPT} [secret {MARKER_SECRET_NAME}]"),
    });
    client
        .create_agent(&source, "Ana", "claude", Some(additions))
        .await;
    client.create_agent(&source, "Ben", "claude", None).await;

    let (text, prepared) = export_text(&mut client).await;

    assert_eq!(prepared["counts"]["agents"], 2);
    assert_eq!(prepared["notice"]["placeholders_made_nameless"], 1);
    assert!(
        prepared["notice"]["not_held"]
            .as_array()
            .expect("list")
            .len()
            > 1
    );
    assert!(
        text.contains(MARKER_PROMPT),
        "a startup prompt is written as it is"
    );
    not_holding(
        &text,
        &[MARKER_SECRET_NAME, MARKER_SECRET_VALUE, MARKER_ENV_VALUE],
    );
    // The same office is not empty, so its own file is refused and recorded.
    let upload_id = upload(&mut client, text.as_bytes()).await;
    let refused = client
        .ask("office.import.preview", json!({"upload_id": upload_id}))
        .await;
    assert_eq!(reason_of(&refused), "office_not_empty", "{refused}");
    assert_eq!(refused["error"]["fields"]["kinds"], json!(["agents"]));

    let target = Office::open().await;
    let mut other = target.client().await;
    let (preview, result) = import_text(&mut other, text.as_bytes()).await;

    assert_eq!(preview["counts"]["teams"], 0);
    assert_eq!(preview["agents"].as_array().expect("agents").len(), 2);
    assert_eq!(result["counts"]["agents"], 2);
    assert_eq!(result["secrets_not_carried"], true);
    let listed = ok(&mut other, "agent.list", json!({})).await;
    assert_eq!(listed.as_array().expect("agents").len(), 2);
    let source_entries = ok(&mut client, "office.actions", json!({}))
        .await
        .to_string();
    let target_entries = ok(&mut other, "office.actions", json!({}))
        .await
        .to_string();
    let exports = actions(&mut client, "export").await;
    let refused_imports = actions(&mut client, "import").await;
    let imports = actions(&mut other, "import").await;
    assert_eq!(exports.len(), 1, "{source_entries}");
    assert_eq!(exports[0]["actor"], "user");
    assert_eq!(refused_imports.len(), 1, "{source_entries}");
    assert_eq!(refused_imports[0]["actor"], "user");
    assert_eq!(refused_imports[0]["result"], "refused");
    assert_eq!(refused_imports[0]["detail"], "office_not_empty");
    assert_eq!(imports.len(), 1, "{target_entries}");
    assert_eq!(imports[0]["result"], "ok");
    assert!(
        imports[0]["detail"]
            .as_str()
            .expect("detail")
            .contains("agents 2")
    );
    let mut written_by_backup = vec![
        json!(exports).to_string(),
        json!(refused_imports).to_string(),
        json!(imports).to_string(),
    ];
    written_by_backup.extend(one_create_each(&mut other, &listed).await);
    let markers = [
        MARKER_PROMPT,
        MARKER_ENV_VALUE,
        MARKER_SECRET_NAME,
        MARKER_SECRET_VALUE,
    ];
    // The secret module's own entry names the secret it saved; the entries of
    // the export and the import hold counts and a reason only.
    for entry in &written_by_backup {
        not_holding(entry, &markers);
    }
    source.serving.stop().await;
    target.serving.stop().await;
}

/// An imported agent has no session of its own, so its first start is a new
/// session and offers no continue (SC-005).
#[tokio::test]
async fn the_first_start_of_an_imported_agent_is_a_new_session() {
    let source = Office::open().await;
    let mut client = source.client().await;
    client
        .create_agent(
            &source,
            "Ana",
            "claude",
            Some(json!({"flags": ["--first"]})),
        )
        .await;
    let (text, _) = export_text(&mut client).await;
    let target = Office::open().await;
    target
        .clis
        .add("claude", &recording_body(target.records_path(), "sleep 30"));
    let mut other = target.client().await;
    import_text(&mut other, text.as_bytes()).await;
    let listed = ok(&mut other, "agent.list", json!({})).await;
    let agent = listed[0]["id"].as_str().expect("id").to_owned();

    assert!(
        other.sessions(&agent).await.is_empty(),
        "no session came with the file"
    );
    other.start(&agent).await;

    let records = wait_for_records(target.records_path(), 1).await;
    let arguments = support::without_hook_settings(&records[0].arguments);
    assert_eq!(arguments[0], "--first");
    for argument in &arguments {
        assert!(
            !argument.contains("resume") && !argument.contains("continue"),
            "{arguments:?}"
        );
    }
    let sessions = other.sessions(&agent).await;
    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0]["continued_from"], Value::Null);
    source.serving.stop().await;
    target.serving.stop().await;
}

/// A hand-made file: four agents and 200 schedules of 8192 characters, and
/// one agent with a 2 MiB startup prompt.
fn large_file() -> Value {
    let agent = |index: usize| {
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
            "startup_prompt": if index == 0 { json!("p".repeat(TWO_MIB)) } else { Value::Null },
            "env_names": [],
            "holds": [],
            "archive": null,
            "worktree_branch": null,
        })
    };
    let schedule = |number: usize| {
        json!({
            "name": format!("Schedule {number}"),
            "text": "t".repeat(SCHEDULE_TEXT_CHARS),
            "target": {"agent": {"ref": format!("a{}", number % AGENTS_FOR_SCHEDULES)}},
            "repeat": {"kind": "daily", "date": null, "time": "09:00", "days": null, "hours": null},
            "maker": {"person": true},
        })
    };
    json!({
        "format": "office-harness-office",
        "version": 1,
        "counts": {
            "projects": 0, "agents": AGENTS_FOR_SCHEDULES, "teams": 0, "templates": 0,
            "schedules": SCHEDULE_COUNT, "cards": 0, "tasks": 0, "task_sessions": 0,
        },
        "settings": {"schedule_cap": "200", "limit_schedules_per_agent": "50"},
        "projects": [],
        "agents": (0..AGENTS_FOR_SCHEDULES).map(agent).collect::<Vec<_>>(),
        "teams": [],
        "templates": [],
        "schedules": (0..SCHEDULE_COUNT).map(schedule).collect::<Vec<_>>(),
        "cards": [],
        "tasks": [],
        "task_sessions": [],
    })
}

#[tokio::test]
async fn a_large_preview_is_paged_under_the_frame_limit_and_the_connection_stays_up() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let file = large_file().to_string();
    let upload_id = upload(&mut client, file.as_bytes()).await;

    let previewed = ok(
        &mut client,
        "office.import.preview",
        json!({"upload_id": upload_id}),
    )
    .await;

    let pages = previewed["preview_pages"].as_u64().expect("pages");
    assert!(pages >= 6, "{pages} pages for about 3.7 MiB of text");
    let import_id = previewed["import_id"]
        .as_str()
        .expect("import id")
        .to_owned();
    let text = joined_pages(&mut client, "office.import.preview_page", &import_id, pages).await;
    assert_eq!(
        usize::try_from(pages).expect("count"),
        text.len().div_ceil(PAGE_BYTES)
    );
    let preview: Value = serde_json::from_str(&text).expect("the joined pages parse");
    assert_eq!(
        preview["agents"][0]["startup_prompt"]
            .as_str()
            .map(str::len),
        Some(TWO_MIB)
    );
    assert_eq!(
        preview["schedules"].as_array().expect("schedules").len(),
        SCHEDULE_COUNT
    );
    assert!(
        preview["schedules"]
            .as_array()
            .expect("schedules")
            .iter()
            .all(|shown| shown["text"].as_str().map(str::len) == Some(SCHEDULE_TEXT_CHARS)),
        "a schedule text was cut"
    );
    let past_the_end = client
        .ask(
            "office.import.preview_page",
            json!({"import_id": import_id, "index": pages}),
        )
        .await;
    assert_eq!(error_text(&past_the_end).0, "invalid");
    let confirmed = ok(
        &mut client,
        "office.import.confirm",
        json!({"import_id": import_id}),
    )
    .await;
    assert_eq!(confirmed["result_pages"], 1);
    // `schedule.list` would answer more than one frame, so the rows are read.
    let database =
        rusqlite::Connection::open(office.serving.office.config.database_path()).expect("database");
    let off_and_imported: i64 = database
        .query_row(
            "SELECT COUNT(*) FROM schedule_schedules WHERE switched_on = 0 AND off_reason = 'imported'",
            [],
            |row| row.get(0),
        )
        .expect("count");
    assert_eq!(off_and_imported, 200);
    office.serving.stop().await;
}

#[tokio::test]
async fn a_chunk_gap_a_repeat_and_a_file_over_the_limit_are_refused() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let chunk = |upload_id: &Value, index: usize| json!({"upload_id": upload_id, "index": index, "data": STANDARD.encode(b" "), "last": false});
    let first = ok(&mut client, "office.import.chunk", chunk(&Value::Null, 0)).await;
    let repeat = client
        .ask("office.import.chunk", chunk(&first["upload_id"], 0))
        .await;
    assert_eq!(reason_of(&repeat), "chunk_out_of_order");
    let second = ok(&mut client, "office.import.chunk", chunk(&Value::Null, 0)).await;
    let gap = client
        .ask("office.import.chunk", chunk(&second["upload_id"], 2))
        .await;
    assert_eq!(reason_of(&gap), "chunk_out_of_order");

    let full = STANDARD.encode(vec![b' '; CHUNK_BYTES]);
    let mut upload_id = Value::Null;
    for index in 0..MAX_FILE_BYTES / CHUNK_BYTES {
        let sent = ok(
            &mut client,
            "office.import.chunk",
            json!({"upload_id": upload_id, "index": index, "data": full, "last": false}),
        )
        .await;
        upload_id = sent["upload_id"].clone();
    }
    let over = client
        .ask(
            "office.import.chunk",
            json!({
                "upload_id": upload_id,
                "index": MAX_FILE_BYTES / CHUNK_BYTES,
                "data": STANDARD.encode(b" "),
                "last": true,
            }),
        )
        .await;
    assert_eq!(reason_of(&over), "file_too_large");
    let ended = client
        .ask("office.import.preview", json!({"upload_id": upload_id}))
        .await;
    assert_eq!(reason_of(&ended), "unknown_upload");
    // The connection is still up.
    ok(&mut client, "agent.list", json!({})).await;
    office.serving.stop().await;
}

#[tokio::test]
async fn an_unknown_field_an_unknown_slot_and_an_unknown_version_are_refused_with_their_reason() {
    let office = Office::open().await;
    let mut client = office.client().await;

    let stray = client
        .ask(
            "office.export.cancel",
            json!({"export_id": "x", "path": "/etc/passwd"}),
        )
        .await;
    let no_export = client
        .ask(
            "office.export.chunk",
            json!({"export_id": "export-9", "index": 0}),
        )
        .await;
    let no_import = client
        .ask("office.import.confirm", json!({"import_id": "import-9"}))
        .await;
    let mut file = large_file();
    file["version"] = json!(9);
    let upload_id = upload(&mut client, file.to_string().as_bytes()).await;
    let version = client
        .ask("office.import.preview", json!({"upload_id": upload_id}))
        .await;

    assert_eq!(error_text(&stray).0, "invalid");
    assert_eq!(reason_of(&no_export), "unknown_export");
    assert_eq!(reason_of(&no_import), "unknown_import");
    let reason = reason_of(&version);
    assert!(
        reason.contains('9') && reason.contains("reads 1"),
        "{version}"
    );
    assert_eq!(version["error"]["fields"]["record"], "document");
    assert_eq!(
        actions(&mut client, "import").await.len(),
        1,
        "the refused version is recorded"
    );
    // `office.actions` still answers from the hold gateway.
    ok(&mut client, "office.actions", json!({})).await;
    office.serving.stop().await;
}
