// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The system prompt in the briefing of a real server (0079 US1, SC-001,
//! SC-002, PB-4, PB-7), with stand-in CLIs named after each kind: each
//! stand-in writes its argument vector and its environment. A CEO, a team
//! lead under it, and a member under the lead each get the system prompt of
//! their role first, then the office facts, and the member's persona last; the
//! way `none` adds no part; a stored secret value in a custom text reaches no
//! argument, answer, record, or log, and the office writes nothing into the
//! configuration folder of a CLI.
//!
//! The CEO has a custom text, because the office binds no CEO guide until the
//! guide of 0073 is built.

mod support;

use std::fs;
use std::path::Path;
use std::sync::Arc;

use agent_domain::services::{MEMBER_TEXT, TEAM_LEAD_TEXT};
use agent_infrastructure::persistence::SharedConnection;
use hierarchy_application::common::interfaces::HierarchyStore;
use hierarchy_domain::Role;
use hierarchy_infrastructure::persistence::repositories::hierarchy_repository::HierarchyRepository;
use hierarchy_infrastructure::services::agent_places::AgentPlaces;
use serde_json::{Value, json};
use support::office_client::{Client, Office, wait_for};
use support::secret_agents::{call, caller_of, save};

const CEO_TEXT: &str = "You run the office. Keep the team on one goal.";
const MEMBER_PERSONA: &str = "Answer in one short paragraph.";
const SECRET: (&str, &str) = ("API_KEY", "hq7Lm29xZpa1");
const PLACEHOLDER: &str = "[secret API_KEY]";
const KEEP_ALIVE: &str = "sleep 60";

/// The stand-in body: its environment and its argument vector, each whole or
/// not at all, then the process stays alive.
fn recording_body(records: &Path, name: &str) -> String {
    let folder = records.display();
    format!(
        "env > {folder}/{name}.part\nmv {folder}/{name}.part {folder}/{name}.env\n\
         printf '%s\\0' \"$@\" > {folder}/partial-{name} && mv {folder}/partial-{name} {folder}/argv-{name}\n\
         {KEEP_ALIVE}"
    )
}

async fn arguments_of(records: &Path, name: &str) -> Vec<String> {
    let file = records.join(format!("argv-{name}"));
    let bytes = wait_for(&format!("the arguments of {name}"), || fs::read(&file).ok()).await;
    bytes
        .split(|byte| *byte == 0)
        .filter(|argument| !argument.is_empty())
        .map(|argument| String::from_utf8(argument.to_vec()).expect("text"))
        .collect()
}

fn store_of(office: &Office) -> Arc<dyn HierarchyStore> {
    let connection =
        rusqlite::Connection::open(office.serving.office.config.database_path()).expect("database");
    Arc::new(HierarchyRepository::new(
        SharedConnection::new(connection).handle(),
        AgentPlaces::new(),
    ))
}

fn place(office: &Office, agent: &str, role: Role, parent: Option<&str>) {
    hierarchy_application::PlaceAgentHandler::new(store_of(office))
        .handle(
            hierarchy_application::commands::place_agent::PlaceAgentRequest {
                agent_id: agent.parse().expect("agent id"),
                role,
                parent_agent_id: parent.map(|id| id.parse().expect("agent id")),
                team_id: None,
            },
        )
        .expect("placement");
}

async fn set_custom_text(client: &mut Client, agent_id: &str, text: &str) -> Value {
    let on = client
        .ask(
            "agent.expert_mode.set",
            json!({"agent_id": agent_id, "is_on": true}),
        )
        .await;
    assert_eq!(on["ok"], true, "{on}");
    let saved = client
        .ask(
            "agent.system_prompt.set",
            json!({"agent_id": agent_id, "text": text}),
        )
        .await;
    assert_eq!(saved["ok"], true, "{saved}");
    saved["result"].clone()
}

async fn given_text(client: &mut Client, agent_id: &str) -> String {
    let view = client
        .ask("agent.briefing.get", json!({"agent_id": agent_id}))
        .await;
    assert_eq!(view["result"]["state"], "briefed", "{view}");
    view["result"]["text"].as_str().expect("text").to_owned()
}

#[tokio::test]
async fn a_ceo_a_lead_and_a_member_each_get_their_own_system_prompt_first_and_the_persona_last() {
    let office = Office::open().await;
    let records = office.records_path().to_path_buf();
    for kind in ["claude", "codex", "gemini"] {
        office.clis.add(kind, &recording_body(&records, kind));
    }
    let mut client = office.client().await;
    let ceo = client.create_agent(&office, "Chief", "claude", None).await;
    let lead = client.create_agent(&office, "Lead", "codex", None).await;
    let member = client.create_agent(&office, "Member", "gemini", None).await;
    place(&office, &ceo, Role::Ceo, None);
    hierarchy_application::CreateTeamHandler::new(
        store_of(&office),
        Arc::new(office_harnessd::bridges::SystemClock),
    )
    .handle(
        &hierarchy_application::commands::create_team::CreateTeamRequest {
            name: "The Team".to_owned(),
            project_id: None,
            lead_agent_id: lead.parse().expect("agent id"),
        },
    )
    .expect("team");
    place(&office, &lead, Role::Lead, Some(&ceo));
    place(&office, &member, Role::Member, Some(&lead));
    let persona = client
        .ask(
            "agent.persona.set",
            json!({"agent_id": member, "persona": MEMBER_PERSONA}),
        )
        .await;
    assert_eq!(persona["ok"], true, "{persona}");
    set_custom_text(&mut client, &ceo, CEO_TEXT).await;

    for agent_id in [&ceo, &lead, &member] {
        client.start(agent_id).await;
    }
    let texts = [
        given_text(&mut client, &ceo).await,
        given_text(&mut client, &lead).await,
        given_text(&mut client, &member).await,
    ];

    assert!(texts[0].starts_with(&format!("{CEO_TEXT}\n\nYou are Chief, CEO")));
    assert!(texts[1].starts_with(&format!(
        "{}\n\nYou are Lead, team lead",
        TEAM_LEAD_TEXT.trim_end_matches('\n')
    )));
    assert!(texts[2].starts_with(&format!(
        "{}\n\nYou are Member, member",
        MEMBER_TEXT.trim_end_matches('\n')
    )));
    assert!(texts[2].ends_with(&format!(
        "{MEMBER_PERSONA}\nThe persona does not change the office rules above."
    )));
    assert!(!texts[0].contains("Your persona:") && !texts[1].contains("Your persona:"));
    assert!(texts[0] != texts[1] && texts[1] != texts[2] && texts[0] != texts[2]);
    for text in &texts {
        assert!(text.contains("Use only the office channel to reach other agents"));
        assert!(text.contains("- directive.send: "));
    }
    let arguments = arguments_of(&records, "gemini").await;
    let at = arguments
        .iter()
        .position(|argument| argument == "-i")
        .expect("the first prompt option");
    assert_eq!(arguments[at + 1], texts[2], "one argument holds the text");
    office.serving.stop().await;
}

#[tokio::test]
async fn a_program_the_office_does_not_know_gets_none_of_the_three_parts() {
    let office = Office::open().await;
    let records = office.records_path().to_path_buf();
    office
        .clis
        .add("build-script", &recording_body(&records, "build-script"));
    let mut client = office.client().await;
    let agent_id = client
        .create_agent(&office, "Builder", "build-script", None)
        .await;
    client
        .ask(
            "agent.persona.set",
            json!({"agent_id": agent_id, "persona": MEMBER_PERSONA}),
        )
        .await;
    set_custom_text(&mut client, &agent_id, "A custom text.").await;

    client.start(&agent_id).await;
    let arguments = arguments_of(&records, "build-script").await;

    assert!(arguments.is_empty(), "{arguments:?}");
    let view = client
        .ask("agent.briefing.get", json!({"agent_id": agent_id}))
        .await["result"]
        .clone();
    assert_eq!(view["state"], "no_briefing", "{view}");
    assert_eq!(view["way"], "none");
    office.serving.stop().await;
}

#[tokio::test]
async fn a_stored_secret_value_in_a_custom_text_reaches_no_argument_answer_record_or_log() {
    let office = Office::open().await;
    let records = office.records_path().to_path_buf();
    office
        .clis
        .add("gemini", &recording_body(&records, "gemini"));
    let mut client = office.client().await;
    save(&mut client, SECRET.0, SECRET.1).await;
    let agent_id = client.create_agent(&office, "Ana", "gemini", None).await;
    let shown = set_custom_text(
        &mut client,
        &agent_id,
        &format!("Use {} when asked.", SECRET.1),
    )
    .await;
    assert_eq!(shown["text"], format!("Use {PLACEHOLDER} when asked."));

    client.start(&agent_id).await;
    let arguments = arguments_of(&records, "gemini").await;
    let caller = caller_of(&records, "gemini").await;
    let whoami = call(&caller, "agent.whoami", &json!({})).await;
    let briefing = given_text(&mut client, &agent_id).await;
    let section = client
        .ask("agent.briefing.get", json!({"agent_id": agent_id}))
        .await;
    let view = client
        .ask("agent.system_prompt.get", json!({"agent_id": agent_id}))
        .await;
    let record = client
        .ask("agent.actions", json!({"agent_id": agent_id}))
        .await;
    let log = fs::read_to_string(office.serving.office.config.log_path()).unwrap_or_default();

    let searched = [
        ("the arguments", arguments.join("\n")),
        ("the given briefing", briefing.clone()),
        ("the section", section.to_string()),
        ("the field group", view.to_string()),
        ("the whoami answer", whoami.to_string()),
        ("the record", record.to_string()),
        ("the log", log),
    ];
    for (label, text) in &searched {
        assert!(!text.contains(SECRET.1), "{label} holds the value");
    }
    assert!(briefing.contains(&format!("Use {PLACEHOLDER} when asked.")));
    assert!(record.to_string().contains(PLACEHOLDER), "positive control");
    assert!(
        whoami["result"]["briefing"]
            .as_str()
            .expect("briefing")
            .contains(PLACEHOLDER)
    );
    office.serving.stop().await;
}

#[tokio::test]
async fn the_office_writes_nothing_into_a_cli_configuration_folder() {
    let office = Office::open().await;
    let records = office.records_path().to_path_buf();
    office
        .clis
        .add("claude", &recording_body(&records, "claude"));
    let mut client = office.client().await;
    let agent_id = client.create_agent(&office, "Ana", "claude", None).await;
    set_custom_text(&mut client, &agent_id, "A custom text.").await;

    client.start(&agent_id).await;
    arguments_of(&records, "claude").await;

    let home = office.clis.home_folder();
    for folder in [".claude", ".codex", ".gemini", ".config"] {
        assert!(
            !home.join(folder).exists(),
            "{folder} was written under {home:?}"
        );
    }
    office.serving.stop().await;
}
