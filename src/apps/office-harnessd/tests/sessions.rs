// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]
#![cfg(unix)]

//! T7 at protocol level: office additions, sessions, and the CLI adapters,
//! through a real socket, with fake CLIs started through the whole server.

mod support;

use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use serde_json::json;
use support::fake_cli::{FakeClis, SHORT_ATTRIBUTION};
use support::office_client::{
    Office, error_text, first_additions, recording_body, wait_for, wait_for_records,
};

const BRACKETED_PASTE_ON: &str = r"printf '\033[?2004h'";
const PASTE_START: &str = "\u{1b}[200~";
const PASTE_END: &str = "\u{1b}[201~";
const SNAPSHOT_HEADER_BYTES: usize = 17;

#[tokio::test]
async fn a_malformed_environment_name_is_refused_and_named_at_create_and_at_edit() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let bad = json!({"env": [{"name": "1BAD", "value": "x"}]});

    let at_create = client
        .ask(
            "agent.create",
            json!({"name": "Ana", "command": "claude", "working_folder": office.work_path(), "additions": bad}),
        )
        .await;
    let agent = client.create_agent(&office, "Ben", "claude", None).await;
    let at_edit = client
        .ask(
            "agent.additions.set",
            json!({"agent_id": agent, "additions": bad}),
        )
        .await;
    let wrong_shape = client
        .ask(
            "agent.additions.set",
            json!({"agent_id": agent, "additions": {"env": [{"name": 5, "value": "x"}]}}),
        )
        .await;

    for refused in [&at_create, &at_edit] {
        assert_eq!(error_text(refused).0, "invalid", "{refused}");
        assert!(error_text(refused).1.contains("\"1BAD\""), "{refused}");
    }
    assert!(error_text(&wrong_shape).1.contains("additions.env[0].name"));
    let stored = client
        .ask("agent.additions.get", json!({"agent_id": agent}))
        .await;
    assert_eq!(stored["result"]["env"], json!([]));
    let agents = client.ask("agent.list", json!({})).await;
    assert_eq!(
        agents["result"].as_array().expect("agents").len(),
        1,
        "no agent for the refused create"
    );
    office.serving.stop().await;
}

// (b): continue.

#[tokio::test]
async fn continuing_a_claude_session_resumes_the_old_id_without_the_prompt_and_records_the_origin()
{
    let office = Office::open().await;
    office.clis.add(
        "claude",
        &recording_body(office.records_path(), "echo ready"),
    );
    let mut client = office.client().await;
    let agent = client
        .create_agent(&office, "Ana", "claude", Some(first_additions()))
        .await;
    let first = client.start(&agent).await;
    client.wait_for_status(&agent, "exited").await;
    let listed = client.sessions(&agent).await;
    assert_eq!(listed[0]["can_continue"], true, "{listed:?}");

    let continued = client
        .ask("session.continue", json!({"session_id": first["id"]}))
        .await;

    assert_eq!(continued["ok"], true, "{continued}");
    let cli_id = first["cli_session_id"].as_str().expect("cli id");
    let records = wait_for_records(office.records_path(), 2).await;
    assert_eq!(
        support::without_hook_settings(&records[1].arguments),
        ["--first", "--resume", cli_id]
    );
    assert_eq!(continued["result"]["continued_from"], first["id"]);
    assert_eq!(continued["result"]["cli_session_id"], cli_id);
    let actions = client
        .ask("agent.actions", json!({"agent_id": agent}))
        .await;
    let kinds: Vec<&str> = actions["result"]
        .as_array()
        .expect("entries")
        .iter()
        .filter_map(|entry| entry["action"].as_str())
        .collect();
    assert_eq!(kinds, ["create", "start", "continue"]);
    office.serving.stop().await;
}

#[tokio::test]
async fn a_generic_command_cannot_continue_and_the_refusal_gives_the_reason() {
    let office = Office::open().await;
    office.clis.add("plain-cli", "echo hi");
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "plain-cli", None).await;
    let started = client.start(&agent).await;
    client.wait_for_status(&agent, "exited").await;

    let sessions = client.sessions(&agent).await;
    let refused = client
        .ask("session.continue", json!({"session_id": started["id"]}))
        .await;

    assert_eq!(sessions[0]["can_continue"], false);
    assert!(
        sessions[0]["reason"]
            .as_str()
            .expect("reason")
            .contains("does not support")
    );
    assert_eq!(error_text(&refused).0, "refused");
    office.serving.stop().await;
}

#[tokio::test]
async fn a_stopped_agent_attaches_to_the_output_of_its_last_session() {
    let office = Office::open().await;
    office.clis.add("claude", "echo saved-output-marker");
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "claude", None).await;
    client.start(&agent).await;
    client.wait_for_status(&agent, "exited").await;
    client.start(&agent).await;
    client.wait_for_status(&agent, "exited").await;

    let attached = client
        .ask(
            "terminal.attach",
            json!({"agent_id": agent, "cols": 80, "rows": 24}),
        )
        .await;

    assert_eq!(attached["ok"], true, "{attached}");
    let frame = client.wire.receive_binary().await;
    let text = String::from_utf8_lossy(&frame[SNAPSHOT_HEADER_BYTES..]).into_owned();
    assert!(text.contains("saved-output-marker"), "{text}");
    let output_files = fs::read_dir(office.serving.office.config.output_folder_path())
        .expect("output folder")
        .count();
    assert_eq!(output_files, 2, "one output file for each session");
    office.serving.stop().await;
}

// (d): codex attribution.

/// A fake `codex` that writes its session file as the real one does: in
/// `$HOME/.codex/sessions`, only once the first line is submitted (Enter,
/// byte 13). It tells the test its id.
fn fake_codex_body(office: &Office) -> String {
    let records = office.records_path().display();
    format!(
        "tag=\"$2\"\nid=\"$(printf '00000000-0000-0000-0000-%012d' \"$unique\")\"\nstty raw -echo\necho ready\n\
         until [ \"$(dd bs=1 count=1 2>/dev/null)\" = \"$(printf '\\r')\" ]; do :; done\nday=\"$HOME/.codex/sessions/2026/11/15\"\nmkdir -p \"$day\"\n\
         printf '{{\"type\":\"session_meta\",\"payload\":{{\"id\":\"%s\",\"cwd\":\"%s\"}}}}\\n' \"$id\" \"$PWD\" > \"$day/rollout-$id.jsonl\"\n\
         printf '%s' \"$id\" > {records}/own-$tag\nsleep 30"
    )
}

fn own_id(office: &Office, tag: &str) -> Option<String> {
    fs::read_to_string(office.records_path().join(format!("own-{tag}"))).ok()
}

/// "hi" and Enter, in base64 as `terminal.input` takes it.
const FIRST_LINE: &str = "aGkN";

/// Sends the first line as a person types it, once the CLI is ready for it.
async fn send_first_line(client: &mut support::office_client::Client, agent: &str) {
    client.wait_for_status(agent, "waiting_for_input").await;
    let typed = client
        .ask(
            "terminal.input",
            json!({"agent_id": agent, "data": FIRST_LINE}),
        )
        .await;
    assert_eq!(typed["ok"], true, "{typed}");
}

#[tokio::test]
async fn two_codex_agents_in_one_folder_never_get_each_others_id() {
    let office = Office::open().await;
    office.clis.add("codex", &fake_codex_body(&office));
    let mut client = office.client().await;
    let ana = client
        .create_agent(&office, "Ana", "codex --tag ana", None)
        .await;
    let ben = client
        .create_agent(&office, "Ben", "codex --tag ben", None)
        .await;
    let first = client.send("agent.start", json!({"agent_id": ana})).await;
    let second = client.send("agent.start", json!({"agent_id": ben})).await;
    client.answer_of(first).await;
    client.answer_of(second).await;
    send_first_line(&mut client, &ana).await;
    send_first_line(&mut client, &ben).await;
    let ana_id = wait_for("Ana's session file", || own_id(&office, "ana")).await;
    let ben_id = wait_for("Ben's session file", || own_id(&office, "ben")).await;
    tokio::time::sleep(SHORT_ATTRIBUTION + Duration::from_millis(400)).await;

    for (agent, own, other) in [(&ana, &ana_id, &ben_id), (&ben, &ben_id, &ana_id)] {
        let sessions = client.sessions(agent).await;
        let cli_id = sessions[0]["cli_session_id"].as_str();
        assert_ne!(cli_id, Some(other.as_str()), "never the other agent's id");
        if let Some(id) = cli_id {
            assert_eq!(id, own);
        } else {
            assert_eq!(sessions[0]["can_continue"], false);
            assert!(
                sessions[0]["reason"]
                    .as_str()
                    .is_some_and(|reason| !reason.is_empty())
            );
        }
    }
    for agent in [&ana, &ben] {
        client.ask("agent.stop", json!({"agent_id": agent})).await;
    }
    office.serving.stop().await;
}

#[tokio::test]
async fn a_lone_codex_agent_gets_its_session_id_and_continues_it_with_resume() {
    let office = Office::open().await;
    office.clis.add("codex", &fake_codex_body(&office));
    let mut client = office.client().await;
    let agent = client
        .create_agent(&office, "Ana", "codex --tag ana", None)
        .await;
    let started = client.start(&agent).await;
    send_first_line(&mut client, &agent).await;
    let own = wait_for("the session file", || own_id(&office, "ana")).await;
    let found = wait_for_session_id(&mut client, &agent).await;
    assert_eq!(found, own);
    client.ask("agent.stop", json!({"agent_id": agent})).await;

    let continued = client
        .ask("session.continue", json!({"session_id": started["id"]}))
        .await;

    assert_eq!(continued["ok"], true, "{continued}");
    assert_eq!(continued["result"]["cli_session_id"], own.as_str());
    client.ask("agent.stop", json!({"agent_id": agent})).await;
    office.serving.stop().await;
}

/// Codex writes its session only at the first submit, which may come long
/// after the start: the look for the session starts at the first line.
#[tokio::test]
async fn a_codex_agent_whose_first_line_comes_after_the_attribution_window_gets_its_id() {
    let office =
        Office::open_with(FakeClis::new().with_attribution_timeout(SHORT_ATTRIBUTION)).await;
    office.clis.add("codex", &fake_codex_body(&office));
    let mut client = office.client().await;
    let agent = client
        .create_agent(&office, "Ana", "codex --tag ana", None)
        .await;
    let started = client.start(&agent).await;
    client.wait_for_status(&agent, "waiting_for_input").await;
    tokio::time::sleep(SHORT_ATTRIBUTION * 2).await;

    send_first_line(&mut client, &agent).await;

    let own = wait_for("the session file", || own_id(&office, "ana")).await;
    assert_eq!(wait_for_session_id(&mut client, &agent).await, own);
    client.ask("agent.stop", json!({"agent_id": agent})).await;
    let continued = client
        .ask("session.continue", json!({"session_id": started["id"]}))
        .await;
    assert_eq!(continued["ok"], true, "{continued}");
    assert_eq!(continued["result"]["cli_session_id"], own.as_str());
    client.ask("agent.stop", json!({"agent_id": agent})).await;
    office.serving.stop().await;
}

/// A codex that the person runs in their own terminal, in the folder of the
/// agent, writes its session between the start and the first line: it is not
/// the session of the agent's run.
#[tokio::test]
async fn a_codex_session_of_the_same_folder_written_before_the_first_line_is_not_taken() {
    let office = Office::open().await;
    office.clis.add("codex", &fake_codex_body(&office));
    let mut client = office.client().await;
    let agent = client
        .create_agent(&office, "Ana", "codex --tag ana", None)
        .await;
    client.start(&agent).await;
    client.wait_for_status(&agent, "waiting_for_input").await;
    let day = office.clis.home_folder().join(".codex/sessions/2026/11/14");
    fs::create_dir_all(&day).expect("day folder");
    let foreign = "11111111-1111-1111-1111-111111111111";
    fs::write(
        day.join(format!("rollout-{foreign}.jsonl")),
        format!(
            "{{\"type\":\"session_meta\",\"payload\":{{\"id\":\"{foreign}\",\"cwd\":\"{}\"}}}}\n",
            office.work_path()
        ),
    )
    .expect("foreign session file");

    send_first_line(&mut client, &agent).await;

    let own = wait_for("the session file", || own_id(&office, "ana")).await;
    assert_eq!(wait_for_session_id(&mut client, &agent).await, own);
    client.ask("agent.stop", json!({"agent_id": agent})).await;
    office.serving.stop().await;
}

// agy attribution.

/// A fake `agy` that makes its conversation file as the real one does: in
/// `$HOME/.gemini/antigravity-cli/conversations`, only once the first line is
/// submitted (Enter, byte 13). It records its arguments and tells the test
/// its id. The real CLI also writes the conversation's folder
/// into its SQLite index; the test writes that row (`write_agy_index_row`).
fn fake_agy_body(office: &Office) -> String {
    let records = office.records_path().display();
    format!(
        "printf '%s\\n' \"$@\" > {records}/agy-args-$unique\nid=\"$(printf '00000000-0000-4000-8000-%012d' \"$unique\")\"\nfor argument; do [ \"$previous\" = --conversation ] && id=\"$argument\"; previous=\"$argument\"; done\n\
         stty raw -echo\necho ready\nuntil [ \"$(dd bs=1 count=1 2>/dev/null)\" = \"$(printf '\\r')\" ]; do :; done\n\
         d=\"$HOME/.gemini/antigravity-cli/conversations\"\nmkdir -p \"$d\"\n: > \"$d/$id.db\"\nprintf '%s' \"$id\" > {records}/own-agy\nsleep 30"
    )
}

/// The row of the conversation in the index of `agy`, with the folder as
/// the CLI writes it: a JSON list of `file://` addresses.
fn write_agy_index_row(office: &Office, id: &str) {
    let index = office
        .clis
        .home_folder()
        .join(".gemini/antigravity-cli/conversation_summaries.db");
    let workspaces = json!([format!("file://{}", office.work_path())]).to_string();
    let connection = rusqlite::Connection::open(index).expect("index");
    connection
        .execute(
            "CREATE TABLE IF NOT EXISTS conversation_summaries (conversation_id text, \
             workspace_uris text NOT NULL, PRIMARY KEY (conversation_id))",
            [],
        )
        .expect("table");
    connection
        .execute(
            "INSERT INTO conversation_summaries VALUES (?1, ?2)",
            [id, workspaces.as_str()],
        )
        .expect("row");
}

#[tokio::test]
async fn a_lone_agy_agent_gets_its_conversation_id_and_continues_it() {
    let office = Office::open().await;
    office.clis.add("agy", &fake_agy_body(&office));
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "agy", None).await;
    let started = client.start(&agent).await;
    send_first_line(&mut client, &agent).await;
    let own = wait_for("the conversation file", || own_id(&office, "agy")).await;
    write_agy_index_row(&office, &own);
    let found = wait_for_session_id(&mut client, &agent).await;
    assert_eq!(found, own);
    client.ask("agent.stop", json!({"agent_id": agent})).await;

    let continued = client
        .ask("session.continue", json!({"session_id": started["id"]}))
        .await;

    assert_eq!(continued["ok"], true, "{continued}");
    assert_eq!(continued["result"]["cli_session_id"], own.as_str());
    let continue_line = format!("--conversation\n{own}\n");
    wait_for("the continue arguments", || {
        fs::read_dir(office.records_path())
            .expect("records")
            .flatten()
            .filter(|entry| entry.file_name().to_string_lossy().starts_with("agy-args-"))
            .filter_map(|entry| fs::read_to_string(entry.path()).ok())
            .find(|arguments| arguments.contains(&continue_line))
    })
    .await;
    client.ask("agent.stop", json!({"agent_id": agent})).await;
    office.serving.stop().await;
}

/// `agy` makes its conversation only at the first submit, like codex: a run
/// started with no task takes the id of the conversation that the first line
/// made, not one of the same folder made before that line.
#[tokio::test]
async fn an_agy_conversation_of_the_same_folder_made_before_the_first_line_is_not_taken() {
    let office = Office::open().await;
    office.clis.add("agy", &fake_agy_body(&office));
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "agy", None).await;
    client.start(&agent).await;
    client.wait_for_status(&agent, "waiting_for_input").await;
    let conversations = office
        .clis
        .home_folder()
        .join(".gemini/antigravity-cli/conversations");
    fs::create_dir_all(&conversations).expect("conversations folder");
    let foreign = "11111111-1111-4111-8111-111111111111";
    fs::write(conversations.join(format!("{foreign}.db")), "").expect("foreign conversation");
    write_agy_index_row(&office, foreign);

    send_first_line(&mut client, &agent).await;

    let own = wait_for("the conversation file", || own_id(&office, "agy")).await;
    write_agy_index_row(&office, &own);
    assert_eq!(wait_for_session_id(&mut client, &agent).await, own);
    client.ask("agent.stop", json!({"agent_id": agent})).await;
    office.serving.stop().await;
}

async fn wait_for_session_id(client: &mut support::office_client::Client, agent: &str) -> String {
    for _ in 0..200 {
        let sessions = client.sessions(agent).await;
        if let Some(id) = sessions[0]["cli_session_id"].as_str() {
            return id.to_owned();
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("the session id was never found");
}

// (e): the startup prompt, pasted and never submitted.

const SHELL_PROMPT: &str = "echo %PATH% & calc\nsecond line";

/// A fake `.cmd` CLI that reads exactly `count` typed bytes without echo and
/// writes them to `typed`. It sets the raw mode before its first output, so
/// the typing that follows the first output finds the mode ready.
fn typing_cli(office: &Office, count: usize, paste_mode: &str) -> (String, PathBuf) {
    let typed = office.records_path().join("typed");
    let body = format!(
        "stty raw -echo\n{paste_mode}\ndd bs=1 count={count} of={} 2>/dev/null\nsleep 30",
        typed.display()
    );
    (body, typed)
}

async fn typed_bytes_for(paste_mode: &str, expected: &str) {
    let office = Office::open().await;
    let (body, typed) = typing_cli(&office, expected.len(), paste_mode);
    office.clis.add("shim.cmd", &body);
    let mut client = office.client().await;
    let additions = json!({"startup_prompt": SHELL_PROMPT});
    let agent = client
        .create_agent(&office, "Ana", "shim.cmd", Some(additions))
        .await;

    client.start(&agent).await;

    let received = wait_for("the typed bytes", || {
        fs::read(&typed)
            .ok()
            .filter(|bytes| bytes.len() == expected.len())
    })
    .await;
    assert_eq!(String::from_utf8_lossy(&received), expected);
    client.ask("agent.stop", json!({"agent_id": agent})).await;
    office.serving.stop().await;
}

#[tokio::test]
async fn a_startup_prompt_with_shell_characters_reaches_a_batch_cli_byte_for_byte_inside_a_paste() {
    let expected = format!("{PASTE_START}{SHELL_PROMPT}{PASTE_END}");

    Box::pin(typed_bytes_for(BRACKETED_PASTE_ON, &expected)).await;
}

#[tokio::test]
async fn without_the_paste_mode_the_prompt_is_typed_plainly() {
    let expected = SHELL_PROMPT.to_owned();

    Box::pin(typed_bytes_for("echo ready", &expected)).await;
}

#[tokio::test]
async fn a_flag_or_a_fixed_argument_with_a_percent_is_refused_for_a_batch_cli() {
    let office = Office::open().await;
    office.clis.add("shim.cmd", "echo hi");
    let mut client = office.client().await;
    let by_flag = client
        .create_agent(
            &office,
            "Ana",
            "shim.cmd",
            Some(json!({"flags": ["--path=%PATH%"]})),
        )
        .await;
    let by_fixed = client
        .create_agent(&office, "Ben", "shim.cmd --x=%PATH%", None)
        .await;

    for agent in [&by_flag, &by_fixed] {
        let refused = client.ask("agent.start", json!({"agent_id": agent})).await;

        assert_eq!(error_text(&refused).0, "invalid", "{refused}");
        assert!(error_text(&refused).1.contains('%'), "{refused}");
        assert_eq!(client.status_of(agent).await, "stopped");
        assert_eq!(client.sessions(agent).await.len(), 0);
    }
    office.serving.stop().await;
}
