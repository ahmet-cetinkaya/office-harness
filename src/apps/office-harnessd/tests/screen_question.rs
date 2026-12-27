// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! A question on the screen of an agent without an exact status (0093): it
//! shows as `asks permission`, also beside a sign that moves, with one item
//! and one notification, and text that only looks like a question does not.
//! The quiet period is short, so a test takes seconds.

mod support;

use std::time::{Duration, Instant};

use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use support::fake_cli::FakeClis;
use support::hook_client::HookPoster;
use support::office_client::{Client, Office};

const QUIET_PERIOD_MS: u64 = 400;
const AGENTS: usize = 10;
const IDLE_MINUTES: &str = "5";
/// One minute of the idle setting; 5 minutes pass in half a second.
const MINUTE: Duration = Duration::from_millis(100);
const TICK: Duration = Duration::from_millis(50);
const POLL: Duration = Duration::from_millis(25);
const WAIT_LIMIT: Duration = Duration::from_secs(20);
/// Longer than the quiet period and than three idle times.
const WATCH: Duration = Duration::from_millis(1_800);
/// "y" and Enter, as the CLI's terminal receives a person's line.
const TYPED_ANSWER: &str = "eQ0=";
/// Draws a sign that moves every 0.1 s until it is killed.
const SIGN: &str =
    "sign() { while :; do for s in a b c; do printf '\\033[4;1H%s' $s; sleep 0.1; done; done; }";
const QUESTION: &str = "printf '\\033[2J\\033[HOverwrite a.txt? [y/N]\\n'";

/// Asks beside a moving sign and works for 6 s after the answer.
fn asks_beside_a_sign() -> String {
    format!(
        "{SIGN}; {QUESTION}; sign & moving=$!; read -r answer; kill $moving; \
         printf '\\033[2J'; i=0; while [ $i -lt 60 ]; do printf '\\033[Hstep %s' $i; sleep 0.1; i=$((i+1)); done; \
         sleep 30"
    )
}

/// Asks on a still screen and draws nothing more after the answer.
fn asks_on_a_still_screen() -> String {
    format!("{QUESTION}; read -r answer; printf '\\033[2J\\033[Hdone'; sleep 30")
}

/// Works with the answered question of an ended command still on the screen.
fn works_after_an_answered_question() -> String {
    format!(
        "{SIGN}; printf '\\033[2J\\033[HOverwrite a.txt? [y/N] done\\n'; sign & sleep 30; kill $!"
    )
}

async fn office_with_short_times() -> Office {
    Office::open_with_options_and_quiet_period(
        FakeClis::new(),
        ServerOptions {
            idle_sleep_tick: TICK,
            idle_sleep_minute: MINUTE,
            ..ServerOptions::default()
        },
        QUIET_PERIOD_MS,
    )
    .await
}

async fn open_office(script: &str) -> (Office, Client, String) {
    let office = office_with_short_times().await;
    office.clis.add("test-cli", script);
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "test-cli", None).await;
    client.start(&agent).await;
    (office, client, agent)
}

async fn items(client: &mut Client) -> Vec<Value> {
    let answer = client.ask("needs_you.list", json!({})).await;
    answer["result"]["items"].as_array().expect("items").clone()
}

/// The kinds of the listed items, once they are `wanted`.
async fn wait_for_item_kinds(client: &mut Client, wanted: &[&str]) {
    let deadline = Instant::now() + WAIT_LIMIT;
    loop {
        let listed = items(client).await;
        let kinds: Vec<&str> = listed
            .iter()
            .filter_map(|item| item["kind"].as_str())
            .collect();
        if kinds == wanted {
            return;
        }
        assert!(Instant::now() < deadline, "never {wanted:?}: {listed:?}");
        tokio::time::sleep(POLL).await;
    }
}

/// How many notifications say that the agent asks, and how many that it
/// waits.
async fn asks_and_waits(client: &mut Client) -> (usize, usize) {
    let answer = client.ask("notification.list", json!({})).await;
    let rows = answer["result"].as_array().expect("notifications").clone();
    let count = |event: &str| rows.iter().filter(|row| row["event"] == event).count();
    (count("permission_asked"), count("waiting_for_input"))
}

async fn answer_the_question(client: &mut Client, agent: &str) {
    let typed = client
        .ask(
            "terminal.input",
            json!({"agent_id": agent, "data": TYPED_ANSWER}),
        )
        .await;
    assert_eq!(typed["ok"], true, "{typed}");
}

#[tokio::test]
async fn a_question_beside_a_moving_sign_asks_once_and_the_answer_shows_work() {
    let (office, mut client, agent) = open_office(&asks_beside_a_sign()).await;
    wait_for_item_kinds(&mut client, &["permission_asked"]).await;

    let watch_ends = Instant::now() + WATCH;
    while Instant::now() < watch_ends {
        assert_eq!(client.status_of(&agent).await, "waiting_for_input");
        assert_eq!(items(&mut client).await.len(), 1);
        tokio::time::sleep(POLL).await;
    }
    assert_eq!(asks_and_waits(&mut client).await, (1, 0));

    answer_the_question(&mut client, &agent).await;
    client.wait_for_status(&agent, "working").await;
    wait_for_item_kinds(&mut client, &[]).await;
    assert_eq!(asks_and_waits(&mut client).await, (1, 0));
    office.serving.stop().await;
}

#[tokio::test]
async fn a_question_on_a_still_screen_asks_and_leaves_a_plain_wait_with_no_new_notification() {
    let (office, mut client, agent) = open_office(&asks_on_a_still_screen()).await;
    wait_for_item_kinds(&mut client, &["permission_asked"]).await;
    assert_eq!(asks_and_waits(&mut client).await, (1, 0));

    answer_the_question(&mut client, &agent).await;
    wait_for_item_kinds(&mut client, &["waiting_for_input"]).await;
    assert_eq!(client.status_of(&agent).await, "waiting_for_input");
    assert_eq!(asks_and_waits(&mut client).await, (1, 0));
    office.serving.stop().await;
}

/// 0112/SC-001 and SC-002. The quiet period is shorter than the second after
/// which a question counts as gone, so the office always sees its end late.
#[tokio::test]
async fn ten_agents_sleep_with_their_items_after_their_questions_and_not_before() {
    let office = office_with_short_times().await;
    office.clis.add("test-cli", &asks_on_a_still_screen());
    let mut client = office.client().await;
    let mut agents = Vec::new();
    for index in 0..AGENTS {
        let agent = client
            .create_agent(&office, &format!("Ana {index}"), "test-cli", None)
            .await;
        client.start(&agent).await;
        agents.push(agent);
    }
    wait_for_item_kinds(&mut client, &["permission_asked"; AGENTS]).await;
    client.set_setting("idle_sleep_minutes", IDLE_MINUTES).await;

    let watch_ends = Instant::now() + WATCH;
    while Instant::now() < watch_ends {
        for agent in &agents {
            assert_eq!(client.status_of(agent).await, "waiting_for_input");
        }
        tokio::time::sleep(POLL).await;
    }

    for agent in &agents {
        answer_the_question(&mut client, agent).await;
    }
    for agent in &agents {
        client.wait_for_status(agent, "asleep").await;
    }
    wait_for_item_kinds(&mut client, &["waiting_for_input"; AGENTS]).await;
    office.serving.stop().await;
}

#[tokio::test]
async fn a_dismissed_ask_does_not_come_back_and_keeps_the_agent_awake() {
    let (office, mut client, agent) = open_office(&asks_on_a_still_screen()).await;
    wait_for_item_kinds(&mut client, &["permission_asked"]).await;
    client.dismiss_needs_you(&agent).await;
    client.set_setting("idle_sleep_minutes", IDLE_MINUTES).await;

    let watch_ends = Instant::now() + WATCH;
    while Instant::now() < watch_ends {
        assert_eq!(client.status_of(&agent).await, "waiting_for_input");
        assert_eq!(items(&mut client).await, Vec::<Value>::new());
        tokio::time::sleep(POLL).await;
    }

    // The question was the only thing that kept the agent awake.
    answer_the_question(&mut client, &agent).await;
    client.wait_for_status(&agent, "asleep").await;
    office.serving.stop().await;
}

#[tokio::test]
async fn an_answered_question_on_the_screen_of_a_working_agent_calls_nobody() {
    let (office, mut client, agent) = open_office(&works_after_an_answered_question()).await;
    client.wait_for_status(&agent, "working").await;

    let watch_ends = Instant::now() + WATCH;
    while Instant::now() < watch_ends {
        assert_eq!(client.status_of(&agent).await, "working");
        tokio::time::sleep(POLL).await;
    }
    assert_eq!(items(&mut client).await, Vec::<Value>::new());
    assert_eq!(asks_and_waits(&mut client).await, (0, 0));
    office.serving.stop().await;
}

#[tokio::test]
async fn a_first_report_that_ends_the_turn_leaves_a_plain_wait() {
    let office = office_with_short_times().await;
    office.clis.add("claude", &asks_on_a_still_screen());
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "claude", None).await;
    client.start(&agent).await;
    wait_for_item_kinds(&mut client, &["permission_asked"]).await;

    HookPoster::for_agent(&office, &agent)
        .report("Stop", "")
        .await;

    wait_for_item_kinds(&mut client, &["waiting_for_input"]).await;
    assert_eq!(asks_and_waits(&mut client).await, (1, 0));
    office.serving.stop().await;
}

#[tokio::test]
async fn a_first_report_of_the_same_ask_brings_no_second_item_or_notification() {
    let office = office_with_short_times().await;
    office.clis.add("claude", &asks_on_a_still_screen());
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "claude", None).await;
    client.start(&agent).await;
    wait_for_item_kinds(&mut client, &["permission_asked"]).await;
    client.dismiss_needs_you(&agent).await;

    HookPoster::for_agent(&office, &agent)
        .report("PermissionRequest", "")
        .await;

    let watch_ends = Instant::now() + WATCH;
    while Instant::now() < watch_ends {
        assert_eq!(items(&mut client).await, Vec::<Value>::new());
        tokio::time::sleep(POLL).await;
    }
    assert_eq!(asks_and_waits(&mut client).await, (1, 0));
    office.serving.stop().await;
}
