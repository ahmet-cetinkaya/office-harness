// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! Attachments of the person on a card (0090/FR-010, FR-011) through a real
//! server and its windows: a file travels up and down in parts, every refusal
//! leaves no file, a stale or abandoned upload is dropped with its part file,
//! and a delete of an attachment or a card removes the files.

mod support;

use std::path::PathBuf;
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use support::fake_cli::FakeClis;
use support::office_client::{Client, Office, wait_for};
use tokio::time::timeout;

const LIVE_UPDATE_LIMIT: Duration = Duration::from_secs(2);
const PART_BYTES: usize = 512 * 1024;
const TEN_MIB: usize = 10 * 1024 * 1024;
const ELEVEN_MIB: usize = 11 * 1024 * 1024;
const SHORT_IDLE_TIMEOUT: Duration = Duration::from_millis(300);
const OPEN_UPLOAD_CAP: usize = 4;
const CARD_ATTACHMENT_CAP: usize = 20;
const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

/// A PNG start followed by a pattern that no part boundary can hide.
fn png_of(length: usize) -> Vec<u8> {
    let mut bytes = PNG_SIGNATURE.to_vec();
    bytes.extend(
        (0..length - PNG_SIGNATURE.len())
            .map(|index| u8::try_from(index % 251).expect("below 251")),
    );
    bytes
}

fn attachments_folder(office: &Office) -> PathBuf {
    office.serving.office.config.attachments_folder_path()
}

fn files_in(office: &Office) -> Vec<String> {
    std::fs::read_dir(attachments_folder(office))
        .expect("folder")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect()
}

fn assert_no_files(office: &Office) {
    assert_eq!(files_in(office), Vec::<String>::new());
}

async fn card_of(client: &mut Client, title: &str) -> Value {
    let created = client
        .ask(
            "board.create",
            json!({"title": title, "note": "a note", "status": "todo", "request_key": title}),
        )
        .await;
    assert_eq!(created["ok"], true, "{created}");
    created["result"]["card"].clone()
}

async fn begin(client: &mut Client, card_id: &Value, name: &str, size: usize) -> Value {
    client
        .ask(
            "board.attachment.begin",
            json!({"card_id": card_id, "name": name, "size": size}),
        )
        .await
}

async fn send_part(client: &mut Client, upload_id: &Value, index: usize, bytes: &[u8]) -> Value {
    client
        .ask(
            "board.attachment.part",
            json!({"upload_id": upload_id, "index": index, "data": STANDARD.encode(bytes)}),
        )
        .await
}

async fn finish(client: &mut Client, upload_id: &Value) -> Value {
    client
        .ask("board.attachment.finish", json!({"upload_id": upload_id}))
        .await
}

/// Begin, every part, finish; answers the answer of the finish.
async fn upload(client: &mut Client, card_id: &Value, name: &str, bytes: &[u8]) -> Value {
    let begun = begin(client, card_id, name, bytes.len()).await;
    assert_eq!(begun["ok"], true, "{begun}");
    let upload_id = begun["result"]["upload_id"].clone();
    for (index, part) in bytes.chunks(PART_BYTES).enumerate() {
        let sent = send_part(client, &upload_id, index, part).await;
        assert_eq!(sent["ok"], true, "{sent}");
    }
    finish(client, &upload_id).await
}

async fn read_all(client: &mut Client, attachment_id: &Value) -> Vec<u8> {
    let mut bytes = Vec::new();
    loop {
        let part = client
            .ask(
                "board.attachment.read",
                json!({"attachment_id": attachment_id, "offset": bytes.len()}),
            )
            .await;
        assert_eq!(part["ok"], true, "{part}");
        let data = STANDARD
            .decode(part["result"]["data"].as_str().expect("data"))
            .expect("base64");
        assert!(data.len() <= PART_BYTES);
        bytes.extend(data);
        if part["result"]["end"] == true {
            assert_eq!(part["result"]["size"], bytes.len());
            return bytes;
        }
    }
}

fn short_idle_options() -> ServerOptions {
    ServerOptions {
        upload_idle_timeout: SHORT_IDLE_TIMEOUT,
        ..ServerOptions::default()
    }
}

#[tokio::test]
async fn a_10_mb_file_goes_up_in_parts_and_reads_back_identical_in_parts() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let mut watcher = office.client().await;
    let card = card_of(&mut client, "Task").await;
    let bytes = png_of(TEN_MIB);

    let finished = upload(&mut client, &card["id"], "big.png", &bytes).await;

    assert_eq!(finished["ok"], true, "{}", &finished.to_string()[..200]);
    let attachment = finished["result"]["attachment"].clone();
    assert_eq!(attachment["size"], TEN_MIB);
    assert_eq!(attachment["kind"], "png");
    let seen = timeout(
        LIVE_UPDATE_LIMIT,
        watcher.next_event("board.attachment_changed"),
    )
    .await
    .expect("the second window sees the attachment within 2 seconds");
    assert_eq!(seen["attachment"]["id"], attachment["id"]);
    assert_eq!(read_all(&mut client, &attachment["id"]).await, bytes);
    let read = client
        .ask("board.get", json!({"card_id": card["id"]}))
        .await;
    assert_eq!(read["result"]["attachments"][0]["id"], attachment["id"]);
    assert_eq!(read["result"]["attachments"][0]["missing"], false);
    assert_eq!(read["result"]["card"]["version"], card["version"]);
    assert_eq!(read["result"]["card"]["revision"], card["revision"]);
    assert_eq!(read["result"]["activity"][0]["kind"], "attachment_added");
    assert_eq!(files_in(&office).len(), 1);
    office.serving.stop().await;
}

#[tokio::test]
async fn the_card_list_counts_the_attachments_of_each_card() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let card = card_of(&mut client, "Task").await;
    let other = card_of(&mut client, "Other").await;
    upload(&mut client, &card["id"], "a.png", &png_of(64)).await;
    upload(&mut client, &card["id"], "b.png", &png_of(64)).await;

    let listed = client.ask("board.list", json!({})).await;

    let count_of = |id: &Value| {
        listed["result"]["cards"]
            .as_array()
            .expect("cards")
            .iter()
            .find(|candidate| candidate["id"] == *id)
            .expect("card")["attachment_count"]
            .clone()
    };
    assert_eq!(count_of(&card["id"]), 2);
    assert_eq!(count_of(&other["id"]), 0);
    office.serving.stop().await;
}

#[tokio::test]
async fn an_upload_with_no_part_for_the_idle_time_is_dropped_with_its_part_file() {
    let office = Office::open_with_options(FakeClis::new(), short_idle_options()).await;
    let mut client = office.client().await;
    let card = card_of(&mut client, "Task").await;
    let bytes = png_of(64);
    let begun = begin(&mut client, &card["id"], "a.png", bytes.len()).await;
    let upload_id = begun["result"]["upload_id"].clone();
    assert_eq!(
        send_part(&mut client, &upload_id, 0, &bytes).await["ok"],
        true
    );
    assert_eq!(files_in(&office).len(), 1);

    wait_for("the stale part file to go", || {
        files_in(&office).is_empty().then_some(())
    })
    .await;
    let late = finish(&mut client, &upload_id).await;

    assert_eq!(late["error"]["code"], "not_found", "{late}");
    assert_no_files(&office);
    office.serving.stop().await;
}

#[tokio::test]
async fn a_part_keeps_an_upload_alive() {
    let office = Office::open_with_options(FakeClis::new(), short_idle_options()).await;
    let mut client = office.client().await;
    let card = card_of(&mut client, "Task").await;
    let bytes = png_of(64);
    let begun = begin(&mut client, &card["id"], "a.png", bytes.len()).await;
    let upload_id = begun["result"]["upload_id"].clone();

    for index in 0..4 {
        tokio::time::sleep(SHORT_IDLE_TIMEOUT / 2).await;
        let sent = send_part(&mut client, &upload_id, index, &bytes[index * 16..][..16]).await;
        assert_eq!(sent["ok"], true, "{sent}");
    }
    let finished = finish(&mut client, &upload_id).await;

    assert_eq!(finished["ok"], true, "{finished}");
    office.serving.stop().await;
}

#[tokio::test]
async fn an_upload_is_dropped_when_its_connection_closes() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let card = card_of(&mut client, "Task").await;
    begin(&mut client, &card["id"], "a.png", 64).await;
    assert_eq!(files_in(&office).len(), 1);

    drop(client);

    wait_for("the part file to go with the connection", || {
        files_in(&office).is_empty().then_some(())
    })
    .await;
    office.serving.stop().await;
}

#[tokio::test]
async fn a_refused_file_leaves_no_file() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let card = card_of(&mut client, "Task").await;

    let too_large = begin(&mut client, &card["id"], "big.png", ELEVEN_MIB).await;
    let script = begin(&mut client, &card["id"], "run.sh", 10).await;
    let svg = begin(&mut client, &card["id"], "drawing.svg", 10).await;
    let wrong_signature = upload(&mut client, &card["id"], "fake.png", b"<script>1</script>").await;
    let wrong_size = {
        let begun = begin(&mut client, &card["id"], "a.png", 100).await;
        let upload_id = begun["result"]["upload_id"].clone();
        send_part(&mut client, &upload_id, 0, &png_of(64)).await;
        finish(&mut client, &upload_id).await
    };

    for refused in [&too_large, &script, &svg, &wrong_signature, &wrong_size] {
        assert_eq!(refused["error"]["code"], "invalid", "{refused}");
    }
    assert_no_files(&office);
    office.serving.stop().await;
}

#[tokio::test]
async fn the_21st_file_of_a_card_is_refused() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let card = card_of(&mut client, "Task").await;
    for number in 0..CARD_ATTACHMENT_CAP {
        let kept = upload(
            &mut client,
            &card["id"],
            &format!("{number}.png"),
            &png_of(64),
        )
        .await;
        assert_eq!(kept["ok"], true, "{kept}");
    }

    let refused = begin(&mut client, &card["id"], "one-more.png", 64).await;

    assert_eq!(refused["error"]["code"], "invalid", "{refused}");
    assert_eq!(files_in(&office).len(), CARD_ATTACHMENT_CAP);
    office.serving.stop().await;
}

#[tokio::test]
async fn a_delete_removes_the_row_and_the_file_and_tells_the_other_window() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let mut watcher = office.client().await;
    let card = card_of(&mut client, "Task").await;
    let kept = upload(&mut client, &card["id"], "a.png", &png_of(64)).await;
    let id = kept["result"]["attachment"]["id"].clone();

    let deleted = client
        .ask("board.attachment.delete", json!({"attachment_id": id}))
        .await;
    let seen = timeout(
        LIVE_UPDATE_LIMIT,
        watcher.next_event("board.attachment_removed"),
    )
    .await
    .expect("the second window sees the removal within 2 seconds");

    assert_eq!(deleted["ok"], true, "{deleted}");
    assert_eq!(seen["attachment_id"], id);
    assert_eq!(seen["card_id"], card["id"]);
    let read = client
        .ask("board.get", json!({"card_id": card["id"]}))
        .await;
    assert_eq!(read["result"]["attachments"], json!([]));
    assert_eq!(read["result"]["activity"][0]["kind"], "attachment_removed");
    assert_no_files(&office);
    office.serving.stop().await;
}

#[tokio::test]
async fn a_card_delete_removes_the_files_of_its_attachments() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let card = card_of(&mut client, "Task").await;
    upload(&mut client, &card["id"], "a.png", &png_of(64)).await;
    upload(&mut client, &card["id"], "b.png", &png_of(64)).await;
    assert_eq!(files_in(&office).len(), 2);

    let deleted = client
        .ask(
            "board.delete",
            json!({"card_id": card["id"], "expected_version": card["version"]}),
        )
        .await;

    assert_eq!(deleted["ok"], true, "{deleted}");
    assert_no_files(&office);
    office.serving.stop().await;
}

#[tokio::test]
async fn a_connection_may_hold_four_uploads_and_not_a_fifth() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let mut other = office.client().await;
    let card = card_of(&mut client, "Task").await;
    for number in 0..OPEN_UPLOAD_CAP {
        let begun = begin(&mut client, &card["id"], &format!("{number}.png"), 64).await;
        assert_eq!(begun["ok"], true, "{begun}");
    }

    let fifth = begin(&mut client, &card["id"], "fifth.png", 64).await;
    let from_other_connection = begin(&mut other, &card["id"], "other.png", 64).await;

    assert_eq!(fifth["error"]["code"], "refused", "{fifth}");
    assert_eq!(from_other_connection["ok"], true, "{from_other_connection}");
    assert_eq!(files_in(&office).len(), OPEN_UPLOAD_CAP + 1);
    office.serving.stop().await;
}

#[tokio::test]
async fn a_part_from_another_connection_is_refused_and_the_upload_goes_on() {
    let office = Office::open().await;
    let mut owner = office.client().await;
    let mut stranger = office.client().await;
    let card = card_of(&mut owner, "Task").await;
    let bytes = png_of(64);
    let begun = begin(&mut owner, &card["id"], "a.png", bytes.len()).await;
    let upload_id = begun["result"]["upload_id"].clone();

    let refused = send_part(&mut stranger, &upload_id, 0, &bytes).await;
    let refused_finish = finish(&mut stranger, &upload_id).await;
    let sent = send_part(&mut owner, &upload_id, 0, &bytes).await;
    let finished = finish(&mut owner, &upload_id).await;

    assert_eq!(refused["error"]["code"], "not_found", "{refused}");
    assert_eq!(refused_finish["error"]["code"], "not_found");
    assert_eq!(sent["ok"], true, "{sent}");
    assert_eq!(finished["ok"], true, "{finished}");
    office.serving.stop().await;
}

#[tokio::test]
async fn a_finish_for_an_upload_of_a_deleted_card_is_refused_and_leaves_no_file() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let card = card_of(&mut client, "Task").await;
    let bytes = png_of(64);
    let begun = begin(&mut client, &card["id"], "a.png", bytes.len()).await;
    let upload_id = begun["result"]["upload_id"].clone();
    send_part(&mut client, &upload_id, 0, &bytes).await;
    let deleted = client
        .ask(
            "board.delete",
            json!({"card_id": card["id"], "expected_version": card["version"]}),
        )
        .await;
    assert_eq!(deleted["ok"], true, "{deleted}");

    let finished = finish(&mut client, &upload_id).await;

    assert_eq!(finished["error"]["code"], "not_found", "{finished}");
    assert_no_files(&office);
    office.serving.stop().await;
}

#[tokio::test]
async fn a_file_that_is_gone_from_the_disk_answers_missing() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let card = card_of(&mut client, "Task").await;
    let kept = upload(&mut client, &card["id"], "a.png", &png_of(64)).await;
    let id = kept["result"]["attachment"]["id"].clone();
    std::fs::remove_file(attachments_folder(&office).join(id.as_str().expect("id")))
        .expect("remove");

    let read = client
        .ask(
            "board.attachment.read",
            json!({"attachment_id": id, "offset": 0}),
        )
        .await;
    let card_answer = client
        .ask("board.get", json!({"card_id": card["id"]}))
        .await;

    assert_eq!(read["ok"], true, "{read}");
    assert_eq!(read["result"]["missing"], true);
    assert_eq!(read["result"]["end"], true);
    assert_eq!(card_answer["result"]["attachments"][0]["missing"], true);
    office.serving.stop().await;
}
