// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]
#![cfg(unix)]

//! The requests of the first-run setup wizard (0078 T3), sent as the desktop
//! will send them, through a real client against a real server with fake
//! CLIs: the creates, their refusals, what a leave and a return make, and the
//! end of the setup.

mod support;

use serde_json::{Value, json};
use support::office_client::{Client, Office, error_text};

const SETUP_STATE: &str = "setup_state";
const CEO_NAME: &str = "Chief";
const PROJECT_NAME: &str = "Docs";
const TEAM_NAME: &str = "Web";
const LEAD_NAME: &str = "Lea";
const LONGEST_NAME_CHARS: usize = 64;
const LOOK_STEP_CUT: usize = 5;
/// The statuses of an agent that has no running session.
const ENDED_STATUSES: [&str; 3] = ["stopped", "failed", "exited"];

/// The state text of the wizard at `step`, with the ids made so far.
fn state_text(state: &str, step: &str, made: &Value) -> String {
    json!({
        "state": state,
        "step": step,
        "values": {"command": "claude", "ceoName": CEO_NAME, "startCeo": true},
        "made": made,
    })
    .to_string()
}

/// What the wizard has made so far, as its state keeps it.
#[derive(Clone, Default)]
struct Made {
    ceo: Option<String>,
    project: Option<String>,
    team: Option<String>,
    lead: Option<String>,
}

impl Made {
    fn json(&self) -> Value {
        json!({
            "ceoId": self.ceo,
            "projectId": self.project,
            "teamId": self.team,
            "leadId": self.lead,
        })
    }
}

/// The wizard's requests, in the order and with the adopt reads of 0078 D4.
struct Wizard<'a> {
    client: &'a mut Client,
    office: &'a Office,
    made: Made,
}

impl<'a> Wizard<'a> {
    fn new(client: &'a mut Client, office: &'a Office) -> Self {
        Self {
            client,
            office,
            made: Made::default(),
        }
    }

    async fn ok(&mut self, kind: &str, fields: Value) -> Value {
        let answer = self.client.ask(kind, fields).await;
        assert_eq!(answer["ok"], true, "{kind}: {answer}");
        answer["result"].clone()
    }

    async fn save(&mut self, state: &str, step: &str) {
        let text = state_text(state, step, &self.made.json());
        self.client.set_setting(SETUP_STATE, &text).await;
    }

    /// A return to the wizard: the made ids come from the stored state.
    async fn resume(&mut self) {
        let stored = self.ok("settings.get", json!({"key": SETUP_STATE})).await;
        let Some(text) = stored["value"].as_str().filter(|text| !text.is_empty()) else {
            return;
        };
        let state: Value = serde_json::from_str(text).expect("state");
        let id = |name: &str| state["made"][name].as_str().map(str::to_owned);
        self.made = Made {
            ceo: id("ceoId"),
            project: id("projectId"),
            team: id("teamId"),
            lead: id("leadId"),
        };
    }

    async fn check_cli(&mut self) -> Value {
        self.ok("agent.cli_check", json!({"command": "claude"}))
            .await
    }

    /// The CEO step: adopts the CEO that the tree names, else creates it.
    async fn ceo_step(&mut self, is_state_lost: bool) {
        let tree = self.ok("hierarchy.tree", json!({})).await;
        if let Some(ceo) = tree["ceo"]["id"].as_str() {
            self.made.ceo = Some(ceo.to_owned());
        } else {
            let created = self
                .ok(
                    "agent.create",
                    json!({
                        "name": CEO_NAME,
                        "command": "claude",
                        "working_folder": self.office.work_path(),
                        "role": {"kind": "ceo"},
                    }),
                )
                .await;
            self.made.ceo = created["id"].as_str().map(str::to_owned);
        }
        if !is_state_lost {
            self.save("in_progress", "project").await;
        }
    }

    /// The project step: adopts a project of the same name and folder.
    async fn project_step(&mut self, is_state_lost: bool) {
        let projects = self.ok("project.list", json!({})).await;
        let work_path = self.office.work_path().to_owned();
        let existing = projects
            .as_array()
            .expect("projects")
            .iter()
            .find(|project| {
                project["name"] == PROJECT_NAME && project["folder"] == work_path.as_str()
            });
        if let Some(project) = existing {
            self.made.project = project["id"].as_str().map(str::to_owned);
        } else {
            let created = self
                .ok(
                    "project.create",
                    json!({"name": PROJECT_NAME, "folder": work_path}),
                )
                .await;
            self.made.project = created["id"].as_str().map(str::to_owned);
        }
        if !is_state_lost {
            self.save("in_progress", "project").await;
        }
    }

    /// The team step: adopts a team of the same name under the project, with
    /// its lead; a team and its lead are one request.
    async fn team_step(&mut self, is_state_lost: bool) {
        let tree = self.ok("hierarchy.tree", json!({})).await;
        let project = self.made.project.clone().expect("the project step ran");
        let existing = tree["teams"]
            .as_array()
            .expect("teams")
            .iter()
            .find(|team| team["name"] == TEAM_NAME && team["project_id"] == project.as_str());
        if let Some(team) = existing {
            self.made.team = team["id"].as_str().map(str::to_owned);
            self.made.lead = team["lead"]["id"].as_str().map(str::to_owned);
        } else {
            let created = self
                .ok(
                    "team.create",
                    json!({
                        "name": TEAM_NAME,
                        "project_id": project,
                        "lead": {
                            "name": LEAD_NAME,
                            "command": "claude",
                            "working_folder": self.office.work_path(),
                        },
                    }),
                )
                .await;
            self.made.team = created["id"].as_str().map(str::to_owned);
            self.made.lead = created["lead_agent_id"].as_str().map(str::to_owned);
        }
        if !is_state_lost {
            self.save("in_progress", "look").await;
        }
    }

    /// "Open the Office view": done first, then the CEO starts (0078 D6).
    async fn finish(&mut self) {
        self.save("done", "done").await;
        let ceo = self.made.ceo.clone().expect("a CEO");
        self.client.start(&ceo).await;
    }
}

async fn agents_of(client: &mut Client) -> Vec<Value> {
    let listed = client.ask("agent.list", json!({})).await;
    listed["result"].as_array().expect("agents").clone()
}

fn count_where(agents: &[Value], is_wanted: impl Fn(&Value) -> bool) -> usize {
    agents.iter().filter(|agent| is_wanted(agent)).count()
}

async fn assert_nothing_runs(client: &mut Client, label: &str) {
    for agent in agents_of(client).await {
        assert_eq!(agent["status"], "stopped", "{label}: {agent}");
        let id = agent["id"].as_str().expect("id");
        assert_eq!(
            client.sessions(id).await.len(),
            0,
            "{label}: a session of {id}"
        );
    }
}

fn claude_office_clis(office: &Office) {
    office.clis.add("claude", "echo ready; sleep 60");
}

#[tokio::test]
async fn the_whole_sequence_makes_a_ceo_a_project_and_a_team_under_the_ceo_and_starts_the_ceo() {
    let office = Office::open().await;
    claude_office_clis(&office);
    let mut client = office.client().await;
    let mut wizard = Wizard::new(&mut client, &office);

    let empty = wizard.ok("settings.get", json!({"key": SETUP_STATE})).await;
    assert_eq!(empty["value"], "");
    wizard.save("in_progress", "cli").await;
    assert_eq!(wizard.check_cli().await["outcome"], "signed_in");
    wizard.ceo_step(false).await;
    wizard.project_step(false).await;
    wizard.team_step(false).await;
    wizard.finish().await;

    let ceo = wizard.made.ceo.clone().expect("ceo");
    let lead = wizard.made.lead.clone().expect("lead");
    let project = wizard.made.project.clone().expect("project");
    let tree = wizard.ok("hierarchy.tree", json!({})).await;
    assert_eq!(tree["ceo"]["id"], ceo.as_str(), "{tree}");
    let teams = tree["teams"].as_array().expect("teams");
    assert_eq!(teams.len(), 1, "{tree}");
    assert_eq!(teams[0]["name"], TEAM_NAME);
    assert_eq!(teams[0]["project_id"], project.as_str());
    assert_eq!(teams[0]["lead"]["id"], lead.as_str());
    assert_eq!(teams[0]["lead"]["role"], "lead");
    drop(wizard);
    let status = client.status_of(&ceo).await;
    assert!(
        !ENDED_STATUSES.contains(&status.as_str()),
        "the CEO does not run: {status}"
    );
    assert_eq!(client.sessions(&ceo).await.len(), 1);
    let stored = client
        .ask("settings.get", json!({"key": SETUP_STATE}))
        .await;
    let state: Value =
        serde_json::from_str(stored["result"]["value"].as_str().expect("text")).expect("state");
    assert_eq!(state["state"], "done");
    assert_eq!(state["made"]["ceoId"], ceo.as_str());
    let briefing = client
        .ask("agent.briefing.get", json!({"agent_id": ceo}))
        .await["result"]
        .clone();
    let text = briefing["text"].as_str().expect("text");
    // The system prompt of the CEO role (the guide) comes first, then the
    // office facts (0079/FR-001).
    assert!(
        text.contains(&format!("\n\nYou are {CEO_NAME}, CEO")),
        "{text}"
    );
    assert!(text.contains(LEAD_NAME), "{text}");

    office.serving.stop().await;
}

#[tokio::test]
async fn a_ceo_create_is_refused_for_each_bad_name_and_folder_and_makes_nothing() {
    let office = Office::open().await;
    claude_office_clis(&office);
    let mut client = office.client().await;
    client.create_agent(&office, "Chief", "claude", None).await;
    let before = agents_of(&mut client).await;
    let refused = [
        ("", office.work_path().to_owned(), "empty"),
        ("chief", office.work_path().to_owned(), "name that exists"),
        (
            &"n".repeat(LONGEST_NAME_CHARS + 1),
            office.work_path().to_owned(),
            "65 characters",
        ),
        ("Boss", "relative/folder".to_owned(), "relative folder"),
    ];

    for (name, folder, label) in refused {
        let answer = client
            .ask(
                "agent.create",
                json!({
                    "name": name,
                    "command": "claude",
                    "working_folder": folder,
                    "role": {"kind": "ceo"},
                }),
            )
            .await;

        assert_eq!(answer["ok"], false, "{label}: {answer}");
        assert!(!error_text(&answer).1.is_empty(), "{label}: {answer}");
    }

    assert_eq!(agents_of(&mut client).await, before);
    let tree = client.ask("hierarchy.tree", json!({})).await;
    assert_eq!(tree["result"]["ceo"], Value::Null, "{tree}");

    office.serving.stop().await;
}

/// Where a leave cuts the sequence, and whether the write of the state after
/// the last create was lost (the one window that the adopt reads close).
#[tokio::test]
async fn a_return_after_each_cut_adopts_what_exists_and_makes_each_thing_once() {
    for cut in ["ceo", "project", "team"] {
        for is_state_lost in [false, true] {
            let office = Office::open().await;
            claude_office_clis(&office);
            let mut client = office.client().await;
            let mut first = Wizard::new(&mut client, &office);
            first.save("in_progress", "ceo").await;
            first.ceo_step(is_state_lost && cut == "ceo").await;
            if cut != "ceo" {
                first.project_step(is_state_lost && cut == "project").await;
            }
            if cut == "team" {
                first.team_step(is_state_lost).await;
            }
            drop(first);

            let mut second = Wizard::new(&mut client, &office);
            second.resume().await;
            second.ceo_step(false).await;
            second.project_step(false).await;
            second.team_step(false).await;
            second.finish().await;
            drop(second);

            let label = format!("cut after {cut}, state lost {is_state_lost}");
            let agents = agents_of(&mut client).await;
            let tree = client.ask("hierarchy.tree", json!({})).await["result"].clone();
            let projects = client.ask("project.list", json!({})).await["result"].clone();
            assert_eq!(agents.len(), 2, "{label}: {agents:?}");
            assert_eq!(
                count_where(&agents, |agent| agent["name"] == CEO_NAME),
                1,
                "{label}"
            );
            assert_eq!(
                count_where(&agents, |agent| agent["name"] == LEAD_NAME),
                1,
                "{label}"
            );
            assert_eq!(projects.as_array().expect("projects").len(), 1, "{label}");
            assert_eq!(tree["teams"].as_array().expect("teams").len(), 1, "{label}");
            assert_eq!(tree["teams"][0]["lead"]["role"], "lead", "{label}");
            assert!(tree["ceo"]["id"].is_string(), "{label}: {tree}");

            office.serving.stop().await;
        }
    }
}

#[tokio::test]
async fn a_setup_that_skips_the_project_step_makes_no_project_team_or_lead() {
    let office = Office::open().await;
    claude_office_clis(&office);
    let mut client = office.client().await;
    let mut wizard = Wizard::new(&mut client, &office);
    wizard.save("in_progress", "cli").await;
    wizard.ceo_step(false).await;

    wizard.finish().await;

    drop(wizard);
    let tree = client.ask("hierarchy.tree", json!({})).await["result"].clone();
    assert_eq!(tree["teams"], json!([]), "{tree}");
    let projects = client.ask("project.list", json!({})).await["result"].clone();
    assert_eq!(projects, json!([]));
    assert_eq!(agents_of(&mut client).await.len(), 1);

    office.serving.stop().await;
}

#[tokio::test]
async fn a_skip_at_any_cut_leaves_every_agent_stopped_with_no_session() {
    for cut in 0..=LOOK_STEP_CUT {
        let office = Office::open().await;
        claude_office_clis(&office);
        let mut client = office.client().await;
        let mut wizard = Wizard::new(&mut client, &office);
        if cut >= 1 {
            wizard.save("in_progress", "cli").await;
        }
        if cut >= 2 {
            assert_eq!(wizard.check_cli().await["outcome"], "signed_in");
        }
        if cut >= 3 {
            wizard.ceo_step(false).await;
        }
        if cut >= 4 {
            wizard.project_step(false).await;
        }
        if cut >= 5 {
            wizard.team_step(false).await;
        }

        wizard.save("skipped", "look").await;

        drop(wizard);
        assert_nothing_runs(&mut client, &format!("cut {cut}")).await;

        office.serving.stop().await;
    }
}

#[tokio::test]
async fn a_start_that_fails_after_done_leaves_the_state_done_and_the_ceo_failed_with_a_reason() {
    let office = Office::open().await;
    office.clis.add("claude", "echo 'cannot start'; exit 1");
    let mut client = office.client().await;
    let mut wizard = Wizard::new(&mut client, &office);
    wizard.save("in_progress", "cli").await;
    wizard.ceo_step(false).await;

    wizard.finish().await;

    let ceo = wizard.made.ceo.clone().expect("ceo");
    drop(wizard);
    client.wait_for_session_end(&ceo).await;
    let stored = client
        .ask("settings.get", json!({"key": SETUP_STATE}))
        .await;
    assert!(
        stored["result"]["value"]
            .as_str()
            .is_some_and(|text| text.contains(r#""state":"done""#)),
        "{stored}"
    );
    let status = client.status_of(&ceo).await;
    assert_eq!(status, "failed");
    let sessions = client.sessions(&ceo).await;
    assert!(
        sessions[0]["exit_result"]
            .as_str()
            .is_some_and(|result| !result.is_empty()),
        "{sessions:?}"
    );

    office.serving.stop().await;
}
