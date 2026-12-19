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
use serde_json::{Value, json};
use support::archive_office::{ok, place, running_placed};
use support::office_client::{Client, Office, error_text};
use support::secret_agents::{Caller, actions_of, call, kind_entries, running_agent, save};

const SECRET_VALUE: &str = "s3cr3t-value-0074";
const MAX_OPEN_ITEMS: usize = 10;

/// A CEO over the team `Web` (running lead `Lead`, stopped members `Ann` and
/// `Ben`) and the team `Ops` (stopped lead `Olga`).
struct Fixture {
    office: Office,
    client: Client,
    ceo_id: String,
    ceo: Caller,
    lead_id: String,
    lead: Caller,
    ops: String,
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
    team_led_by(&mut client, "Web", &lead_id).await;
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
        ops,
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
    assert_eq!(error_text(&replaced).0, "conflict", "{replaced}");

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
