// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The CEO guide in the briefing (0073/FR-001, FR-002, FR-007, FR-009,
//! FR-010) through a real server and stand-in CLIs: a CEO gets the guide at
//! its start and as a briefing update while it runs, every other agent gets
//! none, a secret value never shows, a long guide is cut to the limit, and
//! each request that the default guide names is one that a CEO may send.

mod support;

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use agent_domain::services::{BRIEFING_MAX_CHARS, DEFAULT_CEO_GUIDE};
use hierarchy_application::commands::send_directive::SETTLE_AFTER_TYPING;
use hierarchy_domain::Role;
use serde_json::{Value, json};
use support::archive_office::{place, running_placed};
use support::office_client::{Client, Office, error_text, wait_for};
use support::secret_agents::{call, running_agent, save};

const GUIDE_TITLE: &str = "CEO guide to this office";
/// The first words of every update of a running session (0106/FR-001).
const NOTE_START: &str = "The office changed what you were told";
const CUSTOM_GUIDE: &str = "The custom guide of the person.";
/// The bound of 0073/FR-007 between a change and the typed update.
const UPDATE_BOUND: Duration = Duration::from_secs(2);
/// How long a test waits to see that nothing more is typed.
const QUIET_SPAN: Duration = Duration::from_millis(2500);
/// The start of the text that the agent connection answers for a type that
/// it does not allow.
const NOT_ALLOWED_START: &str = "an agent may only create, start, stop";
/// A stored secret whose value stands in the guide (0073/FR-010).
const GUIDE_SECRET: (&str, &str) = ("API_KEY", "hq7Lm29xZpa1");
/// A character that grows to 6 characters in visible form.
const GROWING_CHARACTER: char = '\u{202e}';

/// The stand-in body of a CLI that waits for input and appends what it is
/// typed to `<records>/<name>.typed`.
fn typing_cli(records: &Path, name: &str) -> String {
    format!(
        "echo ready\nstty raw echo\ncat >> {}/{name}.typed",
        records.display()
    )
}

fn typed(records: &Path, name: &str) -> String {
    fs::read_to_string(records.join(format!("{name}.typed"))).unwrap_or_default()
}

async fn save_guide(client: &mut Client, text: &str) {
    let answer = client.ask("ceo_guide.save", json!({"text": text})).await;
    assert_eq!(answer["ok"], true, "{answer}");
}

async fn reset_guide(client: &mut Client) {
    let answer = client.ask("ceo_guide.reset", json!({})).await;
    assert_eq!(answer["ok"], true, "{answer}");
}

/// The text that the agent was given at its last start.
async fn given_text(client: &mut Client, agent_id: &str) -> String {
    let view = client
        .ask("agent.briefing.get", json!({"agent_id": agent_id}))
        .await;
    assert_eq!(view["ok"], true, "{view}");
    view["result"]["text"].as_str().expect("text").to_owned()
}

async fn restart(client: &mut Client, agent_id: &str) {
    let stopped = client
        .ask("agent.stop", json!({"agent_id": agent_id}))
        .await;
    assert_eq!(stopped["ok"], true, "{stopped}");
    client.wait_for_session_end(agent_id).await;
    client.start(agent_id).await;
}

#[tokio::test]
async fn a_ceo_gets_the_guide_at_its_start_and_no_other_agent_does() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let mut agents: Vec<String> = Vec::new();
    for (kind, role, parent) in [
        ("claude", Role::Ceo, None),
        ("codex", Role::Lead, Some(0)),
        ("gemini", Role::Member, Some(1)),
    ] {
        office.clis.add(kind, "sleep 30");
        let agent_id = client.create_agent(&office, kind, kind, None).await;
        place(
            &office,
            &agent_id,
            role,
            parent.map(|index: usize| agents[index].as_str()),
        );
        client.start(&agent_id).await;
        agents.push(agent_id);
    }
    office.clis.add("opencode", "sleep 30");
    let unplaced = client
        .create_agent(&office, "opencode", "opencode", None)
        .await;
    client.start(&unplaced).await;
    agents.push(unplaced);

    let ceo = given_text(&mut client, &agents[0]).await;
    // The guide is the default system prompt of the CEO role (0079): it comes
    // first, then the office facts.
    let guide = DEFAULT_CEO_GUIDE.trim_end_matches('\n');
    assert!(
        ceo.starts_with(&format!("{guide}\n\nYou are claude,")),
        "{ceo}"
    );
    for agent_id in &agents[1..] {
        let text = given_text(&mut client, agent_id).await;
        assert!(!text.contains(GUIDE_TITLE), "{text}");
    }
    office.serving.stop().await;
}

#[tokio::test]
async fn a_saved_guide_replaces_the_default_at_the_next_start_and_a_reset_brings_it_back() {
    let office = Office::open().await;
    let mut client = office.client().await;
    office.clis.add("claude", "sleep 60");
    let ceo = client.create_agent(&office, "Ceo", "claude", None).await;
    place(&office, &ceo, Role::Ceo, None);
    save_guide(&mut client, CUSTOM_GUIDE).await;
    client.start(&ceo).await;

    let first = given_text(&mut client, &ceo).await;
    assert!(first.starts_with(CUSTOM_GUIDE), "{first}");
    assert!(!first.contains(GUIDE_TITLE));

    reset_guide(&mut client).await;
    restart(&mut client, &ceo).await;

    let second = client.wait_for_given_briefing(&ceo).await;
    let second = second["text"].as_str().expect("text");
    assert!(
        second.starts_with(DEFAULT_CEO_GUIDE.trim_end_matches('\n')),
        "{second}"
    );
    office.serving.stop().await;
}

fn updates_typed(records: &Path, name: &str) -> usize {
    typed(records, name).matches(NOTE_START).count()
}

#[tokio::test]
async fn a_save_and_a_reset_each_reach_a_running_ceo_as_one_update_and_a_lead_gets_none() {
    let office = Office::open().await;
    let records = office.records_path().to_path_buf();
    office.clis.add("claude", &typing_cli(&records, "ceo"));
    office.clis.add("codex", &typing_cli(&records, "lead"));
    let mut client = office.client().await;
    let ceo = client.create_agent(&office, "Ceo", "claude", None).await;
    place(&office, &ceo, Role::Ceo, None);
    let lead = client.create_agent(&office, "Lead", "codex", None).await;
    place(&office, &lead, Role::Lead, Some(&ceo));
    for agent_id in [&ceo, &lead] {
        client.start(agent_id).await;
        client.wait_for_status(agent_id, "waiting_for_input").await;
    }
    tokio::time::sleep(QUIET_SPAN).await;
    assert_eq!(updates_typed(&records, "ceo"), 0, "nothing changed yet");

    let saved_at = Instant::now();
    save_guide(&mut client, CUSTOM_GUIDE).await;
    wait_for("the saved guide to be typed", || {
        typed(&records, "ceo").contains(CUSTOM_GUIDE).then_some(())
    })
    .await;
    assert!(
        saved_at.elapsed() <= UPDATE_BOUND,
        "{:?}",
        saved_at.elapsed()
    );
    assert_eq!(updates_typed(&records, "ceo"), 1);

    // The queue waits its settle gap after each typed entry, so the reset is
    // measured from an idle queue.
    tokio::time::sleep(SETTLE_AFTER_TYPING).await;
    let reset_at = Instant::now();
    reset_guide(&mut client).await;
    wait_for("the default guide to be typed", || {
        (updates_typed(&records, "ceo") == 2).then_some(())
    })
    .await;
    assert!(
        reset_at.elapsed() <= UPDATE_BOUND,
        "{:?}",
        reset_at.elapsed()
    );
    assert_eq!(updates_typed(&records, "ceo"), 2);

    tokio::time::sleep(QUIET_SPAN).await;
    assert_eq!(updates_typed(&records, "lead"), 0, "a lead gets no guide");
    office.serving.stop().await;
}

#[tokio::test]
async fn a_stored_secret_value_in_the_guide_is_stored_and_shown_as_its_name() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (secret_name, secret_value) = GUIDE_SECRET;
    assert_eq!(
        save(&mut client, secret_name, secret_value).await["ok"],
        true
    );
    office.clis.add("claude", "sleep 60");
    let ceo = client.create_agent(&office, "Ceo", "claude", None).await;
    place(&office, &ceo, Role::Ceo, None);
    save_guide(
        &mut client,
        &format!("Use {secret_value} and \u{202e}reverse."),
    )
    .await;
    client.start(&ceo).await;

    let text = given_text(&mut client, &ceo).await;

    assert!(
        text.contains(&format!("Use [secret {secret_name}] and")),
        "{text}"
    );
    assert!(!text.contains(secret_value), "{text}");
    assert!(
        !text.contains('\u{202e}'),
        "a bidi character shows in visible form"
    );
    let connection =
        rusqlite::Connection::open(office.serving.office.config.database_path()).expect("database");
    let kept: String = connection
        .query_row("SELECT text FROM agent_ceo_guide", [], |row| row.get(0))
        .expect("the stored guide");
    assert!(!kept.contains(secret_value), "{kept}");
    assert_eq!(
        kept,
        format!("Use [secret {secret_name}] and \u{202e}reverse.")
    );
    office.serving.stop().await;
}

#[tokio::test]
async fn a_persona_and_a_guide_past_the_limit_are_cut_and_the_note_names_the_system_prompt() {
    let office = Office::open().await;
    let mut client = office.client().await;
    office.clis.add("claude", "sleep 60");
    let ceo = client.create_agent(&office, "Ceo", "claude", None).await;
    place(&office, &ceo, Role::Ceo, None);
    let persona = client
        .ask(
            "agent.persona.set",
            json!({"agent_id": ceo, "persona": "p".repeat(2_000)}),
        )
        .await;
    assert_eq!(persona["ok"], true, "{persona}");
    save_guide(&mut client, &GROWING_CHARACTER.to_string().repeat(4_000)).await;
    client.start(&ceo).await;

    let text = given_text(&mut client, &ceo).await;

    assert!(text.chars().count() <= BRIEFING_MAX_CHARS, "{}", text.len());
    assert!(text.contains("Use only the office channel to reach other agents"));
    for request in [
        "agent.whoami",
        "agent.subtree",
        "directive.send",
        "report.send",
    ] {
        assert!(text.contains(request), "{request}");
    }
    assert!(
        text.ends_with(
            "(request examples, persona, system prompt). Ask the office who you are for the rest."
        ),
        "{}",
        &text[text.len().saturating_sub(120)..]
    );
    office.serving.stop().await;
}

#[tokio::test]
async fn a_ceo_that_runs_a_script_gets_no_guide() {
    let office = Office::open().await;
    let mut client = office.client().await;
    office.clis.add("build-script", "sleep 60");
    let ceo = client
        .create_agent(&office, "Ceo", "build-script", None)
        .await;
    place(&office, &ceo, Role::Ceo, None);
    client.start(&ceo).await;

    let view = client
        .ask("agent.briefing.get", json!({"agent_id": ceo}))
        .await;

    assert_eq!(view["result"]["state"], "no_briefing", "{view}");
    assert!(!view.to_string().contains(GUIDE_TITLE));
    office.serving.stop().await;
}

/// The request names in the guide: lowercase words with one or two dots.
fn request_names(guide: &str) -> Vec<String> {
    let mut names: Vec<String> = guide
        .split(|character: char| {
            !(character.is_ascii_lowercase() || character == '.' || character == '_')
        })
        .filter(|word| word.contains('.') && !word.starts_with('.') && !word.ends_with('.'))
        .map(str::to_owned)
        .collect();
    names.sort();
    names.dedup();
    names
}

#[tokio::test]
async fn every_request_that_the_default_guide_names_is_one_that_a_ceo_may_send() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (_, ceo) = running_placed(&office, &mut client, "ceo", (Role::Ceo, None), "").await;
    let names = request_names(DEFAULT_CEO_GUIDE);
    assert!(names.len() >= 30, "{names:?}");

    for name in &names {
        let answer = call(&ceo, name, &json!({})).await;

        assert!(!is_not_allowed(&answer), "{name}: {answer}");
    }
    office.serving.stop().await;
}

#[tokio::test]
async fn the_same_names_sent_by_a_member_are_refused_by_the_role_rule_and_not_as_unknown() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (lead_id, _) = running_agent(&office, &mut client, "lead").await;
    place(&office, &lead_id, Role::Lead, None);
    let (_, member) = running_placed(
        &office,
        &mut client,
        "member",
        (Role::Member, Some(&lead_id)),
        "",
    )
    .await;

    for name in request_names(DEFAULT_CEO_GUIDE) {
        let answer = call(&member, &name, &json!({})).await;

        assert!(!is_not_allowed(&answer), "{name}: {answer}");
    }
    office.serving.stop().await;
}

fn is_not_allowed(answer: &Value) -> bool {
    answer["ok"] == false && error_text(answer).1.starts_with(NOT_ALLOWED_START)
}
