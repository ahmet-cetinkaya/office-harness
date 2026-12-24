// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! A change of the folder of a project through a real server (0097): what a
//! save changes, what it leaves alone, and what it refuses. The wakes after a
//! change are proved in `wake_on_directive.rs`.

mod support;

use std::fs;
use std::path::Path;

use serde_json::{Value, json};
use support::fake_cli::FakeClis;
use support::office_client::{Client, Office, error_text};

const STAYS_ALIVE: &str = "echo ready; sleep 60";

/// The path that the office reports for a running session: on macOS the temp
/// folder lies behind a link.
fn real_path(path: impl AsRef<Path>) -> String {
    let real = fs::canonicalize(path).expect("canonical");
    real.display().to_string()
}

struct Site {
    office: Office,
    client: Client,
    project: String,
    old: String,
    new: String,
}

impl Site {
    async fn open() -> Self {
        let clis = FakeClis::new();
        clis.add("claude", STAYS_ALIVE);
        let office = Office::open_with(clis).await;
        let mut client = office.client().await;
        let folder = |name: &str| {
            let path = Path::new(office.work_path()).join(name);
            fs::create_dir(&path).expect("folder");
            fs::write(path.join(format!("{name}.txt")), "x").expect("file");
            real_path(&path)
        };
        let (old, new) = (folder("old-site"), folder("new-site"));
        let created = client
            .ask("project.create", json!({"name": "Site", "folder": old}))
            .await;
        let project = created["result"]["id"].as_str().expect("id").to_owned();
        Self {
            office,
            client,
            project,
            old,
            new,
        }
    }

    async fn agent(&mut self, name: &str, more: &Value) -> String {
        let mut fields = json!({"name": name, "command": "claude", "project_id": self.project});
        for (key, value) in more.as_object().expect("fields") {
            fields[key] = value.clone();
        }
        let answer = self.client.ask("agent.create", fields).await;
        answer["result"]["id"]
            .as_str()
            .unwrap_or_else(|| panic!("no agent: {answer}"))
            .to_owned()
    }

    async fn save(&mut self, folder: &str, expected: &str) -> Value {
        self.client
            .ask(
                "project.set_folder",
                json!({
                    "project_id": self.project,
                    "folder": folder,
                    "expected_folder": expected,
                }),
            )
            .await
    }

    async fn stored_folder(&mut self) -> Value {
        self.client.ask("project.list", json!({})).await["result"][0]["folder"].clone()
    }

    async fn run(&mut self, agent: &str) {
        self.client.start(agent).await;
        self.client
            .wait_for_status(agent, "waiting_for_input")
            .await;
    }

    async fn stop_agent(&mut self, agent: &str) {
        self.client
            .ask("agent.stop", json!({"agent_id": agent}))
            .await;
        self.client.wait_for_status(agent, "stopped").await;
    }

    async fn root_of(&mut self, agent: &str) -> Value {
        self.client
            .ask("agent.files.list", json!({"agent_id": agent, "path": ""}))
            .await["result"]["root"]
            .clone()
    }

    async fn listed(&mut self, agent: &str) -> Value {
        self.client.ask("agent.list", json!({})).await["result"]
            .as_array()
            .expect("agents")
            .iter()
            .find(|one| one["id"] == agent)
            .expect("the agent")
            .clone()
    }

    async fn folder_entries(&mut self, agent: &str) -> Vec<Value> {
        self.client
            .ask("agent.actions", json!({"agent_id": agent}))
            .await["result"]
            .as_array()
            .expect("entries")
            .iter()
            .filter(|entry| entry["action"] == "project_folder_change")
            .cloned()
            .collect()
    }

    async fn close(self) {
        Box::pin(self.office.serving.stop()).await;
    }
}

#[tokio::test]
async fn a_running_agent_keeps_its_folder_until_its_next_start_and_the_others_follow_their_own() {
    let mut site = Box::pin(Site::open()).await;
    let own_folder = real_path(site.office.work_path());
    let running = site.agent("Bo", &json!({})).await;
    let stopped = site.agent("Cy", &json!({})).await;
    let own = site
        .agent("Own", &json!({"working_folder": own_folder}))
        .await;
    site.run(&running).await;
    let session = site.client.sessions(&running).await[0]["id"].clone();
    let mut watcher = site.office.client().await;

    let (new, old) = (site.new.clone(), site.old.clone());
    let saved = site.save(&new, &old).await;

    assert_eq!(saved["result"]["folder"], new.as_str(), "{saved}");
    let event = watcher.next_event("project.changed").await;
    assert_eq!(event["cause"], "folder_changed", "{event}");
    assert_eq!(site.client.sessions(&running).await[0]["id"], session);
    assert_eq!(site.root_of(&running).await, old.as_str());
    assert_eq!(site.listed(&running).await["session_folder"], old.as_str());
    assert_eq!(site.root_of(&stopped).await, new.as_str());
    assert_eq!(site.root_of(&own).await, own_folder.as_str());
    for (agent, count) in [(&running, 1), (&stopped, 1), (&own, 0)] {
        assert_eq!(site.folder_entries(agent).await.len(), count);
    }

    site.stop_agent(&running).await;
    let continued = site
        .client
        .ask("session.continue", json!({"session_id": session}))
        .await;
    assert_eq!(continued["ok"], false, "{continued}");
    site.run(&running).await;
    site.run(&stopped).await;
    site.run(&own).await;

    assert_eq!(site.root_of(&running).await, new.as_str());
    assert_eq!(site.listed(&running).await["session_folder"], new.as_str());
    assert_eq!(site.listed(&stopped).await["session_folder"], new.as_str());
    assert_eq!(site.root_of(&own).await, own_folder.as_str());
    assert!(site.listed(&own).await["session_folder"].is_null());
    site.close().await;
}

#[tokio::test]
async fn four_refused_folders_change_nothing_and_name_their_rule() {
    let mut site = Box::pin(Site::open()).await;
    let agent = site.agent("Bo", &json!({})).await;
    let (new, old) = (site.new.clone(), site.old.clone());
    let missing = format!("{old}/missing");
    let file = format!("{old}/old-site.txt");

    for (folder, expected, code, rule) in [
        ("site", old.as_str(), "invalid", "relative"),
        (missing.as_str(), old.as_str(), "invalid", "not_a_folder"),
        (file.as_str(), old.as_str(), "invalid", "not_a_folder"),
        (new.as_str(), new.as_str(), "conflict", "stale"),
    ] {
        let refused = site.save(folder, expected).await;
        assert_eq!(error_text(&refused).0, code, "{refused}");
        let field = &refused["error"]["fields"][0];
        assert_eq!(field["field"], "folder", "{refused}");
        assert_eq!(field["rule"], rule, "{refused}");
        if rule == "stale" {
            assert_eq!(field["current"], old.as_str(), "{refused}");
        }
    }

    assert_eq!(site.stored_folder().await, old.as_str());
    assert_eq!(site.folder_entries(&agent).await, [] as [Value; 0]);
    site.close().await;
}

#[tokio::test]
async fn the_folder_state_tells_whether_the_folder_is_there() {
    let mut site = Box::pin(Site::open()).await;
    let ask = json!({"project_id": site.project});

    let present = site.client.ask("project.folder_state", ask.clone()).await;
    fs::remove_dir_all(&site.old).expect("remove");
    let gone = site.client.ask("project.folder_state", ask).await;

    assert_eq!(present["result"], json!({"exists": true}), "{present}");
    assert_eq!(gone["result"], json!({"exists": false}), "{gone}");
    site.close().await;
}

/// A template without a working folder makes an agent without one, so the
/// agent follows its project (0009/FR-002).
#[tokio::test]
async fn an_agent_of_a_template_without_a_folder_follows_its_project() {
    let mut site = Box::pin(Site::open()).await;
    let template = site
        .client
        .ask(
            "template.save",
            json!({
                "kind": "agent",
                "name": "Plain",
                "body": {"body_version": 1, "name_pattern": "Tia", "command": "claude"},
            }),
        )
        .await;
    let created = site
        .client
        .ask(
            "template.create_agent",
            json!({
                "template_id": template["result"]["template"]["id"],
                "project_id": site.project,
            }),
        )
        .await;
    assert_eq!(created["ok"], true, "{template} {created}");
    let agents = site.client.ask("agent.list", json!({})).await;
    let agent = agents["result"][0]["id"].as_str().expect("id").to_owned();

    let (new, old) = (site.new.clone(), site.old.clone());
    site.save(&new, &old).await;

    assert_eq!(site.root_of(&agent).await, new.as_str());
    assert_eq!(site.folder_entries(&agent).await.len(), 1);
    site.close().await;
}
