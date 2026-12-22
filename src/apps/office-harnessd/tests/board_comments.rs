// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! Comments of the person on a card (0090/FR-007) through a real server and
//! two windows: kept and shown in the second window within 2 seconds, the
//! text rules and the cap named, edit and delete, and the card version left
//! alone so that an open body edit still saves.

mod support;

use std::time::Duration;

use serde_json::{Value, json};
use support::office_client::{Client, Office};
use tokio::time::timeout;

const LIVE_UPDATE_LIMIT: Duration = Duration::from_secs(2);
const COMMENT_CAP: usize = 500;
const LONGEST_COMMENT: usize = 4000;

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

async fn comment(client: &mut Client, card_id: &Value, text: &str) -> Value {
    client
        .ask(
            "board.comment.add",
            json!({"card_id": card_id, "text": text}),
        )
        .await
}

fn rule_of(answer: &Value) -> &str {
    assert_eq!(answer["error"]["code"], "invalid", "{answer}");
    answer["error"]["fields"][0]["rule"]
        .as_str()
        .expect("the rule is named")
}

#[tokio::test]
async fn a_comment_shows_in_a_second_window_within_two_seconds_and_leaves_the_card_version() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let mut watcher = office.client().await;
    let card = card_of(&mut client, "Task").await;

    let posted = comment(&mut client, &card["id"], "First comment").await;
    let seen = timeout(
        LIVE_UPDATE_LIMIT,
        watcher.next_event("board.comment_changed"),
    )
    .await
    .expect("the second window sees the comment within 2 seconds");

    assert_eq!(posted["ok"], true, "{posted}");
    assert_eq!(seen["card_id"], card["id"]);
    assert_eq!(seen["comment"]["text"], "First comment");
    assert_eq!(seen["comment"]["author"], json!({"kind": "person"}));
    assert!(seen["comment"]["created_at"].is_i64());
    let read = client
        .ask("board.get", json!({"card_id": card["id"]}))
        .await;
    assert_eq!(read["result"]["card"]["version"], card["version"]);
    assert_eq!(read["result"]["card"]["revision"], card["revision"]);
    assert_eq!(read["result"]["comments"][0]["text"], "First comment");
    office.serving.stop().await;
}

#[tokio::test]
async fn an_open_body_edit_still_saves_while_comments_arrive() {
    let office = Office::open().await;
    let mut editor = office.client().await;
    let mut commenter = office.client().await;
    let card = card_of(&mut editor, "Task").await;

    for number in 0..3 {
        let posted = comment(&mut commenter, &card["id"], &format!("Comment {number}")).await;
        assert_eq!(posted["ok"], true, "{posted}");
    }
    let saved = editor
        .ask(
            "board.update",
            json!({"card_id": card["id"], "expected_version": card["version"],
                   "note": "an edited body"}),
        )
        .await;

    assert_eq!(saved["ok"], true, "{saved}");
    assert_eq!(saved["result"]["changed"], true, "{saved}");
    office.serving.stop().await;
}

#[tokio::test]
async fn a_comment_that_breaks_a_rule_is_refused_with_the_rule_named_and_the_cap_holds() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let card = card_of(&mut client, "Task").await;

    let too_long = comment(&mut client, &card["id"], &"a".repeat(LONGEST_COMMENT + 1)).await;
    let blank = comment(&mut client, &card["id"], "   ").await;
    let longest = comment(&mut client, &card["id"], &"a".repeat(LONGEST_COMMENT)).await;
    for number in 1..COMMENT_CAP {
        let kept = comment(&mut client, &card["id"], &format!("Comment {number}")).await;
        assert_eq!(kept["ok"], true, "comment {number}: {kept}");
    }
    let over = comment(&mut client, &card["id"], "One too many").await;

    assert_eq!(rule_of(&too_long), "too_long");
    assert_eq!(rule_of(&blank), "blank");
    assert_eq!(longest["ok"], true, "{longest}");
    assert_eq!(over["error"]["code"], "invalid", "{over}");
    assert_eq!(over["error"]["fields"][0]["cap"], COMMENT_CAP);
    let read = client
        .ask("board.get", json!({"card_id": card["id"]}))
        .await;
    let kept = read["result"]["comments"].as_array().expect("comments");
    assert_eq!(kept.len(), COMMENT_CAP);
    office.serving.stop().await;
}

#[tokio::test]
async fn the_person_edits_and_deletes_a_comment_and_every_window_hears_it() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let mut watcher = office.client().await;
    let card = card_of(&mut client, "Task").await;
    let posted = comment(&mut client, &card["id"], "Draft").await;
    let comment_id = posted["result"]["comment"]["id"].clone();

    let edited = client
        .ask(
            "board.comment.edit",
            json!({"comment_id": comment_id, "text": "Final"}),
        )
        .await;
    let deleted = client
        .ask("board.comment.delete", json!({"comment_id": comment_id}))
        .await;
    let gone = client
        .ask("board.comment.delete", json!({"comment_id": comment_id}))
        .await;

    assert_eq!(edited["result"]["comment"]["text"], "Final", "{edited}");
    assert!(edited["result"]["comment"]["edited_at"].is_i64());
    assert_eq!(deleted["ok"], true, "{deleted}");
    assert_eq!(gone["error"]["code"], "not_found", "{gone}");
    let removed = timeout(
        LIVE_UPDATE_LIMIT,
        watcher.next_event("board.comment_deleted"),
    )
    .await
    .expect("the second window hears the delete within 2 seconds");
    assert_eq!(removed["comment_id"], comment_id);
    let entry = timeout(
        LIVE_UPDATE_LIMIT,
        watcher.next_event("board.activity_added"),
    )
    .await
    .expect("the second window gets the activity entry");
    assert_eq!(entry["entry"]["kind"], "comment_removed");
    let read = client
        .ask("board.get", json!({"card_id": card["id"]}))
        .await;
    assert_eq!(read["result"]["comments"], json!([]));
    assert_eq!(read["result"]["activity"][0]["kind"], "comment_removed");
    assert_eq!(read["result"]["activity_trimmed"], false);
    office.serving.stop().await;
}

#[tokio::test]
async fn a_retried_comment_keeps_one_and_the_same_key_on_another_card_keeps_its_own() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let first = card_of(&mut client, "First").await;
    let second = card_of(&mut client, "Second").await;
    let keyed = |card: &Value| json!({"card_id": card["id"], "text": "Hi", "request_key": "k1"});

    let kept = client.ask("board.comment.add", keyed(&first)).await;
    let retried = client.ask("board.comment.add", keyed(&first)).await;
    let other = client.ask("board.comment.add", keyed(&second)).await;

    assert_eq!(retried["result"]["repeated"], true, "{retried}");
    assert_eq!(retried["result"]["comment"], kept["result"]["comment"]);
    assert_eq!(other["result"]["repeated"], false, "{other}");
    for card in [&first, &second] {
        let read = client
            .ask("board.get", json!({"card_id": card["id"]}))
            .await;
        assert_eq!(read["result"]["comments"].as_array().map(Vec::len), Some(1));
    }
    office.serving.stop().await;
}
