// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! Comments of agents on a card (0090/FR-008) through a real server, real
//! agent sessions, and the real helper: a board agent and the card assignee
//! agent comment and read; any other agent, an archived agent, a comment edit
//! or delete by an agent, and the 21st comment in a minute are refused and
//! recorded; an agent comment adds nothing to Needs you, no notification, and
//! types nothing; a granted secret value is cleaned from comment and body.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use board_domain::{COMMENT_CAP, COMMENT_MAX_CHARS};
use hierarchy_domain::Role;
use serde_json::{Value, json};
use support::lead::place;
use support::office_client::{Client, Office, error_text};
use support::secret_agents::{
    Caller, FIRST_VALUE, actions_of, call, caller_of, contains, data_folder_bytes, grant, helper,
    save,
};
use tokio::time::timeout;

const LIVE_UPDATE_LIMIT: Duration = Duration::from_secs(2);
const COMMENTS_PER_MINUTE: usize = 20;
const PLACEHOLDER: &str = "[secret API_KEY]";

/// A board agent `Boss` (the CEO), the card assignee `Worker`, and `Other`, a
/// member that holds no card. Each session hands its environment over and records
/// every byte that its terminal receives.
struct Fixture {
    office: Office,
    client: Client,
    boss_id: String,
    boss: Caller,
    worker_id: String,
    worker: Caller,
    other_id: String,
    other: Caller,
}

fn session_body(records: &Path, name: &str) -> String {
    let folder = records.display();
    format!(
        "env > {folder}/{name}.part\nmv {folder}/{name}.part {folder}/{name}.env\n\
         stty raw echo\ncat >> {folder}/{name}.typed\n"
    )
}

async fn started(office: &Office, client: &mut Client, name: &str) -> (String, Caller) {
    office
        .clis
        .add(name, &session_body(office.records_path(), name));
    let id = client.create_agent(office, name, name, None).await;
    client.start(&id).await;
    (id, caller_of(office.records_path(), name).await)
}

async fn fixture() -> Fixture {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (boss_id, boss) = started(&office, &mut client, "Boss").await;
    place(&office, &boss_id, Role::Ceo, None);
    // A member sits under a team lead, which needs no session of its own.
    let lead_id = client.create_agent(&office, "Lead", "Lead", None).await;
    place(&office, &lead_id, Role::Lead, Some(&boss_id));
    let (worker_id, worker) = started(&office, &mut client, "Worker").await;
    place(&office, &worker_id, Role::Member, Some(&lead_id));
    let (other_id, other) = started(&office, &mut client, "Other").await;
    place(&office, &other_id, Role::Member, Some(&lead_id));
    Fixture {
        office,
        client,
        boss_id,
        boss,
        worker_id,
        worker,
        other_id,
        other,
    }
}

impl Fixture {
    /// A card that the person made, held by `Worker`.
    async fn card_of_worker(&mut self, title: &str) -> Value {
        let created = self
            .client
            .ask(
                "board.create",
                json!({"title": title, "note": "a note", "status": "todo",
                       "request_key": title, "assignee_id": self.worker_id}),
            )
            .await;
        assert_eq!(created["ok"], true, "{created}");
        created["result"]["card"].clone()
    }

    async fn needs_you_count(&mut self) -> usize {
        let answer = self.client.ask("needs_you.list", json!({})).await;
        answer["result"]["items"].as_array().expect("items").len()
    }

    async fn notification_count(&mut self) -> usize {
        let answer = self.client.ask("notification.list", json!({})).await;
        answer["result"].as_array().expect("notifications").len()
    }

    fn typed_path(&self, name: &str) -> PathBuf {
        self.office.records_path().join(format!("{name}.typed"))
    }

    async fn refusals_of(&mut self, agent_id: &str) -> Vec<Value> {
        actions_of(&mut self.client, agent_id)
            .await
            .into_iter()
            .filter(|entry| entry["action"] == "refused")
            .collect()
    }

    async fn comments_of(&mut self, card_id: &Value) -> Vec<Value> {
        let read = self
            .client
            .ask("board.get", json!({"card_id": card_id}))
            .await;
        read["result"]["comments"]
            .as_array()
            .expect("comments")
            .clone()
    }
}

fn comment_fields(card: &Value, text: &str) -> Value {
    json!({"card_id": card["id"], "text": text})
}

fn refusal_of(answer: &Value) -> &str {
    let (code, message) = error_text(answer);
    assert_eq!(code, "refused", "{answer}");
    message
}

#[tokio::test]
async fn the_person_a_board_agent_and_the_assignee_each_comment_and_a_second_window_sees_all_three()
{
    let mut fixture = fixture().await;
    let mut watcher = fixture.office.client().await;
    let card = fixture.card_of_worker("Task").await;
    let items_before = fixture.needs_you_count().await;
    let notifications_before = fixture.notification_count().await;

    let person = fixture
        .client
        .ask(
            "board.comment.add",
            comment_fields(&card, "From the person"),
        )
        .await;
    let boss = call(
        &fixture.boss,
        "board.comment.add",
        &comment_fields(&card, "From the boss"),
    )
    .await;
    let worker = call(
        &fixture.worker,
        "board.comment.add",
        &comment_fields(&card, "From the worker"),
    )
    .await;

    let mut seen = Vec::new();
    for _ in 0..3 {
        let event = timeout(
            LIVE_UPDATE_LIMIT,
            watcher.next_event("board.comment_changed"),
        )
        .await
        .expect("the second window sees each comment within 2 seconds");
        seen.push(event["comment"].clone());
    }
    for answer in [&person, &boss, &worker] {
        assert_eq!(answer["ok"], true, "{answer}");
    }
    assert_eq!(seen[0]["author"], json!({"kind": "person"}));
    assert_eq!(
        seen[1]["author"],
        json!({"kind": "agent", "id": fixture.boss_id, "name": "Boss"})
    );
    assert_eq!(
        seen[2]["author"],
        json!({"kind": "agent", "id": fixture.worker_id, "name": "Worker"})
    );
    assert!(seen.iter().all(|comment| comment["created_at"].is_i64()));
    assert_eq!(fixture.needs_you_count().await, items_before);
    assert_eq!(fixture.notification_count().await, notifications_before);
    for name in ["Boss", "Worker", "Other"] {
        let typed = fs::read(fixture.typed_path(name)).unwrap_or_default();
        assert!(typed.is_empty(), "{name}'s terminal received {typed:?}");
    }
    let read = fixture
        .client
        .ask("board.get", json!({"card_id": card["id"]}))
        .await;
    assert_eq!(read["result"]["card"]["version"], card["version"]);
    assert_eq!(read["result"]["card"]["changer"], card["changer"]);
    fixture.office.serving.stop().await;
}

/// SC-011: a mention is only a name; it reaches no agent and opens no card.
#[tokio::test]
async fn a_comment_that_mentions_two_agents_answers_both_ids_and_sends_nothing() {
    let mut fixture = fixture().await;
    let card = fixture.card_of_worker("Task").await;
    let agents_before = fixture.client.ask("agent.list", json!({})).await;
    let items_before = fixture.needs_you_count().await;
    let notifications_before = fixture.notification_count().await;
    let text = format!(
        "[@Worker](mention:{}) and [@Other](mention:{}), not [@Nobody](mention:nobody)",
        fixture.worker_id, fixture.other_id
    );
    let both_ids = json!([fixture.worker_id, fixture.other_id]);

    let by_person = fixture
        .client
        .ask("board.comment.add", comment_fields(&card, &text))
        .await;
    let by_agent = call(
        &fixture.boss,
        "board.comment.add",
        &comment_fields(&card, &text),
    )
    .await;

    for answer in [&by_person, &by_agent] {
        assert_eq!(
            answer["result"]["comment"]["mention_ids"], both_ids,
            "{answer}"
        );
    }
    let read = call(
        &fixture.worker,
        "board.get",
        &json!({"card_id": card["id"]}),
    )
    .await;
    assert_eq!(read["result"]["comments"][0]["mention_ids"], both_ids);
    let refused = call(&fixture.other, "board.get", &json!({"card_id": card["id"]})).await;
    refusal_of(&refused);

    let agents_after = fixture.client.ask("agent.list", json!({})).await;
    assert_eq!(
        agents_after["result"], agents_before["result"],
        "no task text"
    );
    assert_eq!(fixture.needs_you_count().await, items_before);
    assert_eq!(fixture.notification_count().await, notifications_before);
    for (name, id) in [
        ("Worker", fixture.worker_id.clone()),
        ("Other", fixture.other_id.clone()),
    ] {
        let typed = fs::read(fixture.typed_path(name)).unwrap_or_default();
        assert!(typed.is_empty(), "{name}'s terminal received {typed:?}");
        let has_directive = actions_of(&mut fixture.client, &id)
            .await
            .iter()
            .any(|entry| {
                entry["action"]
                    .as_str()
                    .is_some_and(|action| action.contains("directive"))
            });
        assert!(!has_directive, "{name} got a directive");
    }
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn three_requests_of_a_member_that_is_not_the_assignee_are_refused_and_recorded() {
    let mut fixture = fixture().await;
    let card = fixture.card_of_worker("Task").await;
    let requests = [
        ("board.get", json!({"card_id": card["id"]})),
        ("board.comment.add", comment_fields(&card, "Sneaky")),
        ("board.list", json!({})),
    ];

    for (kind, fields) in &requests {
        let answer = call(&fixture.other, kind, fields).await;
        assert!(
            refusal_of(&answer).starts_with("the board is for CEO and team lead agents"),
            "{answer}"
        );
    }

    let other_id = fixture.other_id.clone();
    assert_eq!(fixture.refusals_of(&other_id).await.len(), requests.len());
    assert_eq!(fixture.comments_of(&card["id"]).await.len(), 0);
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn mine_answers_only_the_cards_of_the_assignee_without_their_bodies() {
    let mut fixture = fixture().await;
    let own = fixture.card_of_worker("Own").await;
    let other_card = fixture
        .client
        .ask(
            "board.create",
            json!({"title": "Not mine", "note": "secret plans", "status": "todo",
                   "request_key": "not-mine"}),
        )
        .await;
    assert_eq!(other_card["ok"], true, "{other_card}");

    let mine = call(&fixture.worker, "board.mine", &json!({})).await;
    let none = call(&fixture.other, "board.mine", &json!({})).await;
    let read = call(&fixture.worker, "board.get", &json!({"card_id": own["id"]})).await;
    let own_update = call(
        &fixture.worker,
        "board.update",
        &json!({"card_id": own["id"], "expected_version": 1, "title": "Mine now"}),
    )
    .await;

    let cards = mine["result"]["cards"].as_array().expect("cards");
    assert_eq!(cards.len(), 1, "{mine}");
    assert_eq!(cards[0]["id"], own["id"]);
    assert!(cards[0].get("note").is_none() && cards[0].get("body_start").is_none());
    assert_eq!(none["result"]["cards"], json!([]), "{none}");
    assert_eq!(read["result"]["card"]["note"], "a note", "{read}");
    assert_eq!(read["result"]["comments"], json!([]));
    assert!(read["result"].get("activity").is_none());
    assert!(refusal_of(&own_update).contains("member"), "{own_update}");
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn an_agent_that_edits_or_deletes_a_comment_is_refused_and_recorded() {
    let mut fixture = fixture().await;
    let card = fixture.card_of_worker("Task").await;
    let posted = call(
        &fixture.boss,
        "board.comment.add",
        &comment_fields(&card, "Mine"),
    )
    .await;
    let comment_id = posted["result"]["comment"]["id"].clone();

    let edit = call(
        &fixture.boss,
        "board.comment.edit",
        &json!({"comment_id": comment_id, "text": "Changed"}),
    )
    .await;
    let delete = call(
        &fixture.worker,
        "board.comment.delete",
        &json!({"comment_id": comment_id}),
    )
    .await;

    assert_eq!(
        refusal_of(&edit),
        "an agent may not edit or delete a comment"
    );
    assert_eq!(
        refusal_of(&delete),
        "an agent may not edit or delete a comment"
    );
    let boss_id = fixture.boss_id.clone();
    let worker_id = fixture.worker_id.clone();
    assert_eq!(fixture.refusals_of(&boss_id).await.len(), 1);
    assert_eq!(fixture.refusals_of(&worker_id).await.len(), 1);
    let comments = fixture.comments_of(&card["id"]).await;
    assert_eq!(comments.len(), 1);
    assert_eq!(comments[0]["text"], "Mine");
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn the_person_deletes_a_comment_of_an_agent() {
    let mut fixture = fixture().await;
    let card = fixture.card_of_worker("Task").await;
    let posted = call(
        &fixture.worker,
        "board.comment.add",
        &comment_fields(&card, "Progress"),
    )
    .await;

    let deleted = fixture
        .client
        .ask(
            "board.comment.delete",
            json!({"comment_id": posted["result"]["comment"]["id"]}),
        )
        .await;

    assert_eq!(deleted["ok"], true, "{deleted}");
    assert_eq!(fixture.comments_of(&card["id"]).await.len(), 0);
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn the_21st_comment_in_60_seconds_is_refused_by_the_rate_limit_and_recorded() {
    let mut fixture = fixture().await;
    let card = fixture.card_of_worker("Task").await;

    for number in 0..COMMENTS_PER_MINUTE {
        let kept = call(
            &fixture.boss,
            "board.comment.add",
            &comment_fields(&card, &format!("Comment {number}")),
        )
        .await;
        assert_eq!(kept["ok"], true, "comment {number}: {kept}");
    }
    let over = call(
        &fixture.boss,
        "board.comment.add",
        &comment_fields(&card, "One too many"),
    )
    .await;

    assert!(
        refusal_of(&over).contains("allows 20 per 60 seconds"),
        "{over}"
    );
    let boss_id = fixture.boss_id.clone();
    assert_eq!(fixture.refusals_of(&boss_id).await.len(), 1);
    assert_eq!(
        fixture.comments_of(&card["id"]).await.len(),
        COMMENTS_PER_MINUTE
    );
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_retried_agent_comment_keeps_one_comment_and_costs_one_rate_slot() {
    let mut fixture = fixture().await;
    let card = fixture.card_of_worker("Task").await;
    let keyed = json!({"card_id": card["id"], "text": "Once", "request_key": "retry-1"});

    let answers = [
        call(&fixture.boss, "board.comment.add", &keyed).await,
        call(&fixture.boss, "board.comment.add", &keyed).await,
        call(&fixture.boss, "board.comment.add", &keyed).await,
    ];
    let repeated: Vec<&Value> = answers
        .iter()
        .map(|answer| &answer["result"]["repeated"])
        .collect();
    assert_eq!(repeated, [false, true, true]);
    assert_eq!(
        answers[1]["result"]["comment"],
        answers[0]["result"]["comment"]
    );
    assert_eq!(fixture.comments_of(&card["id"]).await.len(), 1);

    // The three requests used one slot, so 19 more kept comments still fit.
    for number in 1..COMMENTS_PER_MINUTE {
        let kept = call(
            &fixture.boss,
            "board.comment.add",
            &comment_fields(&card, &format!("Comment {number}")),
        )
        .await;
        assert_eq!(kept["ok"], true, "comment {number}: {kept}");
    }
    let over = call(
        &fixture.boss,
        "board.comment.add",
        &comment_fields(&card, "One too many"),
    )
    .await;
    assert!(
        refusal_of(&over).contains("allows 20 per 60 seconds"),
        "{over}"
    );
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn an_archived_assignee_comments_no_more() {
    let mut fixture = fixture().await;
    let card = fixture.card_of_worker("Task").await;
    let worker_id = fixture.worker_id.clone();
    let archived = fixture.client.archive(&worker_id).await;
    assert_eq!(archived["ok"], true, "{archived}");

    // The credential ends with the archived agent's session, so the helper
    // gets no answer that keeps anything.
    let outcome = helper(
        &fixture.worker,
        vec![
            "board.comment.add".to_owned(),
            comment_fields(&card, "From the grave").to_string(),
        ],
    )
    .await;

    assert!(!String::from_utf8_lossy(&outcome.stdout).contains("\"ok\":true"));
    assert_eq!(fixture.comments_of(&card["id"]).await.len(), 0);
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_granted_secret_value_in_an_agent_comment_and_in_an_agent_body_is_kept_as_a_placeholder()
{
    let mut fixture = fixture().await;
    save(&mut fixture.client, "API_KEY", FIRST_VALUE).await;
    let boss_id = fixture.boss_id.clone();
    grant(&mut fixture.client, "API_KEY", &boss_id).await;
    let card = fixture.card_of_worker("Task").await;

    let commented = call(
        &fixture.boss,
        "board.comment.add",
        &comment_fields(&card, &format!("The key is {FIRST_VALUE} today")),
    )
    .await;
    let created = call(
        &fixture.boss,
        "board.create",
        &json!({"title": "Rotate", "note": format!("Use {FIRST_VALUE}"),
                "status": "todo", "request_key": "rotate"}),
    )
    .await;

    assert_eq!(
        commented["result"]["comment"]["text"],
        format!("The key is {PLACEHOLDER} today"),
        "{commented}"
    );
    assert_eq!(created["ok"], true, "{created}");
    let read = call(
        &fixture.boss,
        "board.get",
        &json!({"card_id": created["result"]["card"]["id"]}),
    )
    .await;
    assert_eq!(read["result"]["card"]["note"], format!("Use {PLACEHOLDER}"));
    let folder = fixture
        .office
        .serving
        .office
        .config
        .database_path()
        .parent()
        .expect("data folder")
        .to_path_buf();
    assert!(!contains(&data_folder_bytes(&folder), FIRST_VALUE));
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_member_request_with_no_valid_card_id_is_refused_and_recorded() {
    let mut fixture = fixture().await;
    let requests = [
        ("board.get", json!({})),
        ("board.comment.add", json!({"card_id": 1, "text": "x"})),
    ];

    for (kind, fields) in &requests {
        let answer = call(&fixture.other, kind, fields).await;
        assert!(
            refusal_of(&answer).starts_with("the board is for CEO and team lead agents"),
            "{answer}"
        );
    }

    let other_id = fixture.other_id.clone();
    assert_eq!(fixture.refusals_of(&other_id).await.len(), requests.len());
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn an_assignee_comment_that_breaks_a_text_rule_is_refused_with_the_rule_and_recorded() {
    let mut fixture = fixture().await;
    let card = fixture.card_of_worker("Task").await;
    let blank = comment_fields(&card, "   ");
    let too_long = comment_fields(&card, &"a".repeat(COMMENT_MAX_CHARS + 1));

    for fields in [&blank, &too_long] {
        let answer = call(&fixture.worker, "board.comment.add", fields).await;
        let (code, message) = error_text(&answer);
        assert_eq!(code, "invalid", "{answer}");
        assert!(message.contains("text"), "{answer}");
    }
    for number in 0..COMMENT_CAP {
        let kept = fixture
            .client
            .ask(
                "board.comment.add",
                comment_fields(&card, &format!("Comment {number}")),
            )
            .await;
        assert_eq!(kept["ok"], true, "comment {number}: {kept}");
    }
    let over = call(
        &fixture.worker,
        "board.comment.add",
        &comment_fields(&card, "501st"),
    )
    .await;
    let (code, message) = error_text(&over);
    assert_eq!(code, "invalid", "{over}");
    assert!(message.contains("500 comments"), "{over}");

    let worker_id = fixture.worker_id.clone();
    assert_eq!(fixture.refusals_of(&worker_id).await.len(), 3);
    fixture.office.serving.stop().await;
}
