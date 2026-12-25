// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! Through a real office: a person types while the office sends a text into the
//! same terminal (0110).

mod support;

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use agent_domain::enums::AgentStatus;
use agent_infrastructure::persistence::SharedConnection;
use hierarchy_application::commands::place_agent::{PlaceAgentHandler, PlaceAgentRequest};
use hierarchy_application::commands::send_directive::DirectiveOutcome;
use hierarchy_application::common::errors::HierarchyApplicationError;
use hierarchy_domain::Role;
use hierarchy_infrastructure::persistence::repositories::hierarchy_repository::HierarchyRepository;
use hierarchy_infrastructure::services::agent_places::AgentPlaces;
use kernel::AgentId;
use office_harnessd::server::ServerOptions;
use serde_json::json;
use support::fake_cli::FakeClis;
use support::office_client::{Client, Office, wait_for};

const TEXT: &str = "please deploy";
/// "x", "y" and Enter, and Ctrl+C, in base64.
const KEY: &str = "eA==";
const KEY_AND_ENTER: &str = "eQ0=";
const CTRL_C: &str = "Aw==";
/// A key is answered and arrives before this, whatever the office does. Far
/// under the second that `late` takes, with room for a busy machine.
const AT_ONCE: Duration = Duration::from_millis(500);
/// The office gives up on the Enter of a text after 2 seconds.
const OFFICE_GAVE_UP: Duration = Duration::from_millis(2300);

/// A CLI that keeps what it is typed in `<records>/<name of its folder>`.
/// One in the folder `late` shows its input after a second, one in `quick` at
/// once, and one in `blind` never does.
fn input_cli(records: &Path) -> String {
    format!(
        "name=$(basename \"$PWD\")\necho ready\nstty raw -echo\n\
         [ \"$name\" = late ] && (while [ ! -s {0}/$name ]; do sleep 0.02; done; sleep 1; cat {0}/$name) &\n\
         [ \"$name\" = quick ] && exec tee {0}/$name\n\
         cat > {0}/$name\n",
        records.display()
    )
}

struct World {
    office: Office,
    client: Client,
    lead: AgentId,
}

impl World {
    async fn open() -> Self {
        Self::open_with(ServerOptions::default()).await
    }

    async fn open_with(options: ServerOptions) -> Self {
        let office =
            Office::open_with_options_and_quiet_period(FakeClis::new(), options, 400).await;
        office
            .clis
            .add("test-cli", &input_cli(office.records_path()));
        let mut client = office.client().await;
        let lead = client
            .create_agent(&office, "Lead", "test-cli", None)
            .await
            .parse()
            .expect("agent id");
        let world = Self {
            office,
            client,
            lead,
        };
        world
            .office
            .serving
            .office
            .services
            .agents
            .update_status(lead, AgentStatus::Stopped)
            .expect("status");
        world.place(lead, Role::Ceo, None);
        world
    }

    fn place(&self, agent_id: AgentId, role: Role, parent: Option<AgentId>) {
        let path = self.office.serving.office.config.database_path();
        let connection = rusqlite::Connection::open(path).expect("database");
        PlaceAgentHandler::new(Arc::new(HierarchyRepository::new(
            SharedConnection::new(connection).handle(),
            AgentPlaces::new(),
        )))
        .handle(PlaceAgentRequest {
            agent_id,
            role,
            parent_agent_id: parent,
            team_id: None,
        })
        .expect("placement");
    }

    async fn member(&mut self, name: &str) -> String {
        let folder = self.office.work_folder.path().join(name);
        fs::create_dir_all(&folder).expect("work folder");
        let created = self
            .client
            .ask(
                "agent.create",
                json!({"name": name, "command": "test-cli", "working_folder": folder}),
            )
            .await;
        let id = created["result"]["id"].as_str().expect("id").to_owned();
        self.place(id.parse().expect("agent id"), Role::Lead, Some(self.lead));
        self.client.start(&id).await;
        self.client.wait_for_status(&id, "waiting_for_input").await;
        id
    }

    fn typed(&self, name: &str) -> String {
        fs::read_to_string(self.office.records_path().join(name)).unwrap_or_default()
    }

    /// Starts to send the text of the lead, also when nobody awaits the answer.
    fn sends(
        &self,
        target: &str,
    ) -> impl Future<Output = Result<DirectiveOutcome, HierarchyApplicationError>> + use<> {
        let send = self
            .office
            .serving
            .office
            .services
            .hierarchy
            .send_directive
            .clone();
        let (lead, target) = (self.lead, target.parse().expect("agent id"));
        let sending = tokio::task::spawn_blocking(move || send.handle(lead, target, TEXT));
        async { sending.await.expect("the sending ends") }
    }

    /// The lead sends its text, which the CLI has when this returns.
    async fn lead_sends(&self, target: &str, name: &str) {
        drop(self.sends(target));
        wait_for("the text of the office", || {
            self.typed(name).starts_with(TEXT).then_some(())
        })
        .await;
    }

    async fn types(&mut self, agent: &str, data: &str) {
        let sent = Instant::now();
        let answer = self
            .client
            .ask("terminal.input", json!({"agent_id": agent, "data": data}))
            .await;
        assert_eq!(answer["ok"], true, "{answer}");
        assert!(sent.elapsed() < AT_ONCE, "answered after {sent:?}");
    }

    async fn wait_for_typed(&self, name: &str, expected: &str) {
        wait_for("the input", || {
            (self.typed(name).len() >= expected.len()).then_some(())
        })
        .await;
        assert_eq!(self.typed(name), expected);
    }
}

/// SC-001 and SC-008: the line of the person follows the Enter of the office,
/// and the window waits for nothing meanwhile.
#[tokio::test]
async fn a_line_typed_before_the_enter_follows_as_its_own_message() {
    let mut world = World::open().await;
    let late = world.member("late").await;
    let other = world.member("other").await;
    world.lead_sends(&late, "late").await;

    world.types(&late, KEY).await;
    world.types(&late, KEY_AND_ENTER).await;
    let sent = Instant::now();
    world.types(&other, KEY).await;
    world.wait_for_typed("other", "x").await;
    assert!(sent.elapsed() < AT_ONCE);
    assert_eq!(world.typed("late"), TEXT, "the office waits for its text");

    world.wait_for_typed("late", &format!("{TEXT}\rxy\r")).await;
    world.office.serving.stop().await;
}

#[tokio::test]
async fn keys_follow_a_text_that_the_cli_never_shows() {
    let mut world = World::open().await;
    let blind = world.member("blind").await;
    world.lead_sends(&blind, "blind").await;
    world.types(&blind, KEY).await;
    assert_eq!(world.typed("blind"), TEXT);

    world.wait_for_typed("blind", &format!("{TEXT}x")).await;
    world.office.serving.stop().await;
}

/// SC-005: the record says why no Enter followed.
#[tokio::test]
async fn ctrl_c_ends_the_wait_and_the_record_says_so() {
    let mut world = World::open().await;
    let blind = world.member("blind").await;
    world.lead_sends(&blind, "blind").await;
    let pressed = Instant::now();
    world.types(&blind, CTRL_C).await;

    world.wait_for_typed("blind", &format!("{TEXT}\u{3}")).await;
    assert!(pressed.elapsed() < AT_ONCE);
    tokio::time::sleep(OFFICE_GAVE_UP).await;
    assert_eq!(world.typed("blind"), format!("{TEXT}\u{3}"));
    let record = world
        .client
        .ask("agent.actions", json!({"agent_id": blind}))
        .await;
    assert!(
        record.to_string().contains("a person pressed Ctrl+C"),
        "{record}"
    );
    world.office.serving.stop().await;
}

/// The texts for several agents wait and get free at the same moment. An agent
/// whose CLI shows nothing keeps its own line for 2 seconds and holds back no
/// other agent (0012).
#[tokio::test]
async fn an_agent_whose_cli_shows_nothing_holds_back_no_other_agent() {
    const BLIND: [&str; 3] = ["blind", "blind-2", "blind-3"];
    let mut world = World::open_with(ServerOptions {
        person_typing_pause: Duration::from_secs(1),
        ..ServerOptions::default()
    })
    .await;
    let mut members = Vec::new();
    for name in BLIND.into_iter().chain(["quick"]) {
        members.push(world.member(name).await);
    }
    for member in &members {
        world.types(member, KEY).await;
        let outcome = world.sends(member).await.expect("accepted");
        assert_eq!(outcome, DirectiveOutcome::Waiting { position: 1 });
    }
    for member in &members {
        world.types(member, KEY_AND_ENTER).await;
    }

    wait_for("the first text", || {
        BLIND
            .iter()
            .any(|name| world.typed(name).ends_with(TEXT))
            .then_some(())
    })
    .await;
    let first_blind_at = Instant::now();
    world
        .wait_for_typed("quick", &format!("xy\r{TEXT}\r"))
        .await;
    assert!(first_blind_at.elapsed() < Duration::from_millis(1500));
    world.office.serving.stop().await;
}
