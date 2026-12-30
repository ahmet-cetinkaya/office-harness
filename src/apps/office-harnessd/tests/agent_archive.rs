// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The archive at protocol level (0044): an archive and a restore of a team
//! with their records, events, and kept holds; the snapshot lists; the
//! permanent delete that only an archived agent reaches; and the whole round
//! trip of an agent with everything it keeps, a failed stop, a temp that ends,
//! a sleeping agent, and a server that stops in the middle of an archive.

mod support;

use std::fs;
use std::time::{Duration, Instant};

use hierarchy_domain::Role;
use office_harnessd::bootstrap::LoginSetup;
use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use support::archive_office::{
    AGENTS_PER_TEAM, MEMBERS_PER_TEAM, TEAM_NAME, TeamCommands, actions_named, busy_until,
    create_ceo, credential_body, ids_of, next_of, office_with_team, ok, restore, running_placed,
    status_of_archived, team_under_with,
};
use support::fake_cli::FakeClis;
use support::git_repository::{Repository, clis_with_git};
use support::office_client::{Client, Office, recording_body, wait_for_records};
use support::running_office::serve_again;
use support::secret_agents::{call, caller_of, grant, save};
use support::server_process::{connect, spawn_server, wait_until_started};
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

const ARCHIVE_RUNS: usize = 10;
/// The entries that the agent of SC-001 has before it is archived.
const MIN_ENTRIES: usize = 12;
const KEPT_SECRET: &str = "DEPLOY_KEY";
const KEPT_VALUE: &str = "kept-secret-value-0044";
const CHANGED_FILE: &str = "u.txt";
const BRIEFING_GIVEN: &str = "briefing_given";
/// A CLI that runs until the office stops it.
const STAYS_RUNNING: &str = "echo ready\nsleep 300";
const LONG_STOP_GRACE_MS: &str = "30000";
const SHORT_STOP_GRACE_MS: &str = "1000";
const RESULT_WAIT: Duration = Duration::from_secs(60);
const POLL: Duration = Duration::from_millis(50);

async fn actions_of(client: &mut Client, agent_id: &str) -> Vec<Value> {
    ok(client, "agent.actions", json!({"agent_id": agent_id}))
        .await
        .as_array()
        .expect("entries")
        .clone()
}

async fn wait_for_entries(client: &mut Client, agent_id: &str, kind: &str, count: usize) {
    let deadline = Instant::now() + RESULT_WAIT;
    loop {
        let found = entries_named(&actions_of(client, agent_id).await, kind);
        if found == count {
            return;
        }
        assert!(Instant::now() < deadline, "{found} of {count} {kind}");
        tokio::time::sleep(POLL).await;
    }
}

/// Gives the agent entries of its own until it has `count`: each hold and
/// release is one entry.
async fn fill_record(client: &mut Client, agent_id: &str, count: usize) {
    while actions_of(client, agent_id).await.len() < count {
        ok(client, "hold.set", json!({"agent_id": agent_id})).await;
        ok(client, "hold.release", json!({"agent_id": agent_id})).await;
    }
}

async fn session_ids(client: &mut Client, agent_id: &str) -> Vec<String> {
    client
        .sessions(agent_id)
        .await
        .iter()
        .map(|session| session["id"].as_str().expect("session id").to_owned())
        .collect()
}

async fn changed_files(client: &mut Client, agent_id: &str) -> u64 {
    let statuses = ok(
        client,
        "agent.worktree_status",
        json!({"agent_ids": [agent_id]}),
    )
    .await;
    statuses[0]["changed_files"]
        .as_u64()
        .expect("changed files")
}

async fn granted_agents(client: &mut Client) -> Vec<Value> {
    let listed = ok(client, "secret.list", json!({})).await;
    listed["secrets"][0]["grants"]
        .as_array()
        .expect("grants")
        .iter()
        .map(|grant| grant["agent_id"].clone())
        .collect()
}

async fn card_assignee(client: &mut Client, card_id: &Value) -> Value {
    let cards = ok(client, "board.list", json!({})).await;
    cards["cards"]
        .as_array()
        .expect("cards")
        .iter()
        .find(|card| card["id"] == *card_id)
        .expect("the card")["assignee_id"]
        .clone()
}

fn entries_named(entries: &[Value], kind: &str) -> usize {
    entries
        .iter()
        .filter(|entry| entry["action"] == kind)
        .count()
}

/// A running agent with 2 sessions, a grant, an own worktree with a change, a
/// board link, and a full record is archived; the server restarts; the agent
/// comes back with all of it and continues its last session (SC-001).
async fn archive_and_restore_one_agent_over_a_restart() {
    let repository = Repository::create();
    let mut office = Office::open_with(clis_with_git()).await;
    office.clis.add(
        "claude",
        &recording_body(office.records_path(), STAYS_RUNNING),
    );
    let mut client = office.client().await;
    let created = ok(
        &mut client,
        "agent.create",
        json!({
            "name": "Ana",
            "command": "claude",
            "working_folder": repository.path(),
            "own_worktree": true,
        }),
    )
    .await;
    let agent = created["id"].as_str().expect("id").to_owned();
    client.start(&agent).await;
    client.wait_for_status(&agent, "waiting_for_input").await;
    ok(&mut client, "agent.stop", json!({"agent_id": agent})).await;
    client.start(&agent).await;
    client.wait_for_status(&agent, "waiting_for_input").await;
    fs::write(
        created["worktree"]["folder"]
            .as_str()
            .map(std::path::Path::new)
            .expect("worktree folder")
            .join(CHANGED_FILE),
        "u\n",
    )
    .expect("a change");
    let saved = save(&mut client, KEPT_SECRET, KEPT_VALUE).await;
    assert_eq!(saved["ok"], true, "{saved}");
    let granted = grant(&mut client, KEPT_SECRET, &agent).await;
    assert_eq!(granted["ok"], true, "{granted}");
    let card = ok(
        &mut client,
        "board.create",
        json!({"title": "ship", "note": "", "status": "todo", "request_key": "link",
               "assignee_id": agent}),
    )
    .await["card"]["id"]
        .clone();
    fill_record(&mut client, &agent, MIN_ENTRIES).await;
    let sessions = session_ids(&mut client, &agent).await;
    let record = actions_of(&mut client, &agent).await;
    assert_eq!(sessions.len(), 2);
    assert_eq!(changed_files(&mut client, &agent).await, 1);

    let archived = client.archive(&agent).await;
    assert_eq!(archived["ok"], true, "{archived}");
    // Each of the 2 starts gave the briefing once. The office records that
    // once the CLI can no longer refuse it (0106), at the latest just after
    // the run ends, and a stopped server records nothing any more.
    wait_for_entries(&mut client, &agent, BRIEFING_GIVEN, sessions.len()).await;
    let stopped = office.serving.stop().await;
    office.serving = serve_again(stopped, office.clis.login_setup()).await;
    let mut client = office.client().await;
    assert_eq!(status_of_archived(&mut client, &agent).await, "stopped");
    let restored = restore(&mut client, &agent).await;
    assert_eq!(restored["ok"], true, "{restored}");

    assert_eq!(client.status_of(&agent).await, "stopped");
    assert_eq!(session_ids(&mut client, &agent).await, sessions);
    assert_eq!(granted_agents(&mut client).await, [json!(agent)]);
    assert_eq!(changed_files(&mut client, &agent).await, 1);
    assert_eq!(card_assignee(&mut client, &card).await, json!(agent));
    let after = actions_of(&mut client, &agent).await;
    assert!(record.iter().all(|entry| after.contains(entry)));
    assert_eq!(entries_named(&after, BRIEFING_GIVEN), sessions.len());
    // The archive stops the running agent as a normal stop does, which is
    // one more entry of the record besides the archive and the restore.
    let mut added: Vec<&str> = after
        .iter()
        .filter(|entry| !record.contains(entry))
        .filter_map(|entry| entry["action"].as_str())
        .filter(|action| *action != BRIEFING_GIVEN)
        .collect();
    added.sort_unstable();
    assert_eq!(added, ["archive", "restore", "stop"]);
    let last_session = client.sessions(&agent).await[0].clone();
    assert_eq!(last_session["can_continue"], true, "{last_session}");
    let continued = client
        .ask(
            "session.continue",
            json!({"session_id": last_session["id"]}),
        )
        .await;
    assert_eq!(continued["ok"], true, "{continued}");
    let starts = wait_for_records(office.records_path(), sessions.len() + 1).await;
    assert!(
        starts
            .last()
            .expect("a start")
            .arguments
            .contains(&"--resume".to_owned()),
        "the last session continues with its own id: {starts:?}"
    );
    office.serving.stop().await;
}

#[tokio::test]
async fn ten_archives_of_a_running_agent_with_everything_it_keeps_restore_it_whole_after_a_restart()
{
    for _ in 0..ARCHIVE_RUNS {
        Box::pin(archive_and_restore_one_agent_over_a_restart()).await;
    }
}

#[tokio::test]
async fn a_lead_with_n_members_archives_n_plus_one_agents_and_its_team_only_after_the_confirm() {
    for members in [1, MEMBERS_PER_TEAM, 4] {
        let office = Office::open().await;
        let mut client = office.client().await;
        let ceo = create_ceo(&mut client, &office, "Chief").await["result"]["id"]
            .as_str()
            .expect("id")
            .to_owned();
        let commands = TeamCommands {
            lead: "claude",
            members: "claude",
        };
        let (ceo, agents, team) =
            team_under_with(&mut client, office.work_path(), ceo, &commands, members).await;
        let lead = &agents[0];
        let in_set = usize::try_from(members).expect("a small count") + 1;

        let question = client
            .ask(
                "agent.archive",
                json!({"agent_id": lead, "expected_agent_ids": [],
                       "expected_temp_ids": [], "expected_team_ids": []}),
            )
            .await;
        assert_eq!(question["error"]["code"], "conflict", "{question}");
        let named = &question["error"]["fields"];
        assert_eq!(named["agent_ids"].as_array().map(Vec::len), Some(in_set));
        assert_eq!(named["team_ids"], json!([team]));
        // The person cancels: no request follows, and nothing has changed.
        assert_eq!(ids_of(&mut client, "agent.list").await.len(), in_set + 1);
        assert_eq!(actions_named(&mut client, lead, "archive").await.len(), 0);

        let archived = client.archive(lead).await;
        assert_eq!(archived["ok"], true, "{archived}");
        assert_eq!(
            archived["result"]["archived"].as_array().map(Vec::len),
            Some(in_set)
        );
        assert_eq!(archived["result"]["teams"], json!([team]));
        assert_eq!(ids_of(&mut client, "agent.list").await, [ceo.as_str()]);
        let tree = ok(&mut client, "hierarchy.tree", json!({})).await;
        assert_eq!(tree["teams"], json!([]));

        let restored = restore(&mut client, lead).await;
        assert_eq!(restored["ok"], true, "{restored}");
        assert_eq!(
            restored["result"]["restored"].as_array().map(Vec::len),
            Some(in_set)
        );
        assert_eq!(restored["result"]["team_id"], json!(team));
        assert_eq!(ids_of(&mut client, "agent.list").await.len(), in_set + 1);
        let tree = ok(&mut client, "hierarchy.tree", json!({})).await;
        assert_eq!(tree["teams"].as_array().map(Vec::len), Some(1));
        office.serving.stop().await;
    }
}

/// Stores a value for a setting in the database, as a damaged file leaves it.
fn store_setting(office: &Office, key: &str, value: &str) {
    let connection =
        rusqlite::Connection::open(office.serving.office.config.database_path()).expect("database");
    connection
        .execute(
            "INSERT INTO agent_settings (key, value) VALUES (?1, ?2) \
             ON CONFLICT (key) DO UPDATE SET value = excluded.value",
            [key, value],
        )
        .expect("the setting");
}

#[tokio::test]
async fn a_failed_stop_archives_no_agent_and_names_the_agent_that_did_not_stop() {
    let office = Office::open().await;
    office.clis.add("worker", STAYS_RUNNING);
    let mut client = office.client().await;
    let ceo = create_ceo(&mut client, &office, "Chief").await["result"]["id"]
        .as_str()
        .expect("id")
        .to_owned();
    let commands = TeamCommands {
        lead: "worker",
        members: "worker",
    };
    let (_ceo, agents, team) = team_under_with(
        &mut client,
        office.work_path(),
        ceo,
        &commands,
        MEMBERS_PER_TEAM,
    )
    .await;
    let running = &agents[2];
    client.start(running).await;
    client.wait_for_status(running, "waiting_for_input").await;
    // The stop reads the grace from the settings, so a damaged one fails it.
    store_setting(&office, "stop_grace_ms", "soon");

    let refused = client.archive(&agents[0]).await;

    assert_eq!(refused["error"]["code"], "refused", "{refused}");
    assert_eq!(refused["error"]["fields"]["reason"], "stop_failed");
    assert_eq!(refused["error"]["fields"]["agent_ids"], json!([running]));
    assert!(
        refused["error"]["message"]
            .as_str()
            .expect("message")
            .contains("Web-member-2"),
        "the window names the agent: {refused}"
    );
    assert_eq!(
        ids_of(&mut client, "agent.list").await.len(),
        1 + AGENTS_PER_TEAM
    );
    let archived = ok(&mut client, "agent.list_archived", json!({})).await;
    assert_eq!(archived, json!([]));
    assert_eq!(client.status_of(running).await, "waiting_for_input");
    let tree = ok(&mut client, "hierarchy.tree", json!({})).await;
    assert_eq!(tree["teams"][0]["id"], json!(team));
    for agent in &agents {
        assert_eq!(actions_named(&mut client, agent, "archive").await.len(), 0);
    }

    store_setting(&office, "stop_grace_ms", SHORT_STOP_GRACE_MS);
    let archived = client.archive(&agents[0]).await;
    assert_eq!(archived["ok"], true, "{archived}");
    assert_eq!(
        archived["result"]["archived"].as_array().map(Vec::len),
        Some(AGENTS_PER_TEAM)
    );
    office.serving.stop().await;
}

/// Scenario 7 of US1. Only a lead or the CEO creates temps (a member may not
/// create agents), so the agent with the running temp is a lead without
/// members: its set is itself alone.
#[tokio::test]
async fn archiving_an_agent_with_a_running_temp_ends_the_temp_and_archives_only_that_agent() {
    let office = Office::open().await;
    office.clis.add("temp-cli", STAYS_RUNNING);
    let mut client = office.client().await;
    let (ceo, _ceo_caller) =
        running_placed(&office, &mut client, "ceo", (Role::Ceo, None), "").await;
    let (lead, lead_caller) =
        running_placed(&office, &mut client, "lead", (Role::Lead, Some(&ceo)), "").await;
    let created = call(
        &lead_caller,
        "agent.create",
        &json!({"name": "job", "command": "temp-cli", "working_folder": office.work_path(),
                "temp": true, "objective": "do the job"}),
    )
    .await;
    assert_eq!(created["ok"], true, "{created}");
    let temp = created["result"]["id"]
        .as_str()
        .expect("temp id")
        .to_owned();

    let question = client
        .ask(
            "agent.archive",
            json!({"agent_id": lead, "expected_agent_ids": [],
                   "expected_temp_ids": [], "expected_team_ids": []}),
        )
        .await;
    assert_eq!(question["error"]["fields"]["temp_ids"], json!([temp]));
    assert_eq!(question["error"]["fields"]["agent_ids"], json!([lead]));
    let archived = client.archive(&lead).await;

    assert_eq!(archived["ok"], true, "{archived}");
    assert_eq!(archived["result"]["archived"], json!([lead]));
    assert_eq!(archived["result"]["ended_temps"], json!([temp]));
    let finished = wait_for_finished_temp(&mut client).await;
    assert_eq!(finished["reason"], "stopped by the person", "{finished}");
    assert_eq!(finished["parent_name"], "lead", "{finished}");
    let listed = ok(&mut client, "temp.list", json!({})).await;
    assert_eq!(listed["temps"], json!([]));
    assert_eq!(ids_of(&mut client, "agent.list").await, [ceo]);
    office.serving.stop().await;
}

async fn wait_for_finished_temp(client: &mut Client) -> Value {
    let deadline = Instant::now() + RESULT_WAIT;
    loop {
        let listed = ok(client, "temp.list", json!({})).await;
        if let Some(entry) = listed["finished"].get(0) {
            return entry.clone();
        }
        assert!(Instant::now() < deadline, "no finished temp");
        tokio::time::sleep(POLL).await;
    }
}

#[tokio::test]
async fn an_asleep_agent_is_archived_without_a_wake_and_comes_out_stopped() {
    let office = Office::open_with_options(
        FakeClis::new(),
        ServerOptions {
            idle_sleep_tick: Duration::from_millis(50),
            idle_sleep_minute: Duration::from_millis(100),
            ..ServerOptions::default()
        },
    )
    .await;
    office.clis.add("plain-cli", "echo ready; sleep 30");
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "plain-cli", None).await;
    client.start(&agent).await;
    client.wait_for_status(&agent, "waiting_for_input").await;
    client.dismiss_needs_you(&agent).await;
    client.set_setting("idle_sleep_minutes", "5").await;
    client.wait_for_status(&agent, "asleep").await;

    let archived = client.archive(&agent).await;

    assert_eq!(archived["ok"], true, "{archived}");
    assert_eq!(status_of_archived(&mut client, &agent).await, "stopped");
    assert_eq!(actions_named(&mut client, &agent, "wake").await.len(), 0);
    assert_eq!(client.sessions(&agent).await.len(), 1, "no session started");
    assert_eq!(actions_named(&mut client, &agent, "archive").await.len(), 1);
    office.serving.stop().await;
}

/// The CLI of an agent that ignores the end request, so its stop takes the
/// whole grace.
fn stubborn_cli(records: &std::path::Path) -> String {
    credential_body(
        records,
        "lead",
        &format!("trap '' TERM INT\n{}", busy_until(records, "never")),
    )
}

#[tokio::test]
async fn a_server_that_stops_after_some_stops_and_before_the_write_leaves_everything_as_it_was() {
    let folder = tempfile::tempdir().expect("folder");
    let work = tempfile::tempdir().expect("work folder");
    let records = tempfile::tempdir().expect("records");
    let work_path = work.path().to_str().expect("utf-8 path").to_owned();
    let config = support::config_in(&folder);
    let clis = FakeClis::new();
    let _ = clis.login_setup();
    clis.add(
        "ceo-cli",
        &credential_body(records.path(), "ceo", &busy_until(records.path(), "never")),
    );
    clis.add("lead-cli", &stubborn_cli(records.path()));
    clis.add("member-cli", STAYS_RUNNING);
    let mut server = spawn_server(&config, &clis);
    wait_until_started(&config, 1).await;
    let mut client = connect(&config).await;
    client
        .set_setting("stop_grace_ms", LONG_STOP_GRACE_MS)
        .await;
    let ceo = ok(
        &mut client,
        "agent.create",
        json!({"name": "Chief", "command": "ceo-cli", "working_folder": work_path,
               "role": {"kind": "ceo"}}),
    )
    .await["id"]
        .as_str()
        .expect("id")
        .to_owned();
    let commands = TeamCommands {
        lead: "lead-cli",
        members: "member-cli",
    };
    let (_ceo, agents, _team) = team_under_with(
        &mut client,
        &work_path,
        ceo.clone(),
        &commands,
        MEMBERS_PER_TEAM,
    )
    .await;
    for agent in std::iter::once(&ceo).chain(&agents) {
        client.start(agent).await;
    }
    let ceo_caller = caller_of(records.path(), "ceo").await;
    let lead_caller = caller_of(records.path(), "lead").await;
    client.wait_for_status(&ceo, "working").await;
    client.wait_for_status(&agents[0], "working").await;
    let directive = call(
        &ceo_caller,
        "directive.send",
        &json!({"target_agent_id": agents[0], "text": "check the build"}),
    )
    .await;
    assert_eq!(directive["result"]["delivery"], "waiting", "{directive}");
    let report = call(
        &lead_caller,
        "report.send",
        &json!({"kind": "info", "text": "half done"}),
    )
    .await;
    assert_eq!(report["result"]["delivery"], "waiting", "{report}");
    ok(&mut client, "hold.set", json!({"agent_id": ceo})).await;
    let holds_before = ok(&mut client, "hold.list", json!({})).await;

    client.begin_archive(&agents[0]).await;
    let mut watcher = connect(&config).await;
    for member in &agents[1..] {
        watcher.wait_for_status(member, "stopped").await;
    }
    assert_eq!(
        watcher.status_of(&agents[0]).await,
        "working",
        "the lead has not stopped yet"
    );
    server.0.kill().expect("kill the server");
    server.0.wait().expect("reap the server");
    drop(client);
    drop(watcher);

    let _server = spawn_server(&config, &clis);
    wait_until_started(&config, 2).await;
    let mut client = connect(&config).await;
    assert_eq!(
        ids_of(&mut client, "agent.list").await.len(),
        1 + AGENTS_PER_TEAM
    );
    assert_eq!(
        ok(&mut client, "agent.list_archived", json!({})).await,
        json!([])
    );
    for member in &agents[1..] {
        assert_eq!(client.status_of(member).await, "stopped");
    }
    assert_eq!(ok(&mut client, "hold.list", json!({})).await, holds_before);
    for agent in std::iter::once(&ceo).chain(&agents) {
        for entry in actions_of(&mut client, agent).await {
            assert_ne!(entry["action"], "archive", "{entry}");
            // A kept entry that a hold refuses at the start is withdrawn
            // (0063); only a withdraw for the archive would be wrong here.
            let text = entry["result"].as_str().unwrap_or_default();
            assert!(!text.contains("the agent was archived"), "{entry}");
        }
    }
}
