// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! Confirmation items (0074/FR-004, FR-005, FR-010) through a real server,
//! real agent sessions, and the real helper: an archive, a restore, a
//! permanent delete, a team or project delete, and a grant change nothing
//! until the person accepts; the accept runs the shown action once, a moved
//! set or a newer request makes an item stale, and the asker reads every
//! outcome with `confirmation.list`.

mod support;

use hierarchy_domain::Role;
use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use support::archive_office::{ok, place, running_placed};
use support::office_client::{Client, Leave, Office, error_text};
use support::secret_agents::{
    Caller, actions_of, agent_body, call, caller_of, kind_entries, running_agent, save,
};

const SECRET_VALUE: &str = "s3cr3t-value-0074";
const MAX_OPEN_ITEMS: usize = 10;
const STRUCTURE_SWITCH: &str = "agents_change_structure";
const SWITCH_OFF_REASON: &str = "the person switched off agent changes of the office structure";

/// A CEO over the team `Web` (running lead `Lead`, stopped members `Ann` and
/// `Ben`) and the team `Ops` (stopped lead `Olga`).
struct Fixture {
    office: Office,
    client: Client,
    ceo_id: String,
    ceo: Caller,
    lead_id: String,
    lead: Caller,
    web: String,
    ops: String,
    olga: String,
    ann: String,
    ben: String,
}

async fn stopped(office: &Office, client: &mut Client, name: &str) -> String {
    let command = name.to_lowercase();
    office.clis.add(&command, "sleep 60\n");
    client.create_agent(office, name, &command, None).await
}

async fn team_led_by(client: &mut Client, name: &str, lead: &str) -> String {
    let team = ok(
        client,
        "team.create",
        json!({"name": name, "lead_agent_id": lead}),
    )
    .await;
    team["id"].as_str().expect("team id").to_owned()
}

async fn fixture() -> Fixture {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (ceo_id, ceo) = running_placed(&office, &mut client, "ceo", (Role::Ceo, None), "").await;
    let (lead_id, lead) = running_agent(&office, &mut client, "lead").await;
    let web = team_led_by(&mut client, "Web", &lead_id).await;
    let ann = stopped(&office, &mut client, "Ann").await;
    place(&office, &ann, Role::Member, Some(&lead_id));
    let ben = stopped(&office, &mut client, "Ben").await;
    place(&office, &ben, Role::Member, Some(&lead_id));
    let olga = stopped(&office, &mut client, "Olga").await;
    let ops = team_led_by(&mut client, "Ops", &olga).await;
    Fixture {
        office,
        client,
        ceo_id,
        ceo,
        lead_id,
        lead,
        web,
        ops,
        olga,
        ann,
        ben,
    }
}

/// Asks for a confirmed action and returns the id of the open item.
async fn opened(caller: &Caller, kind: &str, fields: &Value) -> String {
    let answer = call(caller, kind, fields).await;
    assert_eq!(answer["ok"], true, "{kind}: {answer}");
    assert_eq!(answer["result"]["state"], "open", "{answer}");
    answer["result"]["item_id"]
        .as_str()
        .expect("item id")
        .to_owned()
}

async fn confirm(client: &mut Client, item_id: &str, accept: bool) -> Value {
    client
        .ask(
            "needs_you.confirm",
            json!({"item_id": item_id, "accept": accept}),
        )
        .await
}

async fn confirmations(client: &mut Client) -> Vec<Value> {
    let listed = client.ask("needs_you.list", json!({})).await;
    listed["result"]["items"]
        .as_array()
        .expect("items")
        .iter()
        .filter(|item| item["kind"] == "confirmation")
        .cloned()
        .collect()
}

async fn ids_of(client: &mut Client, kind: &str) -> Vec<String> {
    let listed = ok(client, kind, json!({})).await;
    listed
        .as_array()
        .expect("agents")
        .iter()
        .filter_map(|agent| agent["id"].as_str().map(str::to_owned))
        .collect()
}

async fn listed_states(caller: &Caller) -> Vec<(String, String)> {
    let answer = call(caller, "confirmation.list", &json!({})).await;
    assert_eq!(answer["ok"], true, "{answer}");
    answer["result"]["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(|item| {
            (
                item["item_id"].as_str().expect("id").to_owned(),
                item["state"].as_str().expect("state").to_owned(),
            )
        })
        .collect()
}

fn state_of(states: &[(String, String)], item_id: &str) -> String {
    states
        .iter()
        .find(|(id, _)| id == item_id)
        .map(|(_, state)| state.clone())
        .expect("the item is listed")
}

/// SC-004 and SC-011: an archive item changes nothing, shows the set, and
/// runs once on accept; a permanent delete of an active agent is refused
/// with no item; the archived agent's restore and delete each make one item
/// and run after the accept; a second accept runs nothing.
#[tokio::test]
async fn archive_restore_and_delete_run_only_after_the_accept() {
    let mut fixture = fixture().await;
    let ann = fixture.ann.clone();
    let ceo_id = fixture.ceo_id.clone();

    let refused = call(&fixture.ceo, "agent.delete", &json!({"agent_id": ann})).await;
    let (code, message) = error_text(&refused);
    assert_eq!(code, "refused", "{refused}");
    assert_eq!(message, "only an archived agent is deleted permanently");
    assert_eq!(confirmations(&mut fixture.client).await.len(), 0);

    let archive = opened(&fixture.ceo, "agent.archive", &json!({"agent_id": ann})).await;
    let items = confirmations(&mut fixture.client).await;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["action"], "archive_agent");
    assert_eq!(items[0]["expected_agent_ids"], json!([ann]));
    assert!(
        ids_of(&mut fixture.client, "agent.list")
            .await
            .contains(&ann)
    );

    let accepted = confirm(&mut fixture.client, &archive, true).await;
    assert_eq!(accepted["result"]["state"], "accepted", "{accepted}");
    let again = confirm(&mut fixture.client, &archive, true).await;
    assert_eq!(error_text(&again).0, "conflict", "{again}");
    assert!(
        ids_of(&mut fixture.client, "agent.list_archived")
            .await
            .contains(&ann)
    );

    let restore = opened(&fixture.ceo, "agent.restore", &json!({"agent_id": ann})).await;
    let declined = confirm(&mut fixture.client, &restore, false).await;
    assert_eq!(declined["result"]["state"], "declined", "{declined}");
    let delete = opened(&fixture.ceo, "agent.delete", &json!({"agent_id": ann})).await;
    assert!(
        ids_of(&mut fixture.client, "agent.list_archived")
            .await
            .contains(&ann)
    );
    let deleted = confirm(&mut fixture.client, &delete, true).await;
    assert_eq!(deleted["result"]["state"], "accepted", "{deleted}");
    assert!(
        !ids_of(&mut fixture.client, "agent.list_archived")
            .await
            .contains(&ann)
    );

    let states = listed_states(&fixture.ceo).await;
    assert_eq!(state_of(&states, &archive), "accepted");
    assert_eq!(state_of(&states, &restore), "declined");
    assert_eq!(state_of(&states, &delete), "accepted");
    let entries = actions_of(&mut fixture.client, &ceo_id).await;
    assert_eq!(kind_entries(&entries, "confirmation_requested").len(), 3);
    assert_eq!(kind_entries(&entries, "confirmation_decided").len(), 3);
}

/// SC-004 and H2: a newer request replaces the open one, which then cannot
/// be accepted; a member placed into the team between request and accept
/// makes the team delete stale, and a later request needs its own accept.
#[tokio::test]
async fn a_replaced_or_moved_team_delete_is_stale_and_runs_nothing() {
    let mut fixture = fixture().await;
    let ops = fixture.ops.clone();
    let fields = json!({"team_id": ops});

    let first = opened(&fixture.ceo, "team.delete", &fields).await;
    let second = opened(&fixture.ceo, "team.delete", &fields).await;
    let replaced = confirm(&mut fixture.client, &first, true).await;
    assert_eq!(
        error_text(&replaced),
        ("conflict", "the item changed"),
        "{replaced}"
    );

    let olga_team = ok(&mut fixture.client, "hierarchy.tree", json!({})).await;
    let olga = olga_team["teams"]
        .as_array()
        .expect("teams")
        .iter()
        .find(|team| team["id"] == ops)
        .map(|team| team["lead"]["id"].as_str().expect("lead id").to_owned())
        .expect("the team");
    let newcomer = stopped(&fixture.office, &mut fixture.client, "Nia").await;
    place(&fixture.office, &newcomer, Role::Member, Some(&olga));
    let stale = confirm(&mut fixture.client, &second, true).await;
    assert_eq!(stale["result"]["state"], "stale", "{stale}");
    let tree = ok(&mut fixture.client, "hierarchy.tree", json!({})).await;
    assert!(
        tree["teams"]
            .as_array()
            .expect("teams")
            .iter()
            .any(|team| team["id"] == ops)
    );

    let states = listed_states(&fixture.ceo).await;
    assert_eq!(state_of(&states, &first), "stale");
    assert_eq!(state_of(&states, &second), "stale");
}

/// SC-010 and SC-009: a grant item shows the redacted values and the mark,
/// carries no secret value, and grants once accepted; a revoke runs at once.
#[tokio::test]
async fn a_grant_waits_for_the_accept_and_a_revoke_runs_at_once() {
    let mut fixture = fixture().await;
    let ben = fixture.ben.clone();
    let saved = save(&mut fixture.client, "DEPLOY_KEY", SECRET_VALUE).await;
    assert_eq!(saved["ok"], true, "{saved}");

    let item_id = opened(
        &fixture.ceo,
        "secret.grant",
        &json!({"name": "DEPLOY_KEY", "agent_id": ben}),
    )
    .await;
    let items = confirmations(&mut fixture.client).await;
    assert_eq!(items[0]["secret_name"], "DEPLOY_KEY");
    assert_eq!(items[0]["command_mark"], "none");
    assert_eq!(items[0]["shown_command"], "ben");
    assert!(!items[0].to_string().contains(SECRET_VALUE));
    assert!(!items[0].to_string().contains("target_fingerprint"));
    let notices = ok(&mut fixture.client, "notification.list", json!({})).await;
    assert!(!notices.to_string().contains(SECRET_VALUE));
    let grants = ok(&mut fixture.client, "secret.list", json!({})).await;
    assert_eq!(grants["secrets"][0]["grants"], json!([]));

    let accepted = confirm(&mut fixture.client, &item_id, true).await;
    assert_eq!(accepted["result"]["state"], "accepted", "{accepted}");
    let grants = ok(&mut fixture.client, "secret.list", json!({})).await;
    assert_eq!(grants["secrets"][0]["grants"][0]["agent_id"], ben);

    let revoked = call(
        &fixture.ceo,
        "secret.revoke",
        &json!({"name": "DEPLOY_KEY", "agent_id": ben}),
    )
    .await;
    assert_eq!(revoked["ok"], true, "{revoked}");
    let grants = ok(&mut fixture.client, "secret.list", json!({})).await;
    assert_eq!(grants["secrets"][0]["grants"], json!([]));
}

/// B1: a kept change of the target's command while a grant item is open
/// makes the item stale, and the accept grants nothing.
#[tokio::test]
async fn a_command_change_of_the_target_makes_an_open_grant_stale() {
    let mut fixture = fixture().await;
    let ben = fixture.ben.clone();
    save(&mut fixture.client, "DEPLOY_KEY", SECRET_VALUE).await;
    let item_id = opened(
        &fixture.ceo,
        "secret.grant",
        &json!({"name": "DEPLOY_KEY", "agent_id": ben}),
    )
    .await;
    let changed = call(
        &fixture.ceo,
        "agent.update",
        &json!({"agent_id": ben, "command": "ben --fast"}),
    )
    .await;
    assert_eq!(changed["ok"], true, "{changed}");
    let late = confirm(&mut fixture.client, &item_id, true).await;
    assert_eq!(error_text(&late).0, "conflict", "{late}");
    assert_eq!(
        state_of(&listed_states(&fixture.ceo).await, &item_id),
        "stale"
    );
    let grants = ok(&mut fixture.client, "secret.list", json!({})).await;
    assert_eq!(grants["secrets"][0]["grants"], json!([]));
}

/// FR-005, FR-008, DV-1: a lead may not delete a team, nobody archives a
/// project or a team, an agent may not decide an item, and the eleventh open
/// item of one asker is refused.
#[tokio::test]
async fn the_rules_refuse_with_the_reason_and_the_eleventh_item_is_refused() {
    let mut fixture = fixture().await;
    let ops = fixture.ops.clone();
    let lead_id = fixture.lead_id.clone();

    let lead_delete = call(&fixture.lead, "team.delete", &json!({"team_id": ops})).await;
    let (code, message) = error_text(&lead_delete);
    assert_eq!(code, "refused", "{lead_delete}");
    assert!(message.contains("team lead"), "{lead_delete}");
    let place_archive = call(&fixture.ceo, "team.archive", &json!({"team_id": ops})).await;
    assert_eq!(
        error_text(&place_archive).1,
        "a project or a team has no archive; ask to archive the team's lead"
    );
    let item_id = opened(&fixture.ceo, "team.delete", &json!({"team_id": ops})).await;
    let agent_confirm = call(
        &fixture.lead,
        "needs_you.confirm",
        &json!({"item_id": item_id, "accept": true}),
    )
    .await;
    assert_eq!(error_text(&agent_confirm).0, "refused", "{agent_confirm}");
    let refusals = kind_entries(&actions_of(&mut fixture.client, &lead_id).await, "refused").len();
    assert!(refusals >= 2, "{refusals}");

    for index in 1..MAX_OPEN_ITEMS {
        let folder = format!("{}/p{index}", fixture.office.work_path());
        std::fs::create_dir_all(&folder).expect("folder");
        let project = ok(
            &mut fixture.client,
            "project.create",
            json!({"name": format!("P{index}"), "folder": folder}),
        )
        .await;
        opened(
            &fixture.ceo,
            "project.delete",
            &json!({"project_id": project["id"]}),
        )
        .await;
    }
    let folder = format!("{}/last", fixture.office.work_path());
    std::fs::create_dir_all(&folder).expect("folder");
    let project = ok(
        &mut fixture.client,
        "project.create",
        json!({"name": "Last", "folder": folder}),
    )
    .await;
    let eleventh = call(
        &fixture.ceo,
        "project.delete",
        &json!({"project_id": project["id"]}),
    )
    .await;
    assert_eq!(
        error_text(&eleventh).1,
        "10 requests wait for the person; wait until the person answers one"
    );
    assert_eq!(
        confirmations(&mut fixture.client).await.len(),
        MAX_OPEN_ITEMS
    );
}

/// The three items of the open requests below, each asked by the CEO: a
/// restore and a permanent delete of the archived `ann`, and a project delete.
async fn archived_target_items(fixture: &mut Fixture, ann: &str, round: &str) -> [String; 3] {
    let folder = format!("{}/{round}", fixture.office.work_path());
    std::fs::create_dir_all(&folder).expect("folder");
    let project = ok(
        &mut fixture.client,
        "project.create",
        json!({"name": round, "folder": folder}),
    )
    .await;
    [
        opened(&fixture.ceo, "agent.restore", &json!({"agent_id": ann})).await,
        opened(&fixture.ceo, "agent.delete", &json!({"agent_id": ann})).await,
        opened(
            &fixture.ceo,
            "project.delete",
            &json!({"project_id": project["id"]}),
        )
        .await,
    ]
}

/// Accepts each item while a hold is set and expects it refused with the
/// hold's reason.
async fn accepted_while_held(fixture: &mut Fixture, items: &[String; 3], reason: &str) {
    for item in items {
        let answer = confirm(&mut fixture.client, item, true).await;
        assert_eq!(answer["result"]["state"], "refused", "{answer}");
        assert_eq!(answer["result"]["reason"], reason, "{answer}");
    }
}

/// FR-005: an office hold or a hold of the asker set after the request
/// refuses the accept of a restore, a permanent delete, and a project delete,
/// which have no active agent target of their own.
#[tokio::test]
async fn a_hold_set_after_the_request_refuses_the_accept_of_an_archived_target() {
    let mut fixture = fixture().await;
    let ann = fixture.ann.clone();
    let ceo_id = fixture.ceo_id.clone();
    let archive = opened(&fixture.ceo, "agent.archive", &json!({"agent_id": ann})).await;
    let accepted = confirm(&mut fixture.client, &archive, true).await;
    assert_eq!(accepted["result"]["state"], "accepted", "{accepted}");

    let items = archived_target_items(&mut fixture, &ann, "office").await;
    ok(&mut fixture.client, "hold.set", json!({})).await;
    accepted_while_held(&mut fixture, &items, "the office is on hold").await;
    ok(&mut fixture.client, "hold.release", json!({})).await;

    let items = archived_target_items(&mut fixture, &ann, "asker").await;
    ok(&mut fixture.client, "hold.set", json!({"agent_id": ceo_id})).await;
    accepted_while_held(&mut fixture, &items, "the agent ceo is on hold").await;

    assert!(
        ids_of(&mut fixture.client, "agent.list_archived")
            .await
            .contains(&ann)
    );
}

/// A stopped member `name` in the team of `lead`.
async fn member_under(fixture: &mut Fixture, name: &str, lead: &str) -> String {
    let member = stopped(&fixture.office, &mut fixture.client, name).await;
    place(&fixture.office, &member, Role::Member, Some(lead));
    member
}

/// The asker's view of one item, with its state and reason.
async fn listed_item(caller: &Caller, item_id: &str) -> Value {
    let answer = call(caller, "confirmation.list", &json!({})).await;
    answer["result"]["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|item| item["item_id"] == item_id)
        .expect("the item is listed")
        .clone()
}

/// The open confirmation item `item_id` as the person's Needs you shows it.
async fn open_item(client: &mut Client, item_id: &str) -> Value {
    confirmations(client)
        .await
        .into_iter()
        .find(|item| item["item_id"] == item_id)
        .expect("the item is open")
}

/// B1: a permanent delete of an archived lead that has an archived set below
/// it shows that set at the request and runs after the accept.
#[tokio::test]
async fn a_permanent_delete_of_an_archived_lead_runs_with_the_set_below_it() {
    let mut fixture = fixture().await;
    let olga = fixture.olga.clone();
    let mia = member_under(&mut fixture, "Mia", &olga).await;
    let archive = opened(&fixture.ceo, "agent.archive", &json!({"agent_id": olga})).await;
    let archived = confirm(&mut fixture.client, &archive, true).await;
    assert_eq!(archived["result"]["state"], "accepted", "{archived}");

    let delete = opened(&fixture.ceo, "agent.delete", &json!({"agent_id": olga})).await;

    assert_eq!(
        open_item(&mut fixture.client, &delete).await["expected_agent_ids"],
        json!([mia])
    );
    let deleted = confirm(&mut fixture.client, &delete, true).await;
    assert_eq!(deleted["result"]["state"], "accepted", "{deleted}");
    assert_eq!(
        ids_of(&mut fixture.client, "agent.list_archived")
            .await
            .len(),
        0
    );
}

/// SC-011: a restore of an archived agent changes nothing before the accept
/// and brings the agent back after it.
#[tokio::test]
async fn a_restore_runs_the_shown_action_after_the_accept() {
    let mut fixture = fixture().await;
    let ann = fixture.ann.clone();
    let archive = opened(&fixture.ceo, "agent.archive", &json!({"agent_id": ann})).await;
    confirm(&mut fixture.client, &archive, true).await;
    let restore = opened(&fixture.ceo, "agent.restore", &json!({"agent_id": ann})).await;
    assert!(
        ids_of(&mut fixture.client, "agent.list_archived")
            .await
            .contains(&ann)
    );

    let accepted = confirm(&mut fixture.client, &restore, true).await;

    assert_eq!(accepted["result"]["state"], "accepted", "{accepted}");
    assert!(
        ids_of(&mut fixture.client, "agent.list")
            .await
            .contains(&ann)
    );
    assert!(
        !ids_of(&mut fixture.client, "agent.list_archived")
            .await
            .contains(&ann)
    );
}

/// SC-004: a team delete and a project delete run after the accept.
#[tokio::test]
async fn a_team_delete_and_a_project_delete_run_after_the_accept() {
    let mut fixture = fixture().await;
    let ops = fixture.ops.clone();
    let team = opened(&fixture.ceo, "team.delete", &json!({"team_id": ops})).await;
    let folder = format!("{}/doomed", fixture.office.work_path());
    std::fs::create_dir_all(&folder).expect("folder");
    let project = ok(
        &mut fixture.client,
        "project.create",
        json!({"name": "Doomed", "folder": folder}),
    )
    .await;
    let project_id = project["id"].clone();
    let doomed = opened(
        &fixture.ceo,
        "project.delete",
        &json!({"project_id": project_id}),
    )
    .await;

    let team_answer = confirm(&mut fixture.client, &team, true).await;
    let project_answer = confirm(&mut fixture.client, &doomed, true).await;

    assert_eq!(team_answer["result"]["state"], "accepted", "{team_answer}");
    assert_eq!(
        project_answer["result"]["state"], "accepted",
        "{project_answer}"
    );
    let tree = ok(&mut fixture.client, "hierarchy.tree", json!({})).await;
    assert!(
        !tree["teams"]
            .as_array()
            .expect("teams")
            .iter()
            .any(|entry| entry["id"] == ops)
    );
    let projects = ok(&mut fixture.client, "project.list", json!({})).await;
    assert!(
        !projects
            .as_array()
            .expect("projects")
            .iter()
            .any(|entry| entry["id"] == project_id)
    );
}

/// SC-004: an agent added below the archive target before the accept makes
/// the item stale and nothing changes.
#[tokio::test]
async fn an_agent_added_below_the_archive_target_makes_the_item_stale() {
    let mut fixture = fixture().await;
    let olga = fixture.olga.clone();
    let item_id = opened(&fixture.ceo, "agent.archive", &json!({"agent_id": olga})).await;
    member_under(&mut fixture, "Nia", &olga).await;

    let answer = confirm(&mut fixture.client, &item_id, true).await;

    assert_eq!(answer["result"]["state"], "stale", "{answer}");
    assert!(
        ids_of(&mut fixture.client, "agent.list")
            .await
            .contains(&olga)
    );
    assert_eq!(listed_item(&fixture.ceo, &item_id).await["state"], "stale");
}

/// SC-004: a refusal at the accept is told to the asker with its reason.
#[tokio::test]
async fn a_refusal_at_the_accept_is_told_to_the_asker() {
    let mut fixture = fixture().await;
    let ann = fixture.ann.clone();
    let item_id = opened(&fixture.ceo, "agent.archive", &json!({"agent_id": ann})).await;
    fixture.client.set_setting(STRUCTURE_SWITCH, "off").await;

    let answer = confirm(&mut fixture.client, &item_id, true).await;

    assert_eq!(answer["result"]["state"], "refused", "{answer}");
    assert_eq!(answer["result"]["reason"], SWITCH_OFF_REASON, "{answer}");
    fixture.client.set_setting(STRUCTURE_SWITCH, "on").await;
    let listed = listed_item(&fixture.ceo, &item_id).await;
    assert_eq!(listed["state"], "refused", "{listed}");
    assert_eq!(listed["reason"], SWITCH_OFF_REASON, "{listed}");
    assert!(
        ids_of(&mut fixture.client, "agent.list")
            .await
            .contains(&ann)
    );
}

/// SC-004: a request that follows an accepted one changes nothing until it is
/// accepted itself, for an archive, a grant, and a project delete.
#[tokio::test]
async fn a_request_after_an_accepted_one_changes_nothing_until_it_is_accepted() {
    let mut fixture = fixture().await;
    let (ann, ben, olga) = (
        fixture.ann.clone(),
        fixture.ben.clone(),
        fixture.olga.clone(),
    );

    let first = opened(&fixture.ceo, "agent.archive", &json!({"agent_id": ann})).await;
    confirm(&mut fixture.client, &first, true).await;
    let second = opened(&fixture.ceo, "agent.archive", &json!({"agent_id": ben})).await;
    assert!(
        ids_of(&mut fixture.client, "agent.list")
            .await
            .contains(&ben)
    );
    confirm(&mut fixture.client, &second, true).await;
    assert!(
        ids_of(&mut fixture.client, "agent.list_archived")
            .await
            .contains(&ben)
    );

    save(&mut fixture.client, "KEY_ONE", SECRET_VALUE).await;
    save(&mut fixture.client, "KEY_TWO", SECRET_VALUE).await;
    let grant_one = opened(
        &fixture.ceo,
        "secret.grant",
        &json!({"name": "KEY_ONE", "agent_id": olga}),
    )
    .await;
    confirm(&mut fixture.client, &grant_one, true).await;
    let grant_two = opened(
        &fixture.ceo,
        "secret.grant",
        &json!({"name": "KEY_TWO", "agent_id": olga}),
    )
    .await;
    let grants = ok(&mut fixture.client, "secret.list", json!({})).await;
    assert_eq!(grants["secrets"][1]["grants"], json!([]), "{grants}");
    confirm(&mut fixture.client, &grant_two, true).await;
    let grants = ok(&mut fixture.client, "secret.list", json!({})).await;
    assert_eq!(grants["secrets"][1]["grants"][0]["agent_id"], olga);

    let items = archived_target_items(&mut fixture, &ann, "after").await;
    let has_project = |listed: &Value| {
        listed
            .as_array()
            .expect("projects")
            .iter()
            .any(|entry| entry["name"] == "after")
    };
    let still_listed = ok(&mut fixture.client, "project.list", json!({})).await;
    assert!(has_project(&still_listed), "{still_listed}");
    confirm(&mut fixture.client, &items[2], true).await;
    let gone = ok(&mut fixture.client, "project.list", json!({})).await;
    assert!(!has_project(&gone), "{gone}");
}

/// SC-010: the grant item marks what no person approved and what an agent
/// changed, and shows no mark for a value that the person set.
#[tokio::test]
async fn a_grant_item_marks_agent_changes_and_unapproved_values() {
    let mut fixture = fixture().await;
    let (ben, lead_id) = (fixture.ben.clone(), fixture.lead_id.clone());
    save(&mut fixture.client, "DEPLOY_KEY", SECRET_VALUE).await;
    let grant = json!({"name": "DEPLOY_KEY", "agent_id": ben});

    let by_person = ok(
        &mut fixture.client,
        "agent.update",
        json!({"agent_id": ben, "command": "ben --person"}),
    )
    .await;
    assert_eq!(by_person["command"], "ben --person");
    let shown = opened(&fixture.ceo, "secret.grant", &grant).await;
    let item = open_item(&mut fixture.client, &shown).await;
    assert_eq!(item["command_mark"], "none", "{item}");

    let changed = call(
        &fixture.ceo,
        "agent.update",
        &json!({"agent_id": ben, "command": "ben --fast"}),
    )
    .await;
    assert_eq!(changed["ok"], true, "{changed}");
    let shown = opened(&fixture.ceo, "secret.grant", &grant).await;
    let item = open_item(&mut fixture.client, &shown).await;
    assert_eq!(item["command_mark"], "changed_by_agent", "{item}");
    assert!(
        item["mark_detail"]
            .as_str()
            .is_some_and(|detail| detail.starts_with("ceo")),
        "{item}"
    );

    let restored = call(
        &fixture.ceo,
        "agent.update",
        &json!({"agent_id": ben, "command": "ben --person"}),
    )
    .await;
    assert_eq!(restored["ok"], true, "{restored}");
    let shown = opened(&fixture.ceo, "secret.grant", &grant).await;
    let item = open_item(&mut fixture.client, &shown).await;
    assert_eq!(item["command_mark"], "none", "{item}");
    assert!(item["mark_detail"].is_null(), "{item}");

    let created = call(
        &fixture.ceo,
        "agent.create",
        &json!({"name": "Kit", "command": "ben",
                "working_folder": fixture.office.work_path(),
                "role": {"kind": "member", "parent_agent_id": lead_id}}),
    )
    .await;
    assert_eq!(created["ok"], true, "{created}");
    let kit = created["result"]["id"].as_str().expect("id").to_owned();
    let shown = opened(
        &fixture.ceo,
        "secret.grant",
        &json!({"name": "DEPLOY_KEY", "agent_id": kit}),
    )
    .await;
    let item = open_item(&mut fixture.client, &shown).await;
    assert_eq!(item["command_mark"], "never_approved", "{item}");
    assert_eq!(item["folder_mark"], "never_approved", "{item}");
}

/// N6: an agent that the person makes from a template carries the person's
/// approved values, so its grant item shows no mark.
#[tokio::test]
async fn a_grant_item_of_a_template_made_agent_shows_the_values_as_approved() {
    let mut fixture = fixture().await;
    let (lead_id, web) = (fixture.lead_id.clone(), fixture.web.clone());
    save(&mut fixture.client, "DEPLOY_KEY", SECRET_VALUE).await;
    let copied = ok(
        &mut fixture.client,
        "template.from_agent",
        json!({"agent_id": fixture.ann}),
    )
    .await;
    let template = ok(
        &mut fixture.client,
        "template.save",
        json!({"name": "Helper", "kind": "agent", "body": copied["body"]}),
    )
    .await;
    let made = ok(
        &mut fixture.client,
        "template.create_agent",
        json!({"template_id": template["template"]["id"],
               "place": {"parent_agent_id": lead_id, "team_id": web}}),
    )
    .await;
    let new_agent = made["agent"]["id"].as_str().expect("agent id").to_owned();

    let shown = opened(
        &fixture.ceo,
        "secret.grant",
        &json!({"name": "DEPLOY_KEY", "agent_id": new_agent}),
    )
    .await;
    let item = open_item(&mut fixture.client, &shown).await;

    assert_eq!(item["command_mark"], "none", "{item}");
    assert_eq!(item["folder_mark"], "none", "{item}");
}

/// N4: a secret that was deleted between the request and the accept makes the
/// item stale, not refused.
#[tokio::test]
async fn a_secret_deleted_before_the_accept_makes_the_grant_stale() {
    let mut fixture = fixture().await;
    let ben = fixture.ben.clone();
    save(&mut fixture.client, "DEPLOY_KEY", SECRET_VALUE).await;
    let item_id = opened(
        &fixture.ceo,
        "secret.grant",
        &json!({"name": "DEPLOY_KEY", "agent_id": ben}),
    )
    .await;
    ok(
        &mut fixture.client,
        "secret.delete",
        json!({"name": "DEPLOY_KEY"}),
    )
    .await;

    let answer = confirm(&mut fixture.client, &item_id, true).await;

    assert_eq!(answer["result"]["state"], "stale", "{answer}");
}

/// N4: a project or a team that the person deletes while its item is open
/// makes the item stale at once, and the asker hears it.
#[tokio::test]
async fn a_project_or_team_deleted_by_the_person_makes_its_open_item_stale() {
    let mut fixture = fixture().await;
    let (ops, olga) = (fixture.ops.clone(), fixture.olga.clone());
    let folder = format!("{}/gone", fixture.office.work_path());
    std::fs::create_dir_all(&folder).expect("folder");
    let project = ok(
        &mut fixture.client,
        "project.create",
        json!({"name": "Gone", "folder": folder}),
    )
    .await;
    let project_item = opened(
        &fixture.ceo,
        "project.delete",
        &json!({"project_id": project["id"]}),
    )
    .await;
    let team_item = opened(&fixture.ceo, "team.delete", &json!({"team_id": ops})).await;

    ok(
        &mut fixture.client,
        "project.delete",
        json!({"project_id": project["id"]}),
    )
    .await;
    ok(
        &mut fixture.client,
        "team.delete",
        json!({"team_id": ops, "confirm": true, "expected_agent_ids": [olga]}),
    )
    .await;

    for item_id in [project_item, team_item] {
        assert_eq!(listed_item(&fixture.ceo, &item_id).await["state"], "stale");
        let late = confirm(&mut fixture.client, &item_id, true).await;
        assert_eq!(error_text(&late).0, "conflict", "{late}");
    }
}

/// N1: an item that a crash left in `deciding` is stale after the next start,
/// so it neither stays on the screen nor runs a second time, and the asker
/// hears it once (FR-005).
#[tokio::test]
async fn an_item_left_deciding_by_a_crash_is_stale_after_the_start() {
    let fixture = fixture().await;
    let ann = fixture.ann.clone();
    let item_id = opened(&fixture.lead, "agent.archive", &json!({"agent_id": ann})).await;
    let Fixture {
        office,
        client,
        lead_id,
        ..
    } = fixture;
    drop(client);

    let office =
        Box::pin(
            office.restart_editing(Leave::ByCrash, ServerOptions::default(), |database| {
                let connection = rusqlite::Connection::open(database).expect("database");
                connection
                    .execute(
                        "UPDATE notification_confirmations SET state = 'deciding' WHERE id = ?1",
                        [&item_id],
                    )
                    .expect("deciding");
            }),
        )
        .await;

    let mut client = office.client().await;
    assert_eq!(confirmations(&mut client).await.len(), 0);
    let connection =
        rusqlite::Connection::open(office.serving.office.config.database_path()).expect("database");
    let state: String = connection
        .query_row(
            "SELECT state FROM notification_confirmations WHERE id = ?1",
            [&item_id],
            |row| row.get(0),
        )
        .expect("the item");
    assert_eq!(state, "stale");
    let waiting = ok(
        &mut client,
        "directive.waiting.list",
        json!({"agent_id": lead_id}),
    )
    .await;
    assert_eq!(
        waiting.to_string().matches(&item_id).count(),
        1,
        "{waiting}"
    );
    assert!(
        waiting.to_string().contains("may or may not have happened"),
        "the action may have run, so the asker does not just ask again: {waiting}"
    );
}

/// A project with the folder `old` beside a folder `new`, and an agent that
/// starts in it (0097).
struct MovedSite {
    project: String,
    old: String,
    new: String,
    agent: String,
}

async fn agent_in(client: &mut Client, name: &str, project: &str) -> String {
    ok(
        client,
        "agent.create",
        json!({"name": name, "command": "ann", "project_id": project}),
    )
    .await["id"]
        .as_str()
        .expect("agent id")
        .to_owned()
}

async fn site(fixture: &mut Fixture) -> MovedSite {
    let folder = |name: &str| {
        let path = format!("{}/{name}", fixture.office.work_path());
        std::fs::create_dir_all(&path).expect("folder");
        path
    };
    let (old, new) = (folder("old-site"), folder("new-site"));
    let project = ok(
        &mut fixture.client,
        "project.create",
        json!({"name": "Site", "folder": old}),
    )
    .await["id"]
        .as_str()
        .expect("project id")
        .to_owned();
    let agent = agent_in(&mut fixture.client, "Bo", &project).await;
    MovedSite {
        project,
        old,
        new,
        agent,
    }
}

impl MovedSite {
    fn request(&self) -> Value {
        json!({
            "project_id": self.project,
            "folder": self.new,
            "expected_folder": self.old,
        })
    }
}

async fn folder_of(client: &mut Client, project: &str) -> Value {
    ok(client, "project.list", json!({}))
        .await
        .as_array()
        .expect("projects")
        .iter()
        .find(|entry| entry["id"] == project)
        .expect("the project")["folder"]
        .clone()
}

/// 0097/SC-004 and SC-006: the folder that the CEO reads is the one that it
/// names; the item shows both folders and the agents, changes nothing before
/// the accept, and exactly the shown folder after it.
#[tokio::test]
async fn another_project_folder_waits_for_the_accept() {
    let mut fixture = fixture().await;
    let site = site(&mut fixture).await;
    let read = call(&fixture.ceo, "structure.read", &json!({})).await;
    let read_folder = read["result"]["projects"]
        .as_array()
        .expect("projects")
        .iter()
        .find(|entry| entry["id"] == site.project.as_str())
        .expect("the project")["folder"]
        .clone();
    let mut request = site.request();
    request["expected_folder"] = read_folder;

    let declined = opened(&fixture.ceo, "project.set_folder", &request).await;
    confirm(&mut fixture.client, &declined, false).await;
    let item_id = opened(&fixture.ceo, "project.set_folder", &request).await;
    let items = confirmations(&mut fixture.client).await;

    assert_eq!(items.len(), 1, "{items:?}");
    assert_eq!(items[0]["action"], "change_project_folder");
    assert_eq!(items[0]["target_name"], "Site");
    assert_eq!(items[0]["current_folder"], site.old.as_str());
    assert_eq!(items[0]["new_folder"], site.new.as_str());
    assert_eq!(items[0]["expected_agent_ids"], json!([site.agent]));
    assert_eq!(
        folder_of(&mut fixture.client, &site.project).await,
        site.old.as_str()
    );
    let notices = ok(&mut fixture.client, "notification.list", json!({})).await;
    assert!(!notices.to_string().contains(&site.new), "{notices}");

    let accepted = confirm(&mut fixture.client, &item_id, true).await;

    assert_eq!(accepted["result"]["state"], "accepted", "{accepted}");
    assert_eq!(
        folder_of(&mut fixture.client, &site.project).await,
        site.new.as_str()
    );
}

/// A temp that waits with its credential.
async fn running_temp(fixture: &mut Fixture) -> (String, Caller) {
    let records = fixture.office.records_path().to_owned();
    fixture.office.clis.add("tmp", &agent_body(&records, "tmp"));
    let temp = ok(
        &mut fixture.client,
        "agent.create",
        json!({
            "name": "Tmp",
            "command": "tmp",
            "temp": true,
            "objective": "Fix the build",
            "working_folder": fixture.office.work_path(),
        }),
    )
    .await;
    let id = temp["id"].as_str().expect("temp id").to_owned();
    (id, caller_of(&records, "tmp").await)
}

/// 0097/SC-004: only a CEO may ask; a team lead, a member, and a temp are
/// refused, and each refusal is recorded.
#[tokio::test]
async fn only_a_ceo_asks_for_another_project_folder() {
    let mut fixture = fixture().await;
    let site = site(&mut fixture).await;
    let lead_id = fixture.lead_id.clone();
    let (member_id, member) = running_placed(
        &fixture.office,
        &mut fixture.client,
        "member",
        (Role::Member, Some(&lead_id)),
        "",
    )
    .await;
    let (temp_id, temp) = running_temp(&mut fixture).await;

    for (id, caller) in [
        (&lead_id, &fixture.lead),
        (&member_id, &member),
        (&temp_id, &temp),
    ] {
        let answer = call(caller, "project.set_folder", &site.request()).await;
        assert_eq!(error_text(&answer).0, "refused", "{answer}");
        let recorded = kind_entries(&actions_of(&mut fixture.client, id).await, "refused").len();
        assert_eq!(recorded, 1, "{answer}");
    }
    assert_eq!(confirmations(&mut fixture.client).await, [] as [Value; 0]);
}

/// 0097/D5 and D8: a folder that cannot be used, a network path, and an
/// outdated current folder make no item.
#[tokio::test]
async fn a_project_folder_that_cannot_be_used_makes_no_item() {
    let mut fixture = fixture().await;
    let site = site(&mut fixture).await;

    for (field, value, code, reason) in [
        ("folder", "site", "invalid", "absolute"),
        ("folder", "/missing-0097", "invalid", "does not exist"),
        ("folder", r"\\host\share", "refused", "another machine"),
        ("folder", "//host/share", "refused", "another machine"),
        ("folder", site.old.as_str(), "invalid", "already"),
        ("expected_folder", "/older", "refused", site.old.as_str()),
        (
            "project_id",
            "00000000-0000-4000-8000-000000000001",
            "not_found",
            "does not exist",
        ),
    ] {
        let mut request = site.request();
        request[field] = json!(value);
        let answer = call(&fixture.ceo, "project.set_folder", &request).await;
        let (got, message) = error_text(&answer);
        assert_eq!(got, code, "{value}: {answer}");
        assert!(message.contains(reason), "{value}: {answer}");
    }
    assert_eq!(confirmations(&mut fixture.client).await, [] as [Value; 0]);
}

/// 0097/US2: an agent that joins the folder, another folder, and a deleted
/// project between the request and the accept make the item stale.
#[tokio::test]
async fn a_project_that_changed_makes_its_folder_item_stale() {
    let mut fixture = fixture().await;
    let site = site(&mut fixture).await;

    let joined = opened(&fixture.ceo, "project.set_folder", &site.request()).await;
    let late = agent_in(&mut fixture.client, "Late", &site.project).await;
    let after_join = confirm(&mut fixture.client, &joined, true).await;
    assert_eq!(after_join["result"]["state"], "stale", "{after_join}");
    assert_eq!(
        folder_of(&mut fixture.client, &site.project).await,
        site.old.as_str()
    );

    let moved = opened(&fixture.ceo, "project.set_folder", &site.request()).await;
    let elsewhere = format!("{}/elsewhere", fixture.office.work_path());
    std::fs::create_dir_all(&elsewhere).expect("folder");
    ok(
        &mut fixture.client,
        "project.set_folder",
        json!({"project_id": site.project, "folder": elsewhere, "expected_folder": site.old}),
    )
    .await;
    let after_move = confirm(&mut fixture.client, &moved, true).await;
    assert_eq!(after_move["result"]["state"], "stale", "{after_move}");
    assert_eq!(
        folder_of(&mut fixture.client, &site.project).await,
        elsewhere.as_str()
    );

    let mut request = site.request();
    request["expected_folder"] = json!(elsewhere);
    let deleted = opened(&fixture.ceo, "project.set_folder", &request).await;
    for agent in [&site.agent, &late] {
        ok(&mut fixture.client, "agent.archive", archive_of(agent)).await;
        ok(
            &mut fixture.client,
            "agent.delete",
            json!({"agent_id": agent}),
        )
        .await;
    }
    ok(
        &mut fixture.client,
        "project.delete",
        json!({"project_id": site.project}),
    )
    .await;
    let after_delete = confirm(&mut fixture.client, &deleted, true).await;
    assert_eq!(
        after_delete["error"]["message"], "the item is gone",
        "{after_delete}"
    );
}

fn archive_of(agent: &str) -> Value {
    json!({
        "agent_id": agent,
        "expected_agent_ids": [agent],
        "expected_temp_ids": [],
        "expected_team_ids": [],
    })
}

const PLAN: &str = "# The old table goes\n";

fn write_plan(fixture: &Fixture) {
    std::fs::write(
        std::path::Path::new(fixture.office.work_path()).join("plan.md"),
        PLAN,
    )
    .expect("file of the agent");
}

fn kept_copies(fixture: &Fixture) -> usize {
    std::fs::read_dir(fixture.office.serving.office.config.documents_folder_path())
        .expect("documents folder")
        .count()
}

/// The detail of the only record entry of `kind`.
async fn detail_of(client: &mut Client, agent_id: &str, kind: &str) -> String {
    let entries = actions_of(client, agent_id).await;
    let found = kind_entries(&entries, kind);
    assert_eq!(found.len(), 1, "{found:?}");
    found[0]["detail"].as_str().expect("detail").to_owned()
}

#[tokio::test]
async fn a_request_shows_its_document_and_records_the_copy_that_the_person_saw() {
    let mut fixture = fixture().await;
    write_plan(&fixture);
    let request = json!({"agent_id": fixture.ann, "document": "plan.md",
        "expected_agent_ids": [fixture.ann], "expected_temp_ids": [], "expected_team_ids": []});

    let answer = call(&fixture.ceo, "agent.archive", &request).await;

    assert_eq!(answer["result"]["document"]["name"], "plan.md", "{answer}");
    let item = confirmations(&mut fixture.client).await.remove(0);
    let read = json!({"document_id": item["document"]["id"], "offset": 0});
    let shown = ok(&mut fixture.client, "needs_you.document.read", read.clone()).await;
    assert_eq!(shown["size"], PLAN.len(), "{shown}");
    let refused = call(&fixture.ceo, "needs_you.document.read", &read).await;
    assert_eq!(refused["ok"], false, "{refused}");
    let requested = detail_of(
        &mut fixture.client,
        &fixture.ceo_id,
        "confirmation_requested",
    )
    .await;
    let office_part = format!("[document plan.md, {} bytes, ", PLAN.len());
    assert!(requested.starts_with(&office_part), "{requested}");

    let item_id = answer["result"]["item_id"].as_str().expect("item id");
    let accepted = confirm(&mut fixture.client, item_id, true).await;

    assert_eq!(accepted["result"]["state"], "accepted", "{accepted}");
    let decided = detail_of(&mut fixture.client, &fixture.ceo_id, "confirmation_decided").await;
    let fingerprint = shown["fingerprint"].as_str().expect("fingerprint");
    assert!(
        decided.starts_with(&format!("[document {fingerprint}] accepted:")),
        "{decided}"
    );
    assert_eq!(kept_copies(&fixture), 0);
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_refused_document_or_a_choice_makes_no_item_and_a_newer_request_replaces_the_copy() {
    let mut fixture = fixture().await;
    write_plan(&fixture);
    let olga = fixture.olga.clone();
    let grant = |extra: Value| {
        let mut fields = json!({"name": "DEPLOY_KEY", "agent_id": olga});
        fields
            .as_object_mut()
            .expect("fields")
            .extend(extra.as_object().expect("fields").clone());
        fields
    };
    save(&mut fixture.client, "DEPLOY_KEY", SECRET_VALUE).await;
    for (extra, text) in [
        (
            json!({"choices": ["yes"]}),
            "a document and choices go only with a report for the person",
        ),
        (
            json!({"document": "plan.txt"}),
            "document is the path of one .md or .html file",
        ),
        (
            json!({"document": "missing.md"}),
            "the document is not a file in your folder",
        ),
    ] {
        let refused = call(&fixture.ceo, "secret.grant", &grant(extra)).await;
        assert_eq!(refused["error"]["message"], text, "{refused}");
    }
    assert_eq!(
        confirmations(&mut fixture.client).await,
        Vec::<Value>::new()
    );
    assert_eq!(kept_copies(&fixture), 0);

    let first = opened(
        &fixture.ceo,
        "secret.grant",
        &grant(json!({"document": "plan.md"})),
    )
    .await;
    opened(
        &fixture.ceo,
        "secret.grant",
        &grant(json!({"document": "plan.md"})),
    )
    .await;

    assert_eq!(kept_copies(&fixture), 1);
    let stale = confirm(&mut fixture.client, &first, true).await;
    assert_eq!(error_text(&stale), ("conflict", "the item changed"));
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_request_over_the_cap_reads_no_document() {
    let mut fixture = fixture().await;
    write_plan(&fixture);
    save(&mut fixture.client, "DEPLOY_KEY", SECRET_VALUE).await;
    for index in 0..MAX_OPEN_ITEMS {
        let name = format!("KEY_{index}");
        save(&mut fixture.client, &name, SECRET_VALUE).await;
        let grant = json!({"name": name, "agent_id": fixture.olga});
        opened(&fixture.ceo, "secret.grant", &grant).await;
    }

    // The missing file would give another reason if the office read it.
    for document in ["plan.md", "missing.md"] {
        let grant = json!({"name": "DEPLOY_KEY", "agent_id": fixture.olga, "document": document});
        let refused = call(&fixture.ceo, "secret.grant", &grant).await;
        assert_eq!(
            error_text(&refused).1,
            "10 requests wait for the person; wait until the person answers one"
        );
    }

    assert_eq!(kept_copies(&fixture), 0);
    fixture.office.serving.stop().await;
}

/// The person's decline of an archive request with a document, after `look`
/// ran on the office: the detail of its record entry.
async fn decline_recorded_after(look: impl AsyncFnOnce(&mut Fixture, &str)) -> String {
    let mut fixture = fixture().await;
    write_plan(&fixture);
    let mut request = archive_of(&fixture.ann);
    request["document"] = json!("plan.md");
    let item_id = opened(&fixture.ceo, "agent.archive", &request).await;
    let item = confirmations(&mut fixture.client).await.remove(0);
    let document_id = item["document"]["id"].as_str().expect("document id");

    look(&mut fixture, document_id).await;
    confirm(&mut fixture.client, &item_id, false).await;

    let decided = detail_of(&mut fixture.client, &fixture.ceo_id, "confirmation_decided").await;
    fixture.office.serving.stop().await;
    decided
}

#[tokio::test]
async fn a_decision_names_no_copy_that_the_person_did_not_load() {
    let not_opened = Box::pin(decline_recorded_after(async |_, _| {})).await;
    let missing = Box::pin(decline_recorded_after(async |fixture, document_id| {
        let folder = fixture.office.serving.office.config.documents_folder_path();
        std::fs::remove_file(folder.join(document_id)).expect("remove the copy");
        let read = json!({"document_id": document_id, "offset": 0});
        let answer = fixture.client.ask("needs_you.document.read", read).await;
        assert_eq!(error_text(&answer).1, "the document is missing");
    }))
    .await;

    assert!(
        not_opened.starts_with("[document not opened] declined:"),
        "{not_opened}"
    );
    assert!(
        missing.starts_with("[document missing] declined:"),
        "{missing}"
    );
}

#[tokio::test]
async fn an_own_change_takes_a_document() {
    let mut fixture = fixture().await;
    write_plan(&fixture);

    let answer = call(
        &fixture.ceo,
        "agent.update",
        &json!({"agent_id": fixture.ceo_id, "command": "ceo --quiet", "document": "plan.md"}),
    )
    .await;

    assert_eq!(answer["result"]["document"]["name"], "plan.md", "{answer}");
    let item = confirmations(&mut fixture.client).await.remove(0);
    assert_eq!(item["document"]["name"], "plan.md", "{item}");
    fixture.office.serving.stop().await;
}
