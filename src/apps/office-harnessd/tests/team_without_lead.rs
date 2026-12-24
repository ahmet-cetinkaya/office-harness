// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! A team without a lead (0098) through a real server: the person and a CEO
//! agent make one, it takes members under the CEO, and a lead that arrives
//! later takes them over without stopping them.

mod support;

use std::sync::Arc;
use std::time::Duration;

use agent_infrastructure::persistence::SharedConnection;
use hierarchy_application::commands::send_directive::{Origin, Sender};
use hierarchy_application::common::interfaces::HierarchyStore;
use hierarchy_domain::{ReportKind, Role, Team, TeamName};
use hierarchy_infrastructure::persistence::repositories::hierarchy_repository::HierarchyRepository;
use hierarchy_infrastructure::services::agent_places::AgentPlaces;
use kernel::Timestamp;
use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use support::agent_named;
use support::archive_office::{busy_until, credential_body, ok, running_placed};
use support::kept_lab::{Lab, entry};
use support::office_client::{Client, Leave, Office, wait_for};
use support::secret_agents::{Caller, actions_of, agent_body, call, caller_of, kind_entries};

/// A running CEO and a team without a lead.
struct Fixture {
    office: Office,
    client: Client,
    ceo_id: String,
    ceo: Caller,
    web: String,
}

async fn fixture() -> Fixture {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (ceo_id, ceo) = running_placed(&office, &mut client, "ceo", (Role::Ceo, None), "").await;
    let team = ok(&mut client, "team.create", json!({"name": "Web"})).await;
    assert_eq!(team["lead_agent_id"], Value::Null, "{team}");
    let web = team["id"].as_str().expect("team id").to_owned();
    Fixture {
        office,
        client,
        ceo_id,
        ceo,
        web,
    }
}

impl Fixture {
    /// The person's create of an agent at a place of the team `Web`.
    async fn create(&mut self, name: &str, kind: &str) -> Value {
        self.office
            .clis
            .add(name, &agent_body(self.office.records_path(), name));
        self.client
            .ask(
                "agent.create",
                json!({"name": name, "command": name,
                       "working_folder": self.office.work_path(),
                       "role": {"kind": kind, "team_id": self.web}}),
            )
            .await
    }

    async fn created(&mut self, name: &str, kind: &str) -> String {
        let answer = self.create(name, kind).await;
        assert_eq!(answer["ok"], true, "{answer}");
        answer["result"]["id"].as_str().expect("id").to_owned()
    }

    /// The stored parent of an agent: the listing carries none.
    fn parent_of(&self, id: &str) -> Value {
        let database = self.office.serving.office.config.database_path();
        let parent: Option<String> = rusqlite::Connection::open(database)
            .expect("database")
            .query_row(
                "SELECT parent_agent_id FROM agent_agents WHERE id = ?1",
                [id],
                |row| row.get(0),
            )
            .expect("the agent row");
        json!(parent)
    }

    async fn web_in_tree(&mut self) -> Value {
        let tree = ok(&mut self.client, "hierarchy.tree", json!({})).await;
        tree["teams"]
            .as_array()
            .expect("teams")
            .iter()
            .find(|team| team["id"] == self.web.as_str())
            .expect("the team")
            .clone()
    }
}

fn answer_ok(answer: &Value) -> &Value {
    assert_eq!(answer["ok"], true, "{answer}");
    &answer["result"]
}

/// SC-003 and SC-004: the members sit under the CEO, which can direct them;
/// a lead that arrives takes them over and their sessions go on.
#[tokio::test]
async fn a_lead_that_arrives_takes_the_members_without_stopping_them() {
    let mut fixture = fixture().await;
    let ceo_id = fixture.ceo_id.clone();
    let member = fixture.created("mo", "member").await;
    assert_eq!(fixture.parent_of(&member), ceo_id.as_str());
    let team = fixture.web_in_tree().await;
    assert_eq!(team["lead"], Value::Null);
    assert_eq!(team["members"][0]["id"], member.as_str());
    fixture.client.start(&member).await;
    let caller = caller_of(fixture.office.records_path(), "mo").await;
    let sessions = fixture.client.sessions(&member).await;
    let directive = call(
        &fixture.ceo,
        "directive.send",
        &json!({"target_agent_id": member, "text": "go"}),
    )
    .await;
    answer_ok(&directive);

    let lead = fixture.created("bo", "lead").await;

    assert_eq!(fixture.parent_of(&member), lead.as_str());
    assert_eq!(fixture.parent_of(&lead), ceo_id.as_str());
    assert_eq!(fixture.client.sessions(&member).await, sessions);
    let me = call(&caller, "agent.whoami", &json!({})).await;
    assert_eq!(answer_ok(&me)["lead"]["agent_id"], lead.as_str(), "{me}");
}

/// FR-004: the second lead is refused with the name of the first, before an
/// agent exists, also when two arrive together.
#[tokio::test]
async fn two_leads_for_one_team_give_one_lead_and_one_refusal_without_an_agent() {
    let mut fixture = fixture().await;
    let mut other = fixture.office.client().await;
    fixture.office.clis.add("bo", "sleep 60\n");
    fixture.office.clis.add("lu", "sleep 60\n");
    let folder = fixture.office.work_path().to_owned();
    let web = fixture.web.clone();
    let fields = |name: &str| {
        json!({"name": name, "command": name, "working_folder": folder,
               "role": {"kind": "lead", "team_id": web}})
    };

    let (first, second) = tokio::join!(
        fixture.client.ask("agent.create", fields("bo")),
        other.ask("agent.create", fields("lu")),
    );

    let (made, refused) = if first["ok"] == true {
        (first, second)
    } else {
        (second, first)
    };
    let winner = answer_ok(&made)["name"].as_str().expect("name").to_owned();
    assert_eq!(refused["error"]["code"], "conflict", "{refused}");
    assert!(refused.to_string().contains(&winner), "{refused}");
    let agents = ok(&mut fixture.client, "agent.list", json!({})).await;
    assert_eq!(agents.as_array().expect("agents").len(), 2, "{agents}");
}

/// Make lead on a member of a team without a lead asks for no old lead.
#[tokio::test]
async fn a_member_becomes_the_lead_of_its_team_without_an_old_one() {
    let mut fixture = fixture().await;
    let ceo_id = fixture.ceo_id.clone();
    let member = fixture.created("mo", "member").await;
    let other = fixture.created("oz", "member").await;
    let web = fixture.web.clone();

    ok(
        &mut fixture.client,
        "team.change_lead",
        json!({"team_id": web, "new_lead_id": member, "expected_lead_id": null}),
    )
    .await;

    assert_eq!(fixture.parent_of(&member), ceo_id.as_str());
    assert_eq!(fixture.parent_of(&other), member.as_str());
}

/// SC-005 and US2: a CEO makes a team without a lead, renames it, fills it,
/// and gives it a lead; a second lead is refused.
#[tokio::test]
async fn a_ceo_makes_a_team_without_a_lead_and_fills_it() {
    let fixture = fixture().await;
    let ceo_id = fixture.ceo_id.clone();
    for name in ["dan", "lea", "lu"] {
        fixture.office.clis.add(name, "sleep 60\n");
    }

    let made = call(&fixture.ceo, "team.create", &json!({"name": "Docs"})).await;
    let docs = answer_ok(&made)["id"].as_str().expect("id").to_owned();
    assert_eq!(answer_ok(&made)["lead_agent_id"], Value::Null);
    let read = call(&fixture.ceo, "structure.read", &json!({})).await;
    let listed = answer_ok(&read)["teams"]
        .as_array()
        .expect("teams")
        .iter()
        .find(|team| team["id"] == docs.as_str())
        .expect("the new team")
        .clone();
    assert_eq!(listed["lead_agent_id"], Value::Null);
    let renamed = call(
        &fixture.ceo,
        "team.rename",
        &json!({"team_id": docs, "name": "Guides", "expected_name": "Docs"}),
    )
    .await;
    answer_ok(&renamed);
    let folder = fixture.office.work_path().to_owned();
    let create = |name: &str, kind: &str| {
        json!({"name": name, "command": name, "working_folder": folder,
               "role": {"kind": kind, "team_id": docs}})
    };
    let member = call(&fixture.ceo, "agent.create", &create("dan", "member")).await;
    let member = answer_ok(&member)["id"].as_str().expect("id").to_owned();
    assert_eq!(fixture.parent_of(&member), ceo_id.as_str());
    let lead = call(&fixture.ceo, "agent.create", &create("lea", "lead")).await;
    let lead = answer_ok(&lead)["id"].as_str().expect("id").to_owned();
    assert_eq!(fixture.parent_of(&member), lead.as_str());
    let second = call(&fixture.ceo, "agent.create", &create("lu", "lead")).await;
    assert_eq!(second["error"]["code"], "conflict", "{second}");
}

/// The delete of such a team by a CEO waits for the person, and its project
/// cannot be deleted while the team uses it.
#[tokio::test]
async fn a_delete_of_a_team_without_a_lead_waits_for_the_person() {
    let mut fixture = fixture().await;
    let folder = fixture.office.work_path().to_owned();
    let project = ok(
        &mut fixture.client,
        "project.create",
        json!({"name": "Shop", "folder": folder}),
    )
    .await;
    let team = ok(
        &mut fixture.client,
        "team.create",
        json!({"name": "Docs", "project_id": project["id"]}),
    )
    .await;

    let refused = fixture
        .client
        .ask("project.delete", json!({"project_id": project["id"]}))
        .await;
    assert_eq!(refused["ok"], false, "{refused}");
    assert!(refused.to_string().contains("Docs"), "{refused}");

    let asked = call(&fixture.ceo, "team.delete", &json!({"team_id": team["id"]})).await;
    answer_ok(&asked);
    let items = ok(&mut fixture.client, "needs_you.list", json!({})).await;
    assert!(items.to_string().contains("Docs"), "{items}");
}

/// A temp needs a lead in its team: its end could take the team with it.
#[tokio::test]
async fn a_temp_cannot_join_a_team_without_a_lead() {
    let mut fixture = fixture().await;
    fixture.office.clis.add("tmp", "sleep 60\n");

    for kind in ["lead", "member"] {
        let fields = json!({"name": "tmp", "command": "tmp",
            "working_folder": fixture.office.work_path(), "temp": true, "objective": "fix",
            "role": {"kind": kind, "team_id": fixture.web}});
        let refused = fixture.client.ask("agent.create", fields).await;
        assert_eq!(refused["error"]["code"], "refused", "{kind}: {refused}");
    }
}

/// A template fills a place of the team by the team alone.
#[tokio::test]
async fn a_template_fills_the_member_and_the_lead_place_of_the_team() {
    let mut fixture = fixture().await;
    let ceo_id = fixture.ceo_id.clone();
    fixture.office.clis.add("tpl", "sleep 60\n");
    let mut ids = Vec::new();
    for role in ["member", "lead"] {
        let body = json!({"body_version": 1, "name_pattern": format!("{role}-{{n}}"),
            "command": "tpl", "working_folder": fixture.office.work_path(), "role": role});
        let template = ok(
            &mut fixture.client,
            "template.save",
            json!({"name": role, "kind": "agent", "body": body}),
        )
        .await;
        let created = ok(
            &mut fixture.client,
            "template.create_agent",
            json!({"template_id": template["template"]["id"],
                   "place": {"team_id": fixture.web}}),
        )
        .await;
        ids.push(created["agent"]["id"].as_str().expect("id").to_owned());
    }

    assert_eq!(fixture.parent_of(&ids[0]), ids[1].as_str());
    assert_eq!(fixture.parent_of(&ids[1]), ceo_id.as_str());
}

/// SC-006: the team and its member are the same after a server restart.
#[tokio::test]
async fn a_team_without_a_lead_stays_after_a_restart() {
    let mut fixture = fixture().await;
    let member = fixture.created("mo", "member").await;
    let before = fixture.web_in_tree().await;

    let office = fixture
        .office
        .restart_editing(Leave::Normally, ServerOptions::default(), |_| {});
    fixture.office = Box::pin(office).await;
    fixture.client = fixture.office.client().await;

    assert_eq!(fixture.web_in_tree().await, before);
    assert_eq!(fixture.parent_of(&member), fixture.ceo_id.as_str());
}

/// 0068/FR-004: a running member is told once that it has a lead now.
#[tokio::test]
async fn a_running_member_is_told_once_about_its_new_lead() {
    let mut fixture = fixture().await;
    let typed = fixture.office.records_path().join("member.typed");
    fixture.office.clis.add(
        "claude",
        &format!("echo ready\nstty raw echo\ncat >> {}", typed.display()),
    );
    let answer = fixture
        .client
        .ask(
            "agent.create",
            json!({"name": "mo", "command": "claude",
                   "working_folder": fixture.office.work_path(),
                   "role": {"kind": "member", "team_id": fixture.web}}),
        )
        .await;
    let member = answer_ok(&answer)["id"].as_str().expect("id").to_owned();
    fixture.client.start(&member).await;
    fixture
        .client
        .wait_for_status(&member, "waiting_for_input")
        .await;

    fixture.created("Zelda", "lead").await;

    let read = || std::fs::read_to_string(&typed).unwrap_or_default();
    wait_for("the briefing update", || {
        read().contains("Zelda").then_some(())
    })
    .await;
    tokio::time::sleep(Duration::from_millis(2500)).await;
    let notes = read()
        .matches("The office changed what you were told")
        .count();
    assert_eq!(notes, 1, "{}", read());
}

/// The person's switch stops a CEO from placing anyone into a team that it
/// names: that changes the structure (0098, 0074/FR-006).
#[tokio::test]
async fn with_the_switch_off_a_ceo_cannot_fill_a_team_without_a_lead() {
    let mut fixture = fixture().await;
    fixture
        .client
        .set_setting("agents_change_structure", "off")
        .await;

    for kind in ["lead", "member"] {
        let fields = json!({"name": kind, "command": "claude",
            "working_folder": fixture.office.work_path(),
            "role": {"kind": kind, "team_id": fixture.web}});
        let refused = call(&fixture.ceo, "agent.create", &fields).await;
        assert_eq!(refused["error"]["code"], "refused", "{kind}: {refused}");
    }

    let agents = ok(&mut fixture.client, "agent.list", json!({})).await;
    assert_eq!(agents.as_array().expect("agents").len(), 1, "{agents}");
}

/// A team without a lead has no agent of its own to hold, so the holds of the
/// CEO apply.
#[tokio::test]
async fn a_hold_on_the_ceo_stops_it_from_filling_a_team_without_a_lead() {
    let mut fixture = fixture().await;
    let ceo_id = fixture.ceo_id.clone();
    ok(&mut fixture.client, "hold.set", json!({"agent_id": ceo_id})).await;

    let fields = json!({"name": "mo", "command": "claude",
        "working_folder": fixture.office.work_path(),
        "role": {"kind": "member", "team_id": fixture.web}});
    let create = call(&fixture.ceo, "agent.create", &fields).await;
    let rename = call(
        &fixture.ceo,
        "team.rename",
        &json!({"team_id": fixture.web, "name": "Docs", "expected_name": "Web"}),
    )
    .await;

    assert_eq!(create["error"]["code"], "refused", "{create}");
    assert_eq!(rename["error"]["code"], "refused", "{rename}");
}

/// The accept of the person deletes such a team.
#[tokio::test]
async fn the_person_accepts_the_delete_of_a_team_without_a_lead() {
    let mut fixture = fixture().await;
    let asked = call(
        &fixture.ceo,
        "team.delete",
        &json!({"team_id": fixture.web}),
    )
    .await;
    let item_id = answer_ok(&asked)["item_id"].clone();

    let accepted = ok(
        &mut fixture.client,
        "needs_you.confirm",
        json!({"item_id": item_id, "accept": true}),
    )
    .await;

    let tree = ok(&mut fixture.client, "hierarchy.tree", json!({})).await;
    assert_eq!(tree["teams"], json!([]), "{accepted}");
}

/// A CLI that stays busy until `<records>/go` exists, and then keeps what is
/// typed to it in `<records>/<name>.typed`.
fn busy_then_typed(records: &std::path::Path, name: &str) -> String {
    format!(
        "{}\nstty raw echo\ncat >> {}/{name}.typed",
        busy_until(records, "go"),
        records.display()
    )
}

/// SC-003: a report that waits for the CEO and a directive that waits for a
/// member are still typed after a lead arrived between them.
#[tokio::test]
async fn what_waited_before_the_lead_arrived_is_still_typed() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let records = office.records_path().to_path_buf();
    let (_, ceo) = running_placed(
        &office,
        &mut client,
        "ceo",
        (Role::Ceo, None),
        &busy_then_typed(&records, "ceo"),
    )
    .await;
    let team = ok(&mut client, "team.create", json!({"name": "Web"})).await;
    office.clis.add(
        "mo",
        &credential_body(&records, "mo", &busy_then_typed(&records, "mo")),
    );
    let answer = client
        .ask(
            "agent.create",
            json!({"name": "mo", "command": "mo", "working_folder": office.work_path(),
                   "role": {"kind": "member", "team_id": team["id"]}}),
        )
        .await;
    let member = answer_ok(&answer)["id"].as_str().expect("id").to_owned();
    client.start(&member).await;
    let member_caller = caller_of(&records, "mo").await;
    client.wait_for_status(&member, "working").await;
    let report = call(
        &member_caller,
        "report.send",
        &json!({"kind": "done", "text": "tests pass"}),
    )
    .await;
    assert_eq!(answer_ok(&report)["delivery"], "waiting", "{report}");
    let directive = call(
        &ceo,
        "directive.send",
        &json!({"target_agent_id": member, "text": "ship it"}),
    )
    .await;
    assert_eq!(answer_ok(&directive)["delivery"], "waiting", "{directive}");

    office.clis.add("bo", "sleep 60\n");
    let lead = client
        .ask(
            "agent.create",
            json!({"name": "bo", "command": "bo", "working_folder": office.work_path(),
                   "role": {"kind": "lead", "team_id": team["id"]}}),
        )
        .await;
    answer_ok(&lead);
    std::fs::write(records.join("go"), "").expect("release");

    for (name, words) in [("ceo", "tests pass"), ("mo", "ship it")] {
        wait_for(words, || {
            std::fs::read_to_string(records.join(format!("{name}.typed")))
                .unwrap_or_default()
                .contains(words)
                .then_some(())
        })
        .await;
    }
    office.serving.stop().await;
}

/// SC-003 and 0063/FR-002: the same two entries stay when the server starts
/// again between the arrival of the lead and the typing.
#[tokio::test]
async fn what_waited_before_the_lead_arrived_is_kept_over_a_server_start() {
    let lab = Lab::new();
    let seed = lab.seed();
    let ceo = seed.lead;
    let member = agent_named(seed.services.machine.id, "Mo");
    let lead = agent_named(seed.services.machine.id, "Bo");
    for agent in [&member, &lead] {
        seed.services.agents.insert(agent).expect("agent");
    }
    let (member, lead) = (member.id, lead.id);
    let database = rusqlite::Connection::open(seed.config.database_path()).expect("database");
    let store: Arc<dyn HierarchyStore> = Arc::new(HierarchyRepository::new(
        SharedConnection::new(database).handle(),
        AgentPlaces::new(),
    ));
    let team = Team::new(
        TeamName::parse("Web").expect("name"),
        None,
        None,
        Timestamp::from_unix_millis(1),
    );
    store.save_team_and_place_lead(&team, None).expect("team");
    store
        .place_agent(member, Some(Role::Member), Some(ceo), Some(team.id()))
        .expect("member");
    let report = Origin::Report {
        text: "done: tests pass".to_owned(),
        kind: ReportKind::Done,
    };
    seed.keep(
        &entry(Sender::Agent(member), ceo, "tests pass", report),
        false,
    );
    seed.keep(
        &entry(Sender::Agent(ceo), member, "ship it", Origin::Directive),
        false,
    );
    store
        .place_agent(lead, Some(Role::Lead), Some(ceo), Some(team.id()))
        .expect("lead");
    seed.interrupt(ceo);
    seed.interrupt(member);
    drop(seed);

    let restarted = lab.restart().await;

    assert_eq!(restarted.waiting_texts(ceo), ["tests pass"]);
    assert_eq!(restarted.waiting_texts(member), ["ship it"]);
}

/// SC-004: without a CEO the report of such a member reaches the person.
#[tokio::test]
async fn without_a_ceo_the_report_of_a_member_reaches_the_person() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let records = office.records_path().to_path_buf();
    let team = ok(&mut client, "team.create", json!({"name": "Web"})).await;
    office
        .clis
        .add("mo", &credential_body(&records, "mo", "echo ready"));
    let answer = client
        .ask(
            "agent.create",
            json!({"name": "mo", "command": "mo", "working_folder": office.work_path(),
                   "role": {"kind": "member", "team_id": team["id"]}}),
        )
        .await;
    let member = answer_ok(&answer)["id"].as_str().expect("id").to_owned();
    client.start(&member).await;
    let caller = caller_of(&records, "mo").await;

    let report = call(
        &caller,
        "report.send",
        &json!({"kind": "done", "text": "tests pass"}),
    )
    .await;

    assert_eq!(answer_ok(&report)["receiver"], "person", "{report}");
    office.serving.stop().await;
}

/// The structure changes by one agent that a window of 60 seconds allows.
const STRUCTURE_LIMIT: usize = 20;

async fn structure_notices(client: &mut Client) -> Vec<String> {
    let listed = ok(client, "notification.list", json!({})).await;
    listed
        .as_array()
        .expect("notifications")
        .iter()
        .filter(|row| row["event"] == "structure_changed")
        .map(Value::to_string)
        .collect()
}

async fn structure_entries(client: &mut Client, agent_id: &str) -> usize {
    kind_entries(&actions_of(client, agent_id).await, "structure_change").len()
}

/// 0074/FR-007: a lead that takes over members is one structure change, with
/// one record entry and one notification, as a change of lead is.
#[tokio::test]
async fn a_lead_that_a_ceo_creates_over_members_is_told_as_one_structure_change() {
    let mut fixture = fixture().await;
    let ceo_id = fixture.ceo_id.clone();
    fixture.created("mo", "member").await;
    fixture.office.clis.add("bo", "sleep 60\n");
    let before = structure_entries(&mut fixture.client, &ceo_id).await;

    let fields = json!({"name": "bo", "command": "bo",
        "working_folder": fixture.office.work_path(),
        "role": {"kind": "lead", "team_id": fixture.web}});
    answer_ok(&call(&fixture.ceo, "agent.create", &fields).await);

    let entries = structure_entries(&mut fixture.client, &ceo_id).await;
    assert_eq!(entries, before + 1);
    let notices = structure_notices(&mut fixture.client).await;
    assert_eq!(notices.len(), 1, "{notices:?}");
    assert!(
        notices[0].contains("made bo the lead of the team Web"),
        "{notices:?}"
    );
}

/// At the structure limit such a lead is refused and no agent is made; a lead
/// for a team without members stays a plain create.
#[tokio::test]
async fn a_lead_over_members_counts_under_the_structure_limit() {
    let mut fixture = fixture().await;
    let empty = ok(&mut fixture.client, "team.create", json!({"name": "Docs"})).await;
    fixture.created("mo", "member").await;
    let folder = fixture.office.work_path().to_owned();
    for index in 0..STRUCTURE_LIMIT {
        let fields = json!({"name": format!("P{index}"), "folder": folder});
        answer_ok(&call(&fixture.ceo, "project.create", &fields).await);
    }
    fixture.office.clis.add("bo", "sleep 60\n");
    let lead = |team: &Value| {
        json!({"name": "bo", "command": "bo", "working_folder": folder,
               "role": {"kind": "lead", "team_id": team}})
    };

    let refused = call(&fixture.ceo, "agent.create", &lead(&json!(fixture.web))).await;

    assert_eq!(refused["error"]["code"], "refused", "{refused}");
    assert!(
        refused
            .to_string()
            .contains("structure changes by one agent"),
        "{refused}"
    );
    let agents = ok(&mut fixture.client, "agent.list", json!({})).await;
    assert_eq!(agents.as_array().expect("agents").len(), 2, "{agents}");
    answer_ok(&call(&fixture.ceo, "agent.create", &lead(&empty["id"])).await);
}

/// A team lead reaches no team without a lead: it may neither fill, rename,
/// move into, nor delete one.
#[tokio::test]
async fn a_team_lead_is_refused_everything_on_a_team_without_a_lead() {
    let mut fixture = fixture().await;
    let records = fixture.office.records_path().to_path_buf();
    fixture.office.clis.add("lea", &agent_body(&records, "lea"));
    let ops = ok(
        &mut fixture.client,
        "team.create",
        json!({"name": "Ops", "lead": {"name": "lea", "command": "lea",
               "working_folder": fixture.office.work_path()}}),
    )
    .await;
    let lea_id = ops["lead_agent_id"].as_str().expect("lead").to_owned();
    fixture.client.start(&lea_id).await;
    let lea = caller_of(&records, "lea").await;
    let web = fixture.web.clone();
    let folder = fixture.office.work_path().to_owned();
    let create = |kind: &str| {
        json!({"name": "new", "command": "lea", "working_folder": folder,
               "role": {"kind": kind, "team_id": web}})
    };
    let before = fixture.web_in_tree().await;

    for (kind, fields, code) in [
        ("agent.create", create("member"), "invalid"),
        ("agent.create", create("lead"), "refused"),
        (
            "team.rename",
            json!({"team_id": web, "name": "Docs", "expected_name": "Web"}),
            "refused",
        ),
        (
            "agent.move",
            json!({"agent_id": lea_id, "team_id": web,
                   "expected_team_id": ops["id"], "expected_role": "lead"}),
            "refused",
        ),
        ("team.delete", json!({"team_id": web}), "refused"),
    ] {
        let answer = call(&lea, kind, &fields).await;
        assert_eq!(answer["error"]["code"], code, "{kind}: {answer}");
    }

    assert_eq!(fixture.web_in_tree().await, before);
}

async fn place_changes(client: &mut Client, agent_id: &str) -> Vec<String> {
    kind_entries(&actions_of(client, agent_id).await, "place_change")
        .into_iter()
        .map(Value::to_string)
        .collect()
}

/// 0040 D7: a move of a team without a lead is recorded on each member.
#[tokio::test]
async fn a_move_of_a_team_without_a_lead_is_recorded_on_each_member() {
    let mut fixture = fixture().await;
    let first = fixture.created("mo", "member").await;
    let second = fixture.created("oz", "member").await;
    let folder = json!({"name": "Shop", "folder": fixture.office.work_path()});
    let project = ok(&mut fixture.client, "project.create", folder).await;
    let web = fixture.web.clone();

    ok(
        &mut fixture.client,
        "team.move",
        json!({"team_id": web, "project_id": project["id"], "expected_project_id": null}),
    )
    .await;

    for member in [&first, &second] {
        let entries = place_changes(&mut fixture.client, member).await;
        assert!(
            entries
                .iter()
                .any(|entry| entry.contains("team Web: project:")),
            "{entries:?}"
        );
    }
}

/// 0040 D7: a lead that arrives writes one entry per member that it takes
/// over, whether the person creates it or a template does.
#[tokio::test]
async fn a_lead_that_arrives_records_each_member_that_it_takes_over() {
    for by_template in [false, true] {
        let mut fixture = fixture().await;
        let first = fixture.created("mo", "member").await;
        let second = fixture.created("oz", "member").await;
        let before = place_changes(&mut fixture.client, &first).await.len();

        if by_template {
            fixture.office.clis.add("tpl", "sleep 60\n");
            let body = json!({"body_version": 1, "name_pattern": "bo", "command": "tpl",
                "working_folder": fixture.office.work_path(), "role": "lead"});
            let template = ok(
                &mut fixture.client,
                "template.save",
                json!({"name": "lead", "kind": "agent", "body": body}),
            )
            .await;
            ok(
                &mut fixture.client,
                "template.create_agent",
                json!({"template_id": template["template"]["id"],
                       "place": {"team_id": fixture.web}}),
            )
            .await;
        } else {
            fixture.created("bo", "lead").await;
        }

        for member in [&first, &second] {
            let entries = place_changes(&mut fixture.client, member).await;
            assert_eq!(entries.len(), before + 1, "{by_template}: {entries:?}");
            assert!(
                entries
                    .iter()
                    .any(|entry| entry.contains("parent: ceo -> bo")),
                "{by_template}: {entries:?}"
            );
        }
    }
}
