// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! A started lead agent whose call credential a test uses to send directives
//! to its members, and the placement of agents under it.

#[cfg(unix)]
use std::fs;
#[cfg(unix)]
use std::path::Path;
use std::process::Command;
use std::sync::Arc;

use agent_infrastructure::persistence::SharedConnection;
use hierarchy_application::commands::place_agent::{PlaceAgentHandler, PlaceAgentRequest};
use hierarchy_application::common::interfaces::HierarchyStore;
use hierarchy_domain::Role;
use hierarchy_infrastructure::persistence::repositories::hierarchy_repository::HierarchyRepository;
use hierarchy_infrastructure::services::agent_places::AgentPlaces;
use serde_json::Value;

use super::office_client::Office;
#[cfg(unix)]
use super::office_client::{Client, wait_for};

/// The real server binary that the fake lead runs as the helper.
const HELPER: &str = env!("CARGO_BIN_EXE_office-harnessd");
/// The directive limits of a test office, high enough for every count.
#[cfg(unix)]
const DIRECTIVE_LIMIT: &str = "1000";
/// How long the fake lead stays alive, in seconds.
#[cfg(unix)]
const LEAD_LIFETIME_SECONDS: u32 = 600;

/// The call credential of a live lead.
pub struct Sender {
    token: String,
    server_file: String,
}

impl Sender {
    /// The credential of the live lead, from the environment its fake CLI
    /// wrote (`NAME=value` lines).
    pub fn from_environment(text: &str) -> Self {
        let value = |name: &str| {
            text.lines()
                .find_map(|line| line.strip_prefix(&format!("{name}=")))
                .expect(name)
                .to_owned()
        };
        Self {
            token: value("OFFICE_HARNESS_AGENT_TOKEN"),
            server_file: value("OFFICE_HARNESS_SERVER_FILE"),
        }
    }

    /// Sends a directive with `fields` (the target, the text, the task) and
    /// returns the answer. The helper runs on a blocking thread: waiting for
    /// it on the runtime thread would stop the server it talks to.
    pub async fn send(&self, fields: Value) -> Value {
        let request = fields.to_string();
        let (token, server_file) = (self.token.clone(), self.server_file.clone());
        let output = tokio::task::spawn_blocking(move || {
            Command::new(HELPER)
                .args(["agent-call", "directive.send", &request])
                .env("OFFICE_HARNESS_AGENT_TOKEN", token)
                .env("OFFICE_HARNESS_SERVER_FILE", server_file)
                .output()
                .expect("helper")
        })
        .await
        .expect("helper task");
        serde_json::from_str(String::from_utf8_lossy(&output.stdout).trim()).expect("json")
    }
}

/// Places `agent_id` in the hierarchy, as the wire has no request for it.
pub fn place(office: &Office, agent_id: &str, role: Role, parent: Option<&str>) {
    let connection =
        rusqlite::Connection::open(office.serving.office.config.database_path()).expect("database");
    let store: Arc<dyn HierarchyStore> = Arc::new(HierarchyRepository::new(
        SharedConnection::new(connection).handle(),
        AgentPlaces::new(),
    ));
    PlaceAgentHandler::new(store)
        .handle(PlaceAgentRequest {
            agent_id: agent_id.parse().expect("agent id"),
            role,
            parent_agent_id: parent.map(|id| id.parse().expect("agent id")),
            team_id: None,
        })
        .expect("placement");
}

/// The lead's fake CLI hands its environment to the records folder, so the
/// test holds the credential of its live session, and stays alive.
#[cfg(unix)]
fn lead_cli(records: &Path) -> String {
    let folder = records.display();
    format!(
        "env > {folder}/env.part\nmv {folder}/env.part {folder}/env\nsleep {LEAD_LIFETIME_SECONDS}\n"
    )
}

/// Starts a lead over `members` and returns its credential.
#[cfg(unix)]
pub async fn start_lead_over(office: &Office, client: &mut Client, members: &[String]) -> Sender {
    office
        .clis
        .add("lead-cli", &lead_cli(office.records_path()));
    let lead = client.create_agent(office, "Lead", "lead-cli", None).await;
    place(office, &lead, Role::Ceo, None);
    for member in members {
        place(office, member, Role::Lead, Some(&lead));
    }
    for limit in ["limit_directives_per_agent", "limit_directives_per_target"] {
        client.set_setting(limit, DIRECTIVE_LIMIT).await;
    }
    client.start(&lead).await;
    let environment = wait_for("the lead's environment", || {
        fs::read_to_string(office.records_path().join("env")).ok()
    })
    .await;
    Sender::from_environment(&environment)
}
