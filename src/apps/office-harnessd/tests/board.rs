// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The task board (0027, 0028) through a real server over real sockets. Each
//! test is one host test of the plan, from (a) to (j).

mod support;

use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use board_application::common::errors::BoardApplicationError;
use board_application::common::interfaces::OfficeDirectory;
use office_harnessd::bootstrap::{self, LoginSetup, build_board_services};
use office_harnessd::server::{Server, ServerOptions};
use serde_json::{Value, json};
use support::office_client::{Client, error_text};
use support::running_office::{ServingOffice, bind_office, serve_again, serve_bound, serve_office};
use support::wire_client::{HandshakeFailure, Received, WireClient};
use tokio::time::timeout;
use wire::MAX_FRAME_BYTES;

const CARD_CAP: usize = 200;
const TITLE_CHARS: usize = 200;
const NOTE_CHARS: usize = 8192;
const LIVE_UPDATE_LIMIT: Duration = Duration::from_secs(2);
const RACE_TRIALS: usize = 20;
const RESTARTS: usize = 5;
const WRONG_TOKEN: &str = "0000000000000000000000000000000000000000000000000000000000000000";
const MOVES_BEFORE_RESTART: usize = 7;
const MOST_CREATES_BEFORE_A_FULL_DISK: usize = 100;

async fn connect(serving: &ServingOffice) -> Client {
    let port = serving.office.port;
    Client::new(WireClient::authenticate_ok(port, &serving.office.token()).await)
}

fn title_of(number: usize) -> String {
    let prefix = format!("{number:03} ");
    format!("{prefix}{}", "t".repeat(TITLE_CHARS - prefix.len()))
}

fn note_of(number: usize) -> String {
    let prefix = format!("{number:04}-");
    format!("{prefix}{}", "n".repeat(NOTE_CHARS - prefix.len()))
}

async fn create(client: &mut Client, title: &str, note: &str, key: &str) -> Value {
    client
        .ask(
            "board.create",
            json!({"title": title, "note": note, "status": "todo", "request_key": key}),
        )
        .await
}

async fn move_card(client: &mut Client, card: &Value, status: &str) -> Value {
    client
        .ask(
            "board.move",
            json!({"card_id": card["id"], "status": status, "expected_version": card["version"]}),
        )
        .await
}

async fn list(client: &mut Client) -> Vec<Value> {
    let answer = client.ask("board.list", json!({})).await;
    assert_eq!(answer["ok"], true, "{answer}");
    answer["result"]["cards"].as_array().expect("cards").clone()
}

/// Fills the board with `count` cards that have the longest title and note.
async fn fill(client: &mut Client, count: usize) -> Vec<Value> {
    let mut cards = Vec::new();
    for number in 0..count {
        let answer = create(
            client,
            &title_of(number),
            &note_of(number),
            &format!("key-{number}"),
        )
        .await;
        assert_eq!(answer["ok"], true, "{answer}");
        cards.push(answer["result"]["card"].clone());
    }
    cards
}

async fn notes_of(client: &mut Client, cards: &[Value]) -> Vec<String> {
    let mut notes = Vec::new();
    for card in cards {
        let answer = client
            .ask("board.get", json!({"card_id": card["id"]}))
            .await;
        assert_eq!(answer["ok"], true, "{answer}");
        notes.push(
            answer["result"]["card"]["note"]
                .as_str()
                .expect("note")
                .to_owned(),
        );
    }
    notes
}

#[tokio::test]
async fn a_move_in_one_connection_reaches_the_other_as_an_event_within_two_seconds() {
    let serving = serve_office(ServerOptions::default()).await;
    let mut mover = connect(&serving).await;
    let mut watcher = connect(&serving).await;
    let created = create(&mut mover, "Write", "a note", "key-a").await;
    let card = created["result"]["card"].clone();
    let first = watcher.next_event("board.card_changed").await;
    assert_eq!(first["card"]["status"], "todo");

    let started = Instant::now();
    let answer = move_card(&mut mover, &card, "doing").await;
    let event = timeout(LIVE_UPDATE_LIMIT, watcher.next_event("board.card_changed"))
        .await
        .expect("the event arrives within 2 seconds");

    assert_eq!(answer["ok"], true, "{answer}");
    assert!(started.elapsed() < LIVE_UPDATE_LIMIT);
    assert_eq!(event["card"]["id"], card["id"]);
    assert_eq!(event["card"]["status"], "doing");
    assert_eq!(event["card"]["version"], 2);
    assert!(event["card"].get("note").is_none(), "{event}");
    serving.stop().await;
}

#[tokio::test]
async fn two_connections_moving_one_card_at_once_keep_one_move_and_refuse_the_other() {
    let serving = serve_office(ServerOptions::default()).await;
    let mut first = connect(&serving).await;
    let mut second = connect(&serving).await;

    for trial in 0..RACE_TRIALS {
        let created = create(&mut first, "Race", "", &format!("race-{trial}")).await;
        let card = created["result"]["card"].clone();
        let to_first = first
            .send(
                "board.move",
                json!({"card_id": card["id"], "status": "doing", "expected_version": card["version"]}),
            )
            .await;
        let to_second = second
            .send(
                "board.move",
                json!({"card_id": card["id"], "status": "blocked", "expected_version": card["version"]}),
            )
            .await;
        let answers = [
            ("doing", first.answer_of(to_first).await),
            ("blocked", second.answer_of(to_second).await),
        ];

        let kept: Vec<_> = answers
            .iter()
            .filter(|(_, answer)| answer["ok"] == true)
            .collect();
        let refused: Vec<_> = answers
            .iter()
            .filter(|(_, answer)| answer["ok"] == false)
            .collect();
        assert_eq!(
            (kept.len(), refused.len()),
            (1, 1),
            "trial {trial}: {answers:?}"
        );
        assert_eq!(error_text(&refused[0].1).0, "conflict", "trial {trial}");
        let winner = kept[0];
        let seen_by_first = list(&mut first).await;
        let seen_by_second = list(&mut second).await;
        assert_eq!(seen_by_first, seen_by_second, "trial {trial}");
        let stored = seen_by_first
            .iter()
            .find(|stored| stored["id"] == card["id"])
            .expect("the card");
        assert_eq!(stored["status"], winner.0, "trial {trial}");
        assert_eq!(stored["version"], 2, "trial {trial}");
        // A refusal shows the card as an answer does, without the start of the note.
        let mut stored_as_answered = stored.clone();
        stored_as_answered
            .as_object_mut()
            .expect("card")
            .remove("body_start");
        assert_eq!(
            refused[0].1["error"]["fields"]["current"], stored_as_answered,
            "trial {trial}"
        );
    }
    serving.stop().await;
}

#[tokio::test]
async fn a_repeated_create_with_one_key_keeps_one_card() {
    let serving = serve_office(ServerOptions::default()).await;
    let mut client = connect(&serving).await;

    let first = create(&mut client, "Write", "one", "key-a").await;
    let repeat = create(&mut client, "Another title", "two", "key-a").await;

    assert_eq!(first["result"]["repeated"], false);
    assert_eq!(repeat["result"]["repeated"], true);
    assert_eq!(repeat["result"]["card"], first["result"]["card"]);
    assert_eq!(list(&mut client).await.len(), 1);
    serving.stop().await;
}

#[tokio::test]
async fn the_201st_card_is_refused_with_the_cap() {
    let serving = serve_office(ServerOptions::default()).await;
    let mut client = connect(&serving).await;
    for number in 0..CARD_CAP {
        let answer = create(
            &mut client,
            &format!("Card {number}"),
            "",
            &format!("key-{number}"),
        )
        .await;
        assert_eq!(answer["ok"], true, "{answer}");
    }

    let refused = create(&mut client, "One more", "", "key-extra").await;

    assert_eq!(error_text(&refused).0, "invalid", "{refused}");
    assert!(error_text(&refused).1.contains("200"), "{refused}");
    assert_eq!(refused["error"]["fields"][0]["cap"], CARD_CAP);
    assert_eq!(list(&mut client).await.len(), CARD_CAP);
    serving.stop().await;
}

#[tokio::test]
async fn five_server_restarts_keep_every_field_and_the_order_of_200_cards() {
    let mut serving = serve_office(ServerOptions::default()).await;
    let mut client = connect(&serving).await;
    let cards = fill(&mut client, CARD_CAP).await;
    let statuses = ["doing", "blocked", "done"];
    for (step, card) in cards.iter().take(MOVES_BEFORE_RESTART).enumerate() {
        let moved = move_card(&mut client, card, statuses[step % statuses.len()]).await;
        assert_eq!(moved["ok"], true, "{moved}");
    }
    let listed = list(&mut client).await;
    let notes = notes_of(&mut client, &listed).await;

    for restart in 0..RESTARTS {
        let stopped = serving.stop().await;
        serving = serve_again(stopped, LoginSetup::detect()).await;
        let mut client = connect(&serving).await;

        assert_eq!(list(&mut client).await, listed, "restart {restart}");
        assert_eq!(
            notes_of(&mut client, &listed).await,
            notes,
            "restart {restart}"
        );
    }
    serving.stop().await;
}

#[tokio::test]
async fn a_client_without_a_valid_token_gets_nothing() {
    let serving = serve_office(ServerOptions::default()).await;
    let port = serving.office.port;

    let wrong = WireClient::authenticate(port, port, WRONG_TOKEN).await;
    assert!(
        matches!(wrong, Err(HandshakeFailure::Refused(_))),
        "a wrong token must be refused"
    );

    let mut unproven = WireClient::connect(port).await.expect("connect");
    assert!(
        matches!(unproven.receive().await, Received::Text(_)),
        "the challenge comes first"
    );
    unproven
        .send_text(&json!({"id": 1, "type": "board.list"}).to_string())
        .await;
    assert!(
        matches!(unproven.receive().await, Received::Closed(_)),
        "the server answers a request before the handshake with a close"
    );
    serving.stop().await;
}

#[cfg(unix)]
mod agents {
    use std::fs;
    use std::path::Path;

    use super::{Value, json};
    use crate::support::office_client::{Office, wait_for};

    /// The real server binary that the fake CLI runs as the helper.
    const HELPER: &str = env!("CARGO_BIN_EXE_office-harnessd");

    fn board_call_script(records: &Path) -> String {
        let folder = records.display();
        format!(
            "{HELPER} agent-call board.list > {folder}/list.out 2> {folder}/list.err\n\
             printf '%s' $? > {folder}/list.code\nsleep 30\n"
        )
    }

    #[tokio::test]
    async fn an_agent_connection_is_refused_the_board_and_the_refusal_is_recorded() {
        let office = Office::open().await;
        office
            .clis
            .add("claude", &board_call_script(office.records_path()));
        let mut client = office.client().await;
        let agent = client.create_agent(&office, "Ana", "claude", None).await;
        client.start(&agent).await;

        let out = wait_for("the helper's answer", || {
            fs::read_to_string(office.records_path().join("list.code"))
                .ok()
                .filter(|code| !code.is_empty())?;
            fs::read_to_string(office.records_path().join("list.out"))
                .ok()
                .filter(|text| !text.is_empty())
        })
        .await;

        let answer: Value = serde_json::from_str(out.trim()).expect("json");
        assert_eq!(answer["ok"], false, "{answer}");
        assert_eq!(answer["error"]["code"], "refused", "{answer}");
        let actions = client
            .ask("agent.actions", json!({"agent_id": agent}))
            .await;
        let refusals = actions["result"]
            .as_array()
            .expect("entries")
            .iter()
            .filter(|entry| entry["action"] == "refused")
            .count();
        assert_eq!(refusals, 1, "{actions}");
        assert_eq!(super::list(&mut client).await.len(), 0);
        office.serving.stop().await;
    }
}

#[cfg(unix)]
#[tokio::test]
async fn the_database_file_is_owner_only_once_the_board_holds_cards() {
    use std::os::unix::fs::PermissionsExt;

    let serving = serve_office(ServerOptions::default()).await;
    let mut client = connect(&serving).await;
    create(&mut client, "Write", "a note", "key-a").await;

    let mode = std::fs::metadata(serving.office.config.database_path())
        .expect("metadata")
        .permissions()
        .mode()
        & 0o777;

    assert_eq!(mode, 0o600);
    serving.stop().await;
}

/// An office with no agent and no project, for a board that never names one.
struct EmptyOffice;

impl OfficeDirectory for EmptyOffice {
    fn agent_exists(&self, _id: &str) -> Result<bool, BoardApplicationError> {
        Ok(false)
    }

    fn project_exists(&self, _id: &str) -> Result<bool, BoardApplicationError> {
        Ok(false)
    }

    fn live_agent_ids(&self) -> Result<HashSet<String>, BoardApplicationError> {
        Ok(HashSet::new())
    }

    fn live_project_ids(&self) -> Result<HashSet<String>, BoardApplicationError> {
        Ok(HashSet::new())
    }
}

/// A server whose board store runs on a connection that is capped at the
/// current size of the database, so the next growth hits `SQLITE_FULL`, the
/// error that a full disk produces.
async fn serve_with_a_full_disk() -> ServingOffice {
    let mut office = bind_office(ServerOptions::default()).await;
    let connection = bootstrap::open_database(&office.config.database_path()).expect("database");
    let pages: i64 = connection
        .query_row("PRAGMA page_count", [], |row| row.get(0))
        .expect("pages");
    connection
        .execute_batch(&format!("PRAGMA max_page_count = {pages}"))
        .expect("cap");
    office.services.board = build_board_services(
        Arc::new(Mutex::new(connection)),
        Arc::new(EmptyOffice),
        office.config.attachments_folder_path(),
        &office.log,
    )
    .expect("board services");
    drop(office.server.take());
    let server = Server::bind(
        &office.config,
        &office.services,
        &office.log,
        ServerOptions::default(),
    )
    .await
    .expect("bind");
    office.port = server.port();
    office.server = Some(server);
    serve_bound(office)
}

#[tokio::test]
async fn the_start_sweep_removes_an_orphan_file_and_a_part_file() {
    let office = bind_office(ServerOptions::default()).await;
    let folder = office.config.attachments_folder_path();
    std::fs::create_dir_all(&folder).expect("folder");
    let orphan = folder.join("11111111-1111-4111-8111-111111111111");
    let part = folder.join("22222222-2222-4222-8222-222222222222.part");
    std::fs::write(&orphan, b"no row").expect("orphan");
    std::fs::write(&part, b"unfinished").expect("part file");
    let connection = bootstrap::open_database(&office.config.database_path()).expect("database");

    build_board_services(
        Arc::new(Mutex::new(connection)),
        Arc::new(EmptyOffice),
        folder,
        &office.log,
    )
    .expect("board services");

    assert!(!orphan.exists());
    assert!(!part.exists());
}

#[tokio::test]
async fn a_store_failure_answers_internal_raises_storage_error_and_keeps_the_board() {
    let serving = serve_with_a_full_disk().await;
    let mut writer = connect(&serving).await;
    let mut watcher = connect(&serving).await;

    let mut kept = 0;
    let failure = loop {
        assert!(
            kept < MOST_CREATES_BEFORE_A_FULL_DISK,
            "the capped database never filled"
        );
        let answer = create(
            &mut writer,
            &title_of(kept),
            &note_of(kept),
            &format!("key-{kept}"),
        )
        .await;
        if answer["ok"] == false {
            break answer;
        }
        kept += 1;
    };

    assert_eq!(error_text(&failure).0, "internal", "{failure}");
    let alert = timeout(LIVE_UPDATE_LIMIT, watcher.next_event("storage.error"))
        .await
        .expect("storage.error reaches the other window");
    assert_eq!(alert["message"], error_text(&failure).1);
    assert_eq!(list(&mut writer).await.len(), kept);
    serving.stop().await;
}

#[tokio::test]
async fn a_full_board_of_long_notes_lists_within_the_frame_limit_and_reads_one_note() {
    let serving = serve_office(ServerOptions::default()).await;
    let mut client = connect(&serving).await;
    let cards = fill(&mut client, CARD_CAP).await;
    let list_id = client.send("board.list", json!({})).await;
    let list_answer = client.answer_of(list_id).await;
    let list_frame_bytes = list_answer.to_string().len();

    let got = client
        .ask("board.get", json!({"card_id": cards[CARD_CAP - 1]["id"]}))
        .await;

    assert_eq!(
        list_answer["result"]["cards"]
            .as_array()
            .expect("cards")
            .len(),
        CARD_CAP
    );
    assert!(
        list_frame_bytes < MAX_FRAME_BYTES,
        "{list_frame_bytes} bytes"
    );
    assert_eq!(got["result"]["card"]["note"], note_of(CARD_CAP - 1));
    assert!(got.to_string().len() < MAX_FRAME_BYTES);
    serving.stop().await;
}

#[tokio::test]
async fn the_list_the_card_and_the_event_carry_when_a_card_was_made_and_changed() {
    let serving = serve_office(ServerOptions::default()).await;
    let mut mover = connect(&serving).await;
    let mut watcher = connect(&serving).await;
    let created = create(&mut mover, "Write", "a note", "key-a").await;
    let card = created["result"]["card"].clone();
    assert!(
        card["created_at"].as_i64().is_some_and(|time| time > 0),
        "{card}"
    );
    assert_eq!(card["changed_at"], card["created_at"]);
    watcher.next_event("board.card_changed").await;

    move_card(&mut mover, &card, "doing").await;
    let event = watcher.next_event("board.card_changed").await;
    let listed = list(&mut mover).await;
    let read = mover.ask("board.get", json!({"card_id": card["id"]})).await;

    for shown in [&event["card"], &listed[0], &read["result"]["card"]] {
        assert_eq!(shown["created_at"], card["created_at"], "{shown}");
        assert!(
            shown["changed_at"].as_i64() >= card["created_at"].as_i64(),
            "{shown}"
        );
    }
    serving.stop().await;
}
