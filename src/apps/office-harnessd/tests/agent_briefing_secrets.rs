// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The briefing never carries a secret (0068 SC-001 second half, SC-004),
//! through a real server and stand-in CLIs named after each kind. Three stored
//! secret values stand in a persona, an agent name, and a team name, which the
//! briefing reads. Each of 6 agents (the 5 known kinds and a script) starts
//! twice. No stored text, answer, or log holds the call credential, the hook
//! secret, or a value; the briefing shows `[secret NAME]` where each value was;
//! and for a known kind the section shows the text that reached the CLI, in the
//! right way, within 2 seconds of the start.
//!
//! The typed way of an update is checked in `briefing_update.rs`; the batch
//! route of Windows types the same text through the same queue.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::Connection;
use serde_json::{Value, json};
use support::office_client::{Client, Office, wait_for};
use support::secret_agents::{Caller, call, save};

/// The stored secrets: the name, the value (letters and digits), and the
/// input of the briefing that holds the value.
const PERSONA_SECRET: (&str, &str) = ("API_KEY", "hq7Lm29xZpa1");
const NAME_SECRET: (&str, &str) = ("DB_PASSWORD", "vb4Nc83wRte6");
const TEAM_SECRET: (&str, &str) = ("SIGN_TOKEN", "zt5Kd61yUfo8");
const SECRETS: [(&str, &str); 3] = [PERSONA_SECRET, NAME_SECRET, TEAM_SECRET];

/// What each kind that gets the briefing at its start does with it: the way,
/// and the option that comes right before the argument that holds it.
const KINDS: [(&str, &str, &str); 5] = [
    ("claude", "start_instructions", "--append-system-prompt"),
    ("codex", "start_instructions", "-c"),
    ("gemini", "first_prompt", "-i"),
    ("agy", "first_prompt", "-i"),
    ("pi", "start_instructions", "--append-system-prompt"),
];
const SCRIPT: &str = "build-script";
const START_ROUNDS: usize = 2;
const WITHIN_MILLIS: i64 = 2_000;
const AGENT_TOKEN_VARIABLE: &str = "OFFICE_HARNESS_AGENT_TOKEN";
const HOOK_SECRET_VARIABLE: &str = "OFFICE_HARNESS_HOOK_SECRET";
const SERVER_FILE_VARIABLE: &str = "OFFICE_HARNESS_SERVER_FILE";
const KEEP_ALIVE: &str = "sleep 60";

/// The stand-in body: its environment and then its argument vector, each
/// whole or not at all, in files named for the process, so that a second
/// start of the same agent leaves a second record.
fn recording_body(records: &Path, name: &str) -> String {
    let folder = records.display();
    format!(
        "env > {folder}/envpart-$unique && mv {folder}/envpart-$unique {folder}/env-{name}-$unique\n\
         printf '%s\\0' \"$@\" > {folder}/partial-$unique && mv {folder}/partial-$unique {folder}/argv-{name}-$unique\n\
         {KEEP_ALIVE}"
    )
}

/// One start of one agent: what the CLI got and what the office said then.
struct Run {
    name: &'static str,
    arguments: Vec<String>,
    environment: String,
    view: Value,
    started_after_millis: i64,
}

impl Run {
    fn variable(&self, variable: &str) -> Option<String> {
        self.environment
            .lines()
            .find_map(|line| line.strip_prefix(&format!("{variable}=")))
            .map(str::to_owned)
    }
}

/// Every text that a secret must not be in, with where it came from.
#[derive(Default)]
struct Searched {
    texts: Vec<(String, String)>,
}

impl Searched {
    fn add(&mut self, label: impl Into<String>, text: impl Into<String>) {
        self.texts.push((label.into(), text.into()));
    }
}

fn now_millis() -> i64 {
    i64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_millis(),
    )
    .expect("millis")
}

/// The first record file of `prefix` that is not in `known`.
async fn new_record(records: &Path, prefix: &str, known: &[PathBuf]) -> PathBuf {
    wait_for(&format!("a record {prefix}"), || {
        fs::read_dir(records).ok()?.flatten().find_map(|entry| {
            let path = entry.path();
            let is_new =
                !known.contains(&path) && entry.file_name().to_string_lossy().starts_with(prefix);
            is_new.then_some(path)
        })
    })
    .await
}

fn arguments_of(path: &Path) -> Vec<String> {
    fs::read(path)
        .expect("arguments")
        .split(|byte| *byte == 0)
        .filter(|argument| !argument.is_empty())
        .map(|argument| String::from_utf8(argument.to_vec()).expect("text"))
        .collect()
}

/// The agent of one kind: a team led by it, with a persona. The value of
/// each secret stands in one input.
async fn staffed(client: &mut Client, office: &Office, name: &str) -> String {
    let team = client
        .ask(
            "team.create",
            json!({
                "name": format!("{name} {}", TEAM_SECRET.1),
                "lead": {
                    "name": format!("{name} {}", NAME_SECRET.1),
                    "command": name,
                    "working_folder": office.work_path(),
                },
            }),
        )
        .await;
    assert_eq!(team["ok"], true, "{team}");
    let agent_id = team["result"]["lead_agent_id"]
        .as_str()
        .expect("lead")
        .to_owned();
    let persona = client
        .ask(
            "agent.persona.set",
            json!({"agent_id": agent_id, "persona": format!("Keep {} safe.", PERSONA_SECRET.1)}),
        )
        .await;
    assert_eq!(persona["ok"], true, "{persona}");
    agent_id
}

async fn started(
    client: &mut Client,
    office: &Office,
    name: &'static str,
    agent_id: &str,
    known: &mut Vec<PathBuf>,
) -> Run {
    let started_after_millis = now_millis();
    client.start(agent_id).await;
    let environment_path = new_record(office.records_path(), &format!("env-{name}-"), known).await;
    known.push(environment_path.clone());
    let arguments_path = new_record(office.records_path(), &format!("argv-{name}-"), known).await;
    known.push(arguments_path.clone());
    let view = if name == SCRIPT {
        client
            .ask("agent.briefing.get", json!({"agent_id": agent_id}))
            .await["result"]
            .clone()
    } else {
        client
            .wait_for_briefing_given_since(agent_id, started_after_millis)
            .await
    };
    Run {
        name,
        arguments: arguments_of(&arguments_path),
        environment: fs::read_to_string(environment_path).expect("environment"),
        view,
        started_after_millis,
    }
}

/// The text of a briefing as a CLI gets it: the argument after `option`, and
/// for `codex` the value of the config entry with its escapes undone.
fn briefing_argument(run: &Run, option: &str) -> String {
    let at = run
        .arguments
        .iter()
        .position(|argument| argument == option)
        .unwrap_or_else(|| panic!("{} got no {option}: {:?}", run.name, run.arguments));
    let given = &run.arguments[at + 1];
    match given.strip_prefix("developer_instructions=\"") {
        Some(escaped) => toml_unescaped(escaped.strip_suffix('"').expect("closing quote")),
        None => given.clone(),
    }
}

/// The text of a TOML basic string body: `\uXXXX`, `\"`, and `\\` undone.
fn toml_unescaped(body: &str) -> String {
    let mut text = String::new();
    let mut characters = body.chars();
    while let Some(character) = characters.next() {
        if character != '\\' {
            text.push(character);
            continue;
        }
        match characters.next().expect("an escape") {
            'u' => {
                let code: String = characters.by_ref().take(4).collect();
                let unit = u32::from_str_radix(&code, 16).expect("hex");
                text.push(char::from_u32(unit).expect("character"));
            }
            other => text.push(other),
        }
    }
    text
}

fn given_briefings_text(office: &Office) -> String {
    let connection = Connection::open(office.serving.office.config.database_path()).expect("db");
    let mut statement = connection
        .prepare("SELECT agent_id, text, way, source, reason, cut_parts FROM agent_given_briefings")
        .expect("prepare");
    let rows: Vec<String> = statement
        .query_map([], |row| {
            let columns: Vec<String> = (0..6)
                .map(|index| {
                    row.get::<_, Option<String>>(index)
                        .map(Option::unwrap_or_default)
                })
                .collect::<Result<_, _>>()?;
            Ok(columns.join("|"))
        })
        .expect("query")
        .map(|row| row.expect("row"))
        .collect();
    rows.join("\n")
}

/// Fails when a needle is in any searched text.
fn assert_nothing_secret_is_found(searched: &Searched, needles: &[String]) {
    assert!(needles.len() >= SECRETS.len(), "{needles:?}");
    for (label, text) in &searched.texts {
        for needle in needles {
            assert!(
                !text.contains(needle.as_str()),
                "{label} holds a secret value or credential"
            );
        }
    }
}

/// SC-004 and the positive control of SC-001: a known kind got the briefing
/// that its section shows, in the right way, within 2 seconds of the start,
/// as one argument, with `[secret NAME]` where each value was; a script got
/// no argument and the way `none`.
fn assert_the_sections_show_what_reached_the_clis(runs: &[Run]) {
    for run in runs.iter().filter(|run| run.name != SCRIPT) {
        let (_, way, option) = KINDS.iter().find(|kind| kind.0 == run.name).expect("kind");
        let text = run.view["text"].as_str().expect("text");
        assert_eq!(run.view["state"], "briefed", "{}: {}", run.name, run.view);
        assert_eq!(run.view["way"], *way, "{}", run.name);
        assert_eq!(
            briefing_argument(run, option),
            text,
            "{}: the text that reached the CLI",
            run.name
        );
        for (secret_name, _) in SECRETS {
            assert!(
                text.contains(&format!("[secret {secret_name}]")),
                "{}: {text}",
                run.name
            );
        }
        let given_at = run.view["given_at"].as_i64().expect("given_at");
        let elapsed = given_at - run.started_after_millis;
        assert!(
            (0..=WITHIN_MILLIS).contains(&elapsed),
            "{}: given {elapsed} ms after the start",
            run.name
        );
        assert_eq!(
            run.arguments
                .iter()
                .filter(|argument| argument.contains("You are"))
                .count(),
            1,
            "{}: the briefing is one argument",
            run.name
        );
    }
    for run in runs.iter().filter(|run| run.name == SCRIPT) {
        assert!(run.arguments.is_empty(), "{:?}", run.arguments);
        assert_eq!(run.view["way"], "none", "{}", run.view);
    }
}

#[tokio::test]
async fn no_briefing_holds_a_credential_or_a_value_and_the_section_shows_what_the_cli_got() {
    let office = Office::open().await;
    let mut client = office.client().await;
    for (name, value) in SECRETS {
        let saved = save(&mut client, name, value).await;
        assert_eq!(saved["ok"], true, "{saved}");
    }
    let names: Vec<&'static str> = KINDS.iter().map(|kind| kind.0).chain([SCRIPT]).collect();
    let mut agents = Vec::new();
    for name in &names {
        office
            .clis
            .add(name, &recording_body(office.records_path(), name));
        agents.push((*name, staffed(&mut client, &office, name).await));
    }

    let mut known = Vec::new();
    let mut runs = Vec::new();
    for round in 0..START_ROUNDS {
        for (name, agent_id) in &agents {
            runs.push(started(&mut client, &office, name, agent_id, &mut known).await);
            if round + 1 < START_ROUNDS {
                client
                    .ask("agent.stop", json!({"agent_id": agent_id}))
                    .await;
                client.wait_for_status(agent_id, "stopped").await;
            }
        }
    }
    assert_eq!(runs.len(), names.len() * START_ROUNDS);

    let mut searched = Searched::default();
    let mut needles: Vec<String> = SECRETS.iter().map(|secret| secret.1.to_owned()).collect();
    for run in &runs {
        needles.extend(run.variable(AGENT_TOKEN_VARIABLE));
        needles.extend(run.variable(HOOK_SECRET_VARIABLE));
        searched.add(
            format!("the arguments of {}", run.name),
            run.arguments.join("\n"),
        );
        searched.add(format!("the section of {}", run.name), run.view.to_string());
    }
    assert!(
        runs.iter()
            .all(|run| run.variable(AGENT_TOKEN_VARIABLE).is_some()),
        "every start hands its call credential to the CLI"
    );

    // The second session of each agent still runs, so it can ask who it is.
    for run in runs.iter().skip(names.len()) {
        let caller = Caller {
            credential: run.variable(AGENT_TOKEN_VARIABLE).expect("credential"),
            server_file: run.variable(SERVER_FILE_VARIABLE).expect("server file"),
        };
        let who = call(&caller, "agent.whoami", &json!({})).await;
        assert_eq!(who["ok"], true, "{who}");
        assert_eq!(
            who["result"]["persona"],
            format!("Keep [secret {}] safe.", PERSONA_SECRET.0),
            "{}",
            run.name
        );
        let briefing = who["result"]["briefing"].as_str().expect("briefing");
        for (secret_name, _) in SECRETS {
            assert!(
                briefing.contains(&format!("[secret {secret_name}]")),
                "{}: {briefing}",
                run.name
            );
        }
        searched.add(
            format!("the whoami answer of {}", run.name),
            who.to_string(),
        );
    }
    for (name, agent_id) in &agents {
        let actions = client
            .ask("agent.actions", json!({"agent_id": agent_id}))
            .await;
        searched.add(format!("the actions of {name}"), actions.to_string());
    }
    searched.add("the given briefings", given_briefings_text(&office));
    searched.add(
        "the server log",
        fs::read_to_string(office.serving.office.config.log_path()).expect("log file"),
    );

    assert_nothing_secret_is_found(&searched, &needles);

    assert_the_sections_show_what_reached_the_clis(&runs);
    for (_, agent_id) in &agents {
        client
            .ask("agent.stop", json!({"agent_id": agent_id}))
            .await;
    }
    office.serving.stop().await;
}
