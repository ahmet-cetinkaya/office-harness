// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The archive at protocol level (0044): an archive and a restore of a team
//! with their records, events, and kept holds; the snapshot lists; and the
//! permanent delete that only an archived agent reaches.

mod support;

use office_harnessd::bootstrap::LoginSetup;
use serde_json::json;
use support::archive_office::{
    AGENTS_PER_TEAM, MEMBERS_PER_TEAM, TEAM_NAME, actions_named, create_ceo, ids_of, next_of,
    office_with_team, ok, restore,
};
use support::office_client::{Client, Office};
use support::running_office::serve_again;
use support::wire_client::WireClient;

#[tokio::test]
async fn an_archive_records_one_entry_per_agent_and_names_the_hold_each_one_kept() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let mut watcher = office.client().await;
    let (ceo, team_agents, team) = office_with_team(&mut client, &office).await;
    ok(&mut client, "hold.set", json!({"agent_id": ceo})).await;

    let archived = client.archive(&team_agents[0]).await;

    assert_eq!(archived["ok"], true, "{archived}");
    let result = &archived["result"];
    assert_eq!(
        result["archived"].as_array().expect("ids").len(),
        AGENTS_PER_TEAM
    );
    assert_eq!(result["teams"], json!([team]));
    assert_eq!(
        result["kept_holds"].as_array().expect("kept").len(),
        AGENTS_PER_TEAM,
        "each agent under the held CEO keeps a hold of its own"
    );
    for agent_id in &team_agents {
        let entries = actions_named(&mut client, agent_id, "archive").await;
        assert_eq!(entries.len(), 1, "{agent_id}");
        assert_eq!(entries[0]["actor"], "user");
        let detail = entries[0]["detail"].as_str().expect("detail");
        assert!(detail.starts_with("set: 3 agents"), "{detail}");
        assert!(detail.contains("hold kept: "), "{detail}");
        assert!(detail.contains("kept on an archive"), "{detail}");
    }
    let lead_detail = actions_named(&mut client, &team_agents[0], "archive").await[0]["detail"]
        .as_str()
        .expect("detail")
        .to_owned();
    assert!(
        lead_detail.contains(&format!("team: {TEAM_NAME}")),
        "{lead_detail}"
    );

    let event = next_of(&mut watcher, "agent.archived").await;
    assert_eq!(
        event["agent_ids"].as_array().expect("ids").len(),
        AGENTS_PER_TEAM
    );
    let objects = event["archived_agents"].as_array().expect("objects");
    assert_eq!(objects.len(), AGENTS_PER_TEAM);
    assert!(objects.iter().all(|agent| agent["status"] == "stopped"));
    // The kept holds are in the record, not in the panel (0044/FR-002).
    let held = next_of(&mut watcher, "hold.changed").await;
    let held_agents = held["agents"].as_array().expect("agent holds");
    for agent_id in &team_agents {
        assert!(
            !held_agents
                .iter()
                .any(|hold| hold["agent_id"] == json!(agent_id)),
            "{held}"
        );
    }
    office.serving.stop().await;
}

#[tokio::test]
async fn a_restore_records_one_entry_per_agent_keeps_the_hold_and_tells_every_window() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let mut watcher = office.client().await;
    let (ceo, team_agents, team) = office_with_team(&mut client, &office).await;
    ok(&mut client, "hold.set", json!({"agent_id": ceo})).await;
    let archived = client.archive(&team_agents[0]).await;
    assert_eq!(archived["ok"], true, "{archived}");

    let restored = restore(&mut client, &team_agents[0]).await;

    assert_eq!(restored["ok"], true, "{restored}");
    assert_eq!(restored["result"]["team_id"], json!(team));
    let places = restored["result"]["restored"].as_array().expect("places");
    assert_eq!(places.len(), AGENTS_PER_TEAM);
    assert_eq!(places[0]["role"], "lead");
    assert_eq!(places[0]["parent_id"], json!(ceo));
    assert!(places.iter().all(|place| place["reason"].is_null()));
    for agent_id in &team_agents {
        let entries = actions_named(&mut client, agent_id, "restore").await;
        assert_eq!(entries.len(), 1, "{agent_id}");
        assert_eq!(entries[0]["actor"], "user");
        assert!(
            entries[0]["detail"]
                .as_str()
                .expect("detail")
                .starts_with("place: "),
            "{entries:?}"
        );
    }
    let held = ok(&mut client, "hold.list", json!({})).await;
    let held_ids: Vec<&str> = held["agents"]
        .as_array()
        .expect("held")
        .iter()
        .filter_map(|hold| hold["agent_id"].as_str())
        .collect();
    for agent_id in &team_agents {
        assert!(held_ids.contains(&agent_id.as_str()), "{held}");
    }
    let event = next_of(&mut watcher, "agent.restored").await;
    assert_eq!(
        event["agents"].as_array().expect("agents").len(),
        AGENTS_PER_TEAM
    );
    assert!(
        event["agents"]
            .as_array()
            .expect("agents")
            .iter()
            .all(|agent| agent["status"] == "stopped")
    );
    let tree = next_of(&mut watcher, "hierarchy.changed").await;
    assert!(
        ["agent.archived", "agent.restored"].contains(&tree["cause"].as_str().expect("cause")),
        "{tree}"
    );
    office.serving.stop().await;
}

#[tokio::test]
async fn the_snapshot_lists_an_archived_agent_only_as_archived_and_keeps_it_over_a_restart() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (_ceo, team_agents, _team) = office_with_team(&mut client, &office).await;
    let archived = client.archive(&team_agents[0]).await;
    assert_eq!(archived["ok"], true, "{archived}");

    let Office { serving, .. } = office;
    let serving = serve_again(serving.stop().await, LoginSetup::detect()).await;
    let mut client = Client::new(
        WireClient::authenticate_ok(serving.office.port, &serving.office.token()).await,
    );

    let active = ids_of(&mut client, "agent.list").await;
    assert_eq!(active.len(), 1, "only the CEO stays active: {active:?}");
    let listed = ok(&mut client, "agent.list_archived", json!({})).await;
    let archived_agents = listed.as_array().expect("archived agents");
    assert_eq!(archived_agents.len(), AGENTS_PER_TEAM);
    for agent in archived_agents {
        assert_eq!(agent["status"], "stopped", "{agent}");
        assert_eq!(agent["archive"]["by"], "user", "{agent}");
        assert!(agent["archive"]["set_id"].is_string(), "{agent}");
    }
    let lead = archived_agents
        .iter()
        .find(|agent| agent["id"] == json!(team_agents[0]))
        .expect("the lead");
    assert_eq!(lead["archive"]["last_place"]["role"], "lead");
    assert_eq!(lead["archive"]["last_place"]["team_name"], TEAM_NAME);
    assert_eq!(lead["archive"]["last_place"]["parent_name"], "Chief");
    let tree = ok(&mut client, "hierarchy.tree", json!({})).await;
    assert_eq!(
        tree["teams"],
        json!([]),
        "the archived team is not in the tree"
    );
    serving.stop().await;
}

#[tokio::test]
async fn a_delete_of_an_active_agent_is_refused_and_a_permanent_delete_takes_the_team_with_its_lead()
 {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (_ceo, team_agents, _team) = office_with_team(&mut client, &office).await;
    let lead = &team_agents[0];

    let refused = client.ask("agent.delete", json!({"agent_id": lead})).await;
    assert_eq!(refused["error"]["code"], "refused", "{refused}");
    assert_eq!(
        refused["error"]["fields"]["reason"], "not_archived",
        "{refused}"
    );
    assert_eq!(
        ids_of(&mut client, "agent.list").await.len(),
        1 + AGENTS_PER_TEAM
    );

    let archived = client.archive(lead).await;
    assert_eq!(archived["ok"], true, "{archived}");
    let wrong = client
        .ask(
            "agent.delete",
            json!({"agent_id": lead, "include_descendants": true, "descendant_count": 1}),
        )
        .await;
    assert_eq!(wrong["error"]["code"], "conflict", "{wrong}");
    let still = ok(&mut client, "agent.list_archived", json!({})).await;
    assert_eq!(still.as_array().expect("archived").len(), AGENTS_PER_TEAM);

    let deleted = client
        .ask(
            "agent.delete",
            json!({
                "agent_id": lead,
                "include_descendants": true,
                "descendant_count": MEMBERS_PER_TEAM,
            }),
        )
        .await;

    assert_eq!(deleted["ok"], true, "{deleted}");
    let remaining = ok(&mut client, "agent.list_archived", json!({})).await;
    assert_eq!(remaining.as_array().expect("archived").len(), 0);
    let connection =
        rusqlite::Connection::open(office.serving.office.config.database_path()).expect("database");
    let teams: i64 = connection
        .query_row("SELECT COUNT(*) FROM hierarchy_teams", [], |row| row.get(0))
        .expect("the team count");
    assert_eq!(teams, 0, "no team keeps a lead that is gone");
    let entries = actions_named(&mut client, lead, "archive").await;
    assert_eq!(entries.len(), 1, "the record of a deleted agent stays");
    office.serving.stop().await;
}

#[tokio::test]
async fn a_ceo_is_not_restored_while_another_ceo_is_active_and_an_active_agent_is_a_conflict() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (ceo, team_agents, _team) = office_with_team(&mut client, &office).await;
    let archived = client.archive(&ceo).await;
    assert_eq!(archived["ok"], true, "{archived}");
    let second = create_ceo(&mut client, &office, "Second").await;
    assert_eq!(second["ok"], true, "{second}");

    let refused = restore(&mut client, &ceo).await;

    assert_eq!(refused["error"]["code"], "refused", "{refused}");
    assert_eq!(
        refused["error"]["fields"]["reason"], "ceo_exists",
        "{refused}"
    );
    let active = second["result"]["id"].as_str().expect("id");
    let conflict = restore(&mut client, active).await;
    assert_eq!(conflict["error"]["code"], "conflict", "{conflict}");
    let member = restore(&mut client, &team_agents[1]).await;
    assert_eq!(member["ok"], true, "{member}");
    assert_eq!(
        member["result"]["restored"][0]["reason"]["code"], "lead_not_active",
        "{member}"
    );
    office.serving.stop().await;
}
