// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! Where archived agents stand when the tree changes around them (0044): a
//! new lead does not take the seat of an archived team, a new team does not
//! take an archived agent as its lead, a CEO that comes back or arrives adopts
//! the active leads that have no parent and never an archived one, and a
//! restore waits behind the status order as an archive does, so a permanent
//! delete cannot reach agents that a restore has just made active.

mod support;

use std::sync::mpsc;
use std::time::Duration;

use hierarchy_domain::Role;
use serde_json::{Value, json};
use support::archive_office::{create_ceo, ids_of, ok, restore, running_placed};
use support::office_client::{Client, Office};
use support::running_office::serve_again;
use support::secret_agents::call;

/// Long enough for a request that is not held back to answer.
const SETTLE: Duration = Duration::from_millis(500);

fn parent_of(office: &Office, agent_id: &str) -> Option<String> {
    let connection =
        rusqlite::Connection::open(office.serving.office.config.database_path()).expect("database");
    connection
        .query_row(
            "SELECT parent_agent_id FROM agent_agents WHERE id = ?1",
            [agent_id],
            |row| row.get(0),
        )
        .expect("the agent row")
}

fn lead_request(office: &Office, team_id: &str) -> Value {
    json!({"name": "Bo", "command": "claude", "working_folder": office.work_path(),
           "role": {"kind": "lead", "team_id": team_id}})
}

/// A team made with a new lead, as the person makes one. Returns the team id
/// and the lead.
async fn team_with_new_lead(client: &mut Client, office: &Office) -> (String, String) {
    let team = ok(
        client,
        "team.create",
        json!({"name": "Web", "lead": {"name": "Lea", "command": "claude",
                                      "working_folder": office.work_path()}}),
    )
    .await;
    (
        team["id"].as_str().expect("team id").to_owned(),
        team["lead_agent_id"].as_str().expect("lead").to_owned(),
    )
}

#[tokio::test]
async fn a_new_lead_for_an_archived_team_is_refused_over_both_connections_and_the_restore_still_works()
 {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (ceo_id, ceo) = running_placed(&office, &mut client, "ceo", (Role::Ceo, None), "").await;
    let (team_id, lead) = team_with_new_lead(&mut client, &office).await;
    let archived = client.archive(&lead).await;
    assert_eq!(archived["ok"], true, "{archived}");
    let request = lead_request(&office, &team_id);

    let by_the_person = client.ask("agent.create", request.clone()).await;
    let by_the_ceo = call(&ceo, "agent.create", &request).await;
    let for_no_team = client
        .ask(
            "agent.create",
            lead_request(&office, "00000000-0000-4000-8000-000000000001"),
        )
        .await;

    for answer in [&by_the_person, &by_the_ceo] {
        assert_eq!(answer["error"]["code"], "refused", "{answer}");
        assert!(
            answer["error"]["message"]
                .as_str()
                .expect("message")
                .contains("is archived"),
            "{answer}"
        );
    }
    assert_eq!(for_no_team["error"]["code"], "not_found", "{for_no_team}");
    assert_eq!(ids_of(&mut client, "agent.list").await, [ceo_id]);
    let restored = restore(&mut client, &lead).await;
    assert_eq!(restored["ok"], true, "{restored}");
    assert_eq!(restored["result"]["team_id"], json!(team_id));
    office.serving.stop().await;
}

#[tokio::test]
async fn a_new_team_with_an_archived_agent_as_its_lead_is_refused_and_the_agent_stays_archived() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "claude", None).await;
    let archived = client.archive(&agent).await;
    assert_eq!(archived["ok"], true, "{archived}");

    let refused = client
        .ask(
            "team.create",
            json!({"name": "Web", "lead_agent_id": agent}),
        )
        .await;

    assert_eq!(refused["error"]["code"], "refused", "{refused}");
    assert!(
        refused["error"]["message"]
            .as_str()
            .expect("message")
            .contains("archived"),
        "{refused}"
    );
    let tree = ok(&mut client, "hierarchy.tree", json!({})).await;
    assert_eq!(tree["teams"], json!([]), "{tree}");
    assert_eq!(ids_of(&mut client, "agent.list_archived").await, [agent]);
    office.serving.stop().await;
}

#[tokio::test]
async fn a_lead_made_while_the_only_ceo_is_archived_is_not_given_to_it_by_a_restart_but_to_the_next_ceo()
 {
    let mut office = Office::open().await;
    let mut client = office.client().await;
    let archived_ceo = create_ceo(&mut client, &office, "Chief").await["result"]["id"]
        .as_str()
        .expect("id")
        .to_owned();
    let archived = client.archive(&archived_ceo).await;
    assert_eq!(archived["ok"], true, "{archived}");
    let (_team, lead) = team_with_new_lead(&mut client, &office).await;
    assert_eq!(parent_of(&office, &lead), None);
    drop(client);

    let stopped = office.serving.stop().await;
    office.serving = serve_again(stopped, office.clis.login_setup()).await;
    let mut client = office.client().await;

    assert_eq!(parent_of(&office, &lead), None, "the repair skips it");
    let next_ceo = create_ceo(&mut client, &office, "Second").await["result"]["id"]
        .as_str()
        .expect("id")
        .to_owned();
    assert_eq!(parent_of(&office, &lead), Some(next_ceo));
    office.serving.stop().await;
}

#[tokio::test]
async fn restoring_the_ceo_gives_it_the_leads_made_while_it_was_archived() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let ceo = create_ceo(&mut client, &office, "Chief").await["result"]["id"]
        .as_str()
        .expect("id")
        .to_owned();
    let archived = client.archive(&ceo).await;
    assert_eq!(archived["ok"], true, "{archived}");
    let (_team, lead) = team_with_new_lead(&mut client, &office).await;
    assert_eq!(parent_of(&office, &lead), None);

    let restored = restore(&mut client, &ceo).await;

    assert_eq!(restored["ok"], true, "{restored}");
    assert_eq!(parent_of(&office, &lead), Some(ceo));
    office.serving.stop().await;
}

/// The restore of an archived agent waits while the status order is held, as
/// the archive does: a delete that holds the order has then finished before the
/// restore reads which agents are archived.
#[tokio::test]
async fn a_restore_waits_for_the_status_order_and_changes_nothing_until_it_is_free() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "claude", None).await;
    let archived = client.archive(&agent).await;
    assert_eq!(archived["ok"], true, "{archived}");
    let order = std::sync::Arc::clone(&office.serving.office.services.agent.status_order);
    let (held_tx, held_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let holder = std::thread::spawn(move || {
        let _turn = order
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        held_tx.send(()).expect("held");
        release_rx.recv().expect("release");
    });
    held_rx.recv().expect("the order is held");
    let request = client
        .send(
            "agent.restore",
            json!({"agent_id": agent, "expected_agent_ids": [agent], "expected_team_id": null}),
        )
        .await;
    let mut watcher = office.client().await;

    tokio::time::sleep(SETTLE).await;
    let waiting = ids_of(&mut watcher, "agent.list_archived").await;
    release_tx.send(()).expect("release");
    holder.join().expect("the holder");
    let answer = client.answer_of(request).await;

    assert_eq!(
        waiting,
        std::slice::from_ref(&agent),
        "the restore has not run yet"
    );
    assert_eq!(answer["ok"], true, "{answer}");
    assert_eq!(ids_of(&mut watcher, "agent.list").await, [agent]);
    office.serving.stop().await;
}
