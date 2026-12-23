// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! Every example of the three default system prompts (0079/FR-003,
//! 0073/FR-001) is sent to a real server by an agent of the role that reads
//! it. The test replaces only the values of an example, never its fields, so
//! an example that lacks a required field is refused and fails here.

mod support;

use agent_domain::services::{DEFAULT_CEO_GUIDE, MEMBER_TEXT, TEAM_LEAD_TEXT};
use hierarchy_domain::Role;
use serde_json::{Map, Value, json};
use support::archive_office::{credential_body, running_placed};
use support::office_client::{Client, Office};
use support::secret_agents::{Caller, call, caller_of, grant, save};

const GRANTED_SECRET: &str = "GRANTED_KEY";
const ASKED_SECRET: &str = "ASKED_KEY";
const SECRET_VALUE: &str = "value-of-the-secret";

/// The one example that a bare office cannot accept: no agent is interrupted.
/// The server reads the fields before it looks at the status.
const EXPECTED_STATE_REFUSAL: (&str, &str) = ("agent.resume", "already running");

struct Example {
    kind: String,
    fields: Map<String, Value>,
}

type Refused = (&'static str, String, String);

/// The records that the values of one role's examples name.
struct Targets {
    role: &'static str,
    lead_id: String,
    running_agent: String,
    stopped_agent: String,
    card_to_read: String,
    card_to_move: String,
    project_id: String,
    team_id: String,
    team_without_lead_id: String,
    unused_project_id: String,
    folder: String,
}

struct Fixture {
    office: Office,
    client: Client,
    ceo: (Caller, Targets),
    lead: (Caller, Targets),
    member: (Caller, Targets),
}

/// The `name '{...}'` code spans of a markdown text.
fn examples_of_markdown(text: &str) -> Vec<Example> {
    text.split('`')
        .skip(1)
        .step_by(2)
        .filter_map(|span| {
            let (kind, rest) = span.split_once(" '{")?;
            let (body, _) = rest.rsplit_once('\'')?;
            Some(example(kind, &format!("{{{body}")))
        })
        .collect()
}

/// The `name {...}` examples of the CEO guide, which names a field without a
/// value where any value does.
fn examples_of_guide(text: &str) -> Vec<Example> {
    text.match_indices(" {")
        .filter_map(|(at, _)| {
            let kind = text[..at].rsplit(char::is_whitespace).next()?;
            if !kind.contains('.') {
                return None;
            }
            let body = balanced_braces(&text[at + 1..])?;
            Some(example(kind, &with_null_values(body)))
        })
        .collect()
}

fn example(kind: &str, body: &str) -> Example {
    let fields = serde_json::from_str(body)
        .unwrap_or_else(|error| panic!("the example of {kind} is no JSON: {error}: {body}"));
    Example {
        kind: kind.to_owned(),
        fields,
    }
}

fn balanced_braces(text: &str) -> Option<&str> {
    let mut depth = 0_usize;
    for (at, character) in text.char_indices() {
        match character {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return Some(&text[..=at]);
        }
    }
    None
}

/// Writes `"name":null` for each field that stands without a value.
fn with_null_values(body: &str) -> String {
    let mut written = String::new();
    let mut last_mark = ' ';
    let mut is_in_text = false;
    let mut is_field_name = false;
    for (at, character) in body.char_indices() {
        written.push(character);
        if character != '"' {
            if !is_in_text && !character.is_whitespace() {
                last_mark = character;
            }
            continue;
        }
        is_in_text = !is_in_text;
        if is_in_text {
            is_field_name = matches!(last_mark, '{' | ',');
        } else if is_field_name && !body[at + 1..].trim_start().starts_with(':') {
            written.push_str(":null");
        }
    }
    written
}

/// Gives each field of an example a value of this office. No field is added
/// or removed.
fn with_values_of(kind: &str, fields: &mut Map<String, Value>, targets: &Targets) {
    let is_lead_create = fields
        .get("role")
        .is_some_and(|role| role["kind"] == "lead");
    for (name, value) in fields.iter_mut() {
        if is_lead_create && name == "name" {
            *value = json!(format!("lead-of-empty-{}", targets.role));
            continue;
        }
        if let Value::Object(nested) = value {
            with_values_of_nested(name, nested, targets);
            continue;
        }
        if let Some(replacement) = value_of(kind, name, targets) {
            *value = replacement;
        } else if value.is_null() {
            *value = filler_of(name);
        }
    }
}

/// The `lead` of `team.create` and the `role` of `agent.create`. A role that
/// names a team asks for the lead of a team that has none.
fn with_values_of_nested(name: &str, fields: &mut Map<String, Value>, targets: &Targets) {
    if name == "lead" {
        if let Some(lead_name) = fields.get_mut("name") {
            *lead_name = json!(format!("new-lead-{}", targets.role));
        }
        if let Some(command) = fields.get_mut("command") {
            *command = json!("claude");
        }
    }
    if let Some(parent) = fields.get_mut("parent_agent_id") {
        *parent = json!(targets.lead_id);
    }
    if let Some(team) = fields.get_mut("team_id") {
        *team = json!(targets.team_without_lead_id);
    }
}

/// The value for a field that names a record of this office, or that must be
/// unique in it. `None` keeps the value that the text shows.
fn value_of(kind: &str, name: &str, targets: &Targets) -> Option<Value> {
    let value = match name {
        "agent_id" if kind == "agent.start" => json!(targets.stopped_agent),
        "agent_id" | "target_agent_id" => json!(targets.running_agent),
        "card_id" if kind == "board.move" => json!(targets.card_to_move),
        "card_id" => json!(targets.card_to_read),
        "expected_version" => json!(1),
        "request_key" => json!(format!("key-{}", targets.role)),
        "name" if kind == "secret.get" => json!(GRANTED_SECRET),
        "name" if kind == "secret.grant" => json!(ASKED_SECRET),
        "name" => json!(format!("{}-{}", kind.replace('.', "-"), targets.role)),
        "folder" if kind == "project.set_folder" => json!(format!("{}/..", targets.folder)),
        "folder" | "expected_folder" => json!(targets.folder),
        "project_id" if kind == "project.delete" => json!(targets.unused_project_id),
        "project_id" => json!(targets.project_id),
        "team_id" => json!(targets.team_id),
        _ => return None,
    };
    Some(value)
}

/// The value for a field that the guide names without one.
fn filler_of(name: &str) -> Value {
    match name {
        "command" => json!("claude"),
        "status" => json!("todo"),
        "note" => json!(""),
        "persona" => json!("Review every change twice."),
        _ => json!("Check the login test."),
    }
}

/// The refused examples as `(role, request, reason)`.
async fn send_each(caller: &Caller, targets: &Targets, examples: Vec<Example>) -> Vec<Refused> {
    let mut refused = Vec::new();
    for Example { kind, mut fields } in examples {
        with_values_of(&kind, &mut fields, targets);
        let answer = call(caller, &kind, &Value::Object(fields)).await;
        let is_expected_refusal = kind == EXPECTED_STATE_REFUSAL.0
            && answer["error"]["message"]
                .as_str()
                .is_some_and(|message| message.contains(EXPECTED_STATE_REFUSAL.1));
        if answer["ok"] != true && !is_expected_refusal {
            let reason = answer["error"]["message"].as_str().unwrap_or_default();
            refused.push((targets.role, kind, reason.to_owned()));
        }
    }
    refused
}

async fn made(client: &mut Client, kind: &str, fields: Value) -> Value {
    let answer = client.ask(kind, fields).await;
    assert_eq!(answer["ok"], true, "{kind}: {answer}");
    answer["result"].clone()
}

async fn card(client: &mut Client, key: &str, assignee: Option<&str>) -> String {
    let fields = json!({"title": key, "note": "", "status": "todo", "request_key": key,
        "assignee_id": assignee});
    made(client, "board.create", fields).await["card"]["id"]
        .as_str()
        .expect("a card id")
        .to_owned()
}

async fn targets(
    office: &Office,
    client: &mut Client,
    role: &'static str,
    lead_id: &str,
    assignee: Option<&str>,
) -> Targets {
    let place_under_lead = (Role::Member, Some(lead_id));
    let running = format!("running-{role}");
    let (running_agent, _) = running_placed(office, client, &running, place_under_lead, "").await;
    let stopped = format!("stopped-{role}");
    let (stopped_agent, _) = running_placed(office, client, &stopped, place_under_lead, "").await;
    made(client, "agent.stop", json!({"agent_id": stopped_agent})).await;
    client.wait_for_session_end(&stopped_agent).await;
    let folder = office.work_path();
    let project = made(
        client,
        "project.create",
        json!({"name": role, "folder": folder}),
    )
    .await;
    let team = made(
        client,
        "team.create",
        json!({"name": role, "project_id": project["id"],
            "lead": {"name": format!("lead-of-{role}"), "command": "claude"}}),
    )
    .await;
    let empty_team = made(
        client,
        "team.create",
        json!({"name": format!("empty-{role}"), "project_id": project["id"]}),
    )
    .await;
    let unused_name = format!("unused-{role}");
    let unused = made(
        client,
        "project.create",
        json!({"name": unused_name, "folder": folder}),
    )
    .await;
    Targets {
        role,
        lead_id: lead_id.to_owned(),
        unused_project_id: unused["id"].as_str().expect("a project id").to_owned(),
        running_agent,
        stopped_agent,
        card_to_read: card(client, &format!("read-{role}"), assignee).await,
        card_to_move: card(client, &format!("move-{role}"), None).await,
        project_id: project["id"].as_str().expect("a project id").to_owned(),
        team_id: team["id"].as_str().expect("a team id").to_owned(),
        team_without_lead_id: empty_team["id"].as_str().expect("a team id").to_owned(),
        folder: folder.to_owned(),
    }
}

/// A lead of a team that has a project, as its create example needs: a new
/// member takes the folder of that project.
async fn running_lead(office: &Office, client: &mut Client) -> (String, Caller) {
    office
        .clis
        .add("lead", &credential_body(office.records_path(), "lead", ""));
    let project = made(
        client,
        "project.create",
        json!({"name": "lead-team", "folder": office.work_path()}),
    )
    .await;
    let team = made(
        client,
        "team.create",
        json!({"name": "lead-team", "project_id": project["id"],
            "lead": {"name": "lead", "command": "lead"}}),
    )
    .await;
    let lead_id = team["lead_agent_id"]
        .as_str()
        .expect("a lead id")
        .to_owned();
    client.start(&lead_id).await;
    (lead_id, caller_of(office.records_path(), "lead").await)
}

async fn fixture() -> Fixture {
    let office = Office::open().await;
    office.clis.add("claude", "sleep 30");
    let mut client = office.client().await;
    let (_, ceo) = running_placed(&office, &mut client, "ceo", (Role::Ceo, None), "").await;
    let (lead_id, lead) = running_lead(&office, &mut client).await;
    let member_place = (Role::Member, Some(lead_id.as_str()));
    let (member_id, member) =
        running_placed(&office, &mut client, "member", member_place, "").await;
    for name in [GRANTED_SECRET, ASKED_SECRET] {
        assert_eq!(save(&mut client, name, SECRET_VALUE).await["ok"], true);
    }
    assert_eq!(
        grant(&mut client, GRANTED_SECRET, &member_id).await["ok"],
        true
    );
    let assignee = Some(member_id.as_str());
    let ceo_targets = targets(&office, &mut client, "ceo", &lead_id, None).await;
    let lead_targets = targets(&office, &mut client, "lead", &lead_id, None).await;
    let member_targets = targets(&office, &mut client, "member", &lead_id, assignee).await;
    Fixture {
        office,
        client,
        ceo: (ceo, ceo_targets),
        lead: (lead, lead_targets),
        member: (member, member_targets),
    }
}

/// The team lead text adds these fields to its create example for a temp.
fn temp_create_of(examples: &[Example]) -> Example {
    let create = examples
        .iter()
        .find(|example| example.kind == "agent.create")
        .expect("a create example");
    let mut fields = create.fields.clone();
    assert!(TEAM_LEAD_TEXT.contains(r#"add `"temp":true,"objective":"<the job>"`"#));
    fields.insert("temp".to_owned(), json!(true));
    fields.insert("objective".to_owned(), json!("Fix the login test."));
    Example {
        kind: create.kind.clone(),
        fields,
    }
}

#[tokio::test]
async fn every_example_of_the_default_texts_is_accepted_from_its_role() {
    let fixture = fixture().await;
    let lead_examples = examples_of_markdown(TEAM_LEAD_TEXT);
    let temp_create = temp_create_of(&lead_examples);
    let member_examples = examples_of_markdown(MEMBER_TEXT);
    let guide_examples = examples_of_guide(DEFAULT_CEO_GUIDE);
    assert_eq!(lead_examples.len(), 16);
    assert!(member_examples.len() >= 5, "{}", member_examples.len());
    assert!(guide_examples.len() >= 18, "{}", guide_examples.len());

    let mut refused = send_each(&fixture.member.0, &fixture.member.1, member_examples).await;
    refused.extend(send_each(&fixture.lead.0, &fixture.lead.1, lead_examples).await);
    let temp_targets = Targets {
        role: "temp",
        ..fixture.lead.1
    };
    refused.extend(send_each(&fixture.lead.0, &temp_targets, vec![temp_create]).await);
    refused.extend(send_each(&fixture.ceo.0, &fixture.ceo.1, guide_examples).await);

    assert_eq!(refused, Vec::<Refused>::new());
    drop(fixture.client);
    fixture.office.serving.stop().await;
}
