// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! Briefing updates through the real server (0068 D8, D9, FR-004, SC-003):
//! a change to the briefing of a running agent reaches it typed within two
//! seconds, and nothing is queued or typed when nothing changed or the agent
//! cannot take a briefing. The queue rules of an update and which agents
//! take one are the unit tests' part.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use agent_infrastructure::persistence::SharedConnection;
use hierarchy_application::commands::place_agent::{PlaceAgentHandler, PlaceAgentRequest};
use hierarchy_application::commands::send_directive::SETTLE_AFTER_TYPING;
use hierarchy_application::common::interfaces::HierarchyStore;
use hierarchy_domain::Role;
use hierarchy_infrastructure::persistence::repositories::hierarchy_repository::HierarchyRepository;
use hierarchy_infrastructure::services::agent_places::AgentPlaces;
use rusqlite::Connection;
use serde_json::json;
use support::archive_office::ok;
use support::memory_office::{pin, seed};
use support::office_client::{Client, Office, wait_for};
use support::secret_agents::save;

/// The bound of 0068/FR-004 between a change and the typed update.
const UPDATE_BOUND: Duration = Duration::from_secs(2);
/// How long a test waits to see that nothing is typed: two watch passes and
/// more than the bound.
const QUIET_SPAN: Duration = Duration::from_millis(2500);
/// The first words of every briefing.
const BRIEFING_START: &str = "You are ";
/// The first words of every update of a running session (0106/FR-001): of a
/// change note, and of a whole text that replaces the earlier one.
const UPDATE_START: &str = "The office changed what you were told";
const RESTARTS: usize = 5;
/// A stored secret whose value stands in a persona (0068 SC-004).
const PERSONA_SECRET: (&str, &str) = ("API_KEY", "hq7Lm29xZpa1");

/// A fake CLI that waits for input and appends what it is typed to
/// `<records>/<name>.typed`. A line feed shows as one, as in a real CLI, and
/// not as `^J`: else the office does not see a text with a short last line.
fn typing_cli(records: &Path, name: &str) -> String {
    format!(
        "echo ready\nstty raw echo -echoctl\ncat >> {}/{name}.typed",
        records.display()
    )
}

/// A fake CLI that takes its input at Enter, writes it to `<name>.typed`, and
/// clears the screen, as a real one empties its input line. The delivery sends
/// Enter only when typing changed that line, so a text with the same end as
/// the one before needs this one. It needs bash for `read -d`, and `cat` in
/// front, because that `read` on a terminal turns Enter into a line feed.
fn submitting_cli(records: &Path, name: &str) -> String {
    format!(
        r#"echo ready
stty raw echo -echoctl
cat | bash -c 'while IFS= read -r -d "$(printf "\r")" text; do
printf "%s\r" "$text" >> {}/{name}.typed
printf "\033[2J\033[H"
done'"#,
        records.display()
    )
}

fn typed(records: &Path, name: &str) -> String {
    fs::read_to_string(typed_path(records, name)).unwrap_or_default()
}

fn typed_path(records: &Path, name: &str) -> PathBuf {
    records.join(format!("{name}.typed"))
}

/// Places an agent through the same store the server built; the wire has no
/// placement request, as in `agent_directive.rs`.
fn place(office: &Office, agent_id: &str, role: Role, parent: Option<&str>) {
    let connection =
        Connection::open(office.serving.office.config.database_path()).expect("database");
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

async fn set_persona(client: &mut Client, agent_id: &str, persona: &str) {
    let answer = client
        .ask(
            "agent.persona.set",
            json!({"agent_id": agent_id, "persona": persona}),
        )
        .await;
    assert_eq!(answer["ok"], true, "{answer}");
}

/// How many entries wait in the agent's queue; an update that was queued
/// but never typed shows here.
async fn waiting_entries(client: &mut Client, agent_id: &str) -> usize {
    let listed = client
        .ask("directive.waiting.list", json!({"agent_id": agent_id}))
        .await;
    assert_eq!(listed["ok"], true, "{listed}");
    listed["result"]["entries"].as_array().map_or(0, Vec::len)
}

/// Waits until `words` were typed to the fake CLI `name` and says how long
/// that took from `since`.
async fn typed_within(records: &Path, name: &str, words: &str, since: Instant) -> Duration {
    wait_for(words, || typed(records, name).contains(words).then_some(())).await;
    since.elapsed()
}

#[tokio::test]
async fn a_persona_change_and_a_new_direct_member_each_reach_a_running_lead_within_two_seconds() {
    let office = Office::open().await;
    let records = office.records_path().to_path_buf();
    office.clis.add("claude", &typing_cli(&records, "lead"));
    let mut client = office.client().await;
    let lead = client.create_agent(&office, "Lead", "claude", None).await;
    place(&office, &lead, Role::Ceo, None);
    client.start(&lead).await;
    client.wait_for_status(&lead, "waiting_for_input").await;
    tokio::time::sleep(QUIET_SPAN).await;
    assert!(
        !typed(&records, "lead").contains(UPDATE_START),
        "the start gave the briefing as an argument, so nothing was typed"
    );

    let changed_at = Instant::now();
    set_persona(&mut client, &lead, "Careful with tests").await;
    let persona_took = typed_within(&records, "lead", "Careful with tests", changed_at).await;

    // The queue waits its settle gap after each typed entry (PB-2), so the
    // second change is measured from an idle queue, as SC-003 counts it.
    tokio::time::sleep(SETTLE_AFTER_TYPING).await;
    let member = client.create_agent(&office, "Bo", "bash", None).await;
    let placed_at = Instant::now();
    place(&office, &member, Role::Lead, Some(&lead));
    let member_took = typed_within(&records, "lead", "Bo (team lead", placed_at).await;

    assert!(persona_took <= UPDATE_BOUND, "{persona_took:?}");
    assert!(member_took <= UPDATE_BOUND, "{member_took:?}");
    office.serving.stop().await;
}

#[tokio::test]
async fn a_shell_agent_and_a_stopped_agent_get_no_update() {
    let office = Office::open().await;
    let records = office.records_path().to_path_buf();
    office.clis.add("bash", &typing_cli(&records, "shell"));
    office.clis.add("claude", &typing_cli(&records, "stopped"));
    let mut client = office.client().await;
    let shell = client.create_agent(&office, "Shell", "bash", None).await;
    let stopped = client.create_agent(&office, "Idle", "claude", None).await;
    client.start(&shell).await;
    wait_for("the shell to start", || {
        typed_path(&records, "shell").exists().then_some(())
    })
    .await;

    set_persona(&mut client, &shell, "Never typed into a shell").await;
    set_persona(&mut client, &stopped, "Never typed while stopped").await;
    tokio::time::sleep(QUIET_SPAN).await;

    assert!(!typed(&records, "shell").contains(BRIEFING_START));
    assert!(!typed(&records, "shell").contains(UPDATE_START));
    assert!(!typed_path(&records, "stopped").exists());
    assert_eq!(waiting_entries(&mut client, &shell).await, 0);
    assert_eq!(waiting_entries(&mut client, &stopped).await, 0);
    office.serving.stop().await;
}

#[tokio::test]
async fn restarts_with_an_unchanged_briefing_type_no_update() {
    let office = Office::open().await;
    let records = office.records_path().to_path_buf();
    office.clis.add("claude", &typing_cli(&records, "agent"));
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "claude", None).await;

    for _ in 0..RESTARTS {
        client.start(&agent).await;
        client.wait_for_status(&agent, "waiting_for_input").await;
        let stopped = client.ask("agent.stop", json!({"agent_id": agent})).await;
        assert_eq!(stopped["ok"], true, "{stopped}");
        client.wait_for_session_end(&agent).await;
    }
    // The watch sees the agent running through the whole quiet span.
    client.start(&agent).await;
    client.wait_for_status(&agent, "waiting_for_input").await;
    tokio::time::sleep(QUIET_SPAN).await;

    assert!(!typed(&records, "agent").contains(UPDATE_START));
    assert_eq!(waiting_entries(&mut client, &agent).await, 0);
    office.serving.stop().await;
}

#[tokio::test]
async fn a_typed_update_shows_the_secret_name_and_never_its_value() {
    let office = Office::open().await;
    let records = office.records_path().to_path_buf();
    office.clis.add("claude", &typing_cli(&records, "agent"));
    let mut client = office.client().await;
    let (secret_name, secret_value) = PERSONA_SECRET;
    let saved = save(&mut client, secret_name, secret_value).await;
    assert_eq!(saved["ok"], true, "{saved}");
    let agent = client.create_agent(&office, "Ana", "claude", None).await;
    client.start(&agent).await;
    client.wait_for_status(&agent, "waiting_for_input").await;

    set_persona(&mut client, &agent, &format!("Keep {secret_value} safe.")).await;
    let placeholder = format!("[secret {secret_name}]");
    typed_within(&records, "agent", &placeholder, Instant::now()).await;

    assert!(!typed(&records, "agent").contains(secret_value));
    let view = client
        .ask("agent.briefing.get", json!({"agent_id": agent}))
        .await;
    assert!(!view.to_string().contains(secret_value), "{view}");
    office.serving.stop().await;
}

async fn set_system_prompt(client: &mut Client, agent_id: &str, text: &str) {
    let answer = client
        .ask(
            "agent.system_prompt.set",
            json!({"agent_id": agent_id, "text": text}),
        )
        .await;
    assert_eq!(answer["ok"], true, "{answer}");
}

/// The heading that the default text of the member role carries.
const DEFAULT_TEXT_HEADING: &str = "## Where you stand in the office";

#[tokio::test]
async fn a_saved_custom_text_and_a_restore_each_reach_a_running_agent_once_and_a_save_of_the_text_in_use_none()
 {
    let office = Office::open().await;
    let records = office.records_path().to_path_buf();
    office.clis.add("claude", &typing_cli(&records, "agent"));
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "claude", None).await;
    client.start(&agent).await;
    client.wait_for_status(&agent, "waiting_for_input").await;
    let on = client
        .ask(
            "agent.expert_mode.set",
            json!({"agent_id": agent, "is_on": true}),
        )
        .await;
    assert_eq!(on["ok"], true, "{on}");
    tokio::time::sleep(QUIET_SPAN).await;
    assert!(
        !typed(&records, "agent").contains(UPDATE_START),
        "turning Expert mode on changes no briefing"
    );

    let saved_at = Instant::now();
    set_system_prompt(&mut client, &agent, "Own words, one.").await;
    let save_took = typed_within(&records, "agent", "Own words, one.", saved_at).await;
    tokio::time::sleep(SETTLE_AFTER_TYPING).await;
    set_system_prompt(&mut client, &agent, "Own words, one.").await;
    tokio::time::sleep(QUIET_SPAN).await;
    assert_eq!(
        typed(&records, "agent").matches(UPDATE_START).count(),
        1,
        "a save of the text in use types nothing"
    );

    let restored_at = Instant::now();
    let restored = client
        .ask("agent.system_prompt.restore", json!({"agent_id": agent}))
        .await;
    assert_eq!(restored["ok"], true, "{restored}");
    let restore_took = typed_within(&records, "agent", DEFAULT_TEXT_HEADING, restored_at).await;
    tokio::time::sleep(QUIET_SPAN).await;

    assert_eq!(typed(&records, "agent").matches(UPDATE_START).count(), 2);
    assert!(save_took <= UPDATE_BOUND, "{save_took:?}");
    assert!(restore_took <= UPDATE_BOUND, "{restore_took:?}");
    office.serving.stop().await;
}

/// The language line of 0099 for `language`.
fn language_words(language: &str) -> String {
    format!("Language: talk to the person in {language}:")
}

async fn given_briefing(client: &mut Client, agent_id: &str) -> String {
    let answer = client
        .ask("agent.briefing.get", json!({"agent_id": agent_id}))
        .await;
    answer["result"]["text"].as_str().expect("text").to_owned()
}

/// 0099 SC-002, SC-003, and an office that starts before the first window.
#[tokio::test]
async fn a_change_of_the_language_reaches_a_running_agent_once_and_a_stopped_one_at_its_start() {
    let office = Office::open().await;
    let records = office.records_path().to_path_buf();
    office
        .clis
        .add("claude", &submitting_cli(&records, "running"));
    office
        .clis
        .add("codex", &submitting_cli(&records, "stopped"));
    let mut client = office.client().await;
    let running = client.create_agent(&office, "Ana", "claude", None).await;
    let stopped = client.create_agent(&office, "Bo", "codex", None).await;
    client.start(&running).await;
    client.wait_for_status(&running, "waiting_for_input").await;
    let before_a_window = given_briefing(&mut client, &running).await;
    assert!(!before_a_window.contains("Language: "), "{before_a_window}");

    // The first window reports the system language.
    client.set_setting("system_language", "tr").await;
    let turkish = language_words("Turkish");
    typed_within(&records, "running", &turkish, Instant::now()).await;
    tokio::time::sleep(SETTLE_AFTER_TYPING).await;

    let changed_at = Instant::now();
    client.set_setting("agent_language", "de").await;
    let german = language_words("German");
    let took = typed_within(&records, "running", &german, changed_at).await;
    assert!(took <= UPDATE_BOUND, "{took:?}");

    // The same values again, and another system language under a pick.
    client.set_setting("agent_language", "de").await;
    client.set_setting("system_language", "tr").await;
    client.set_setting("system_language", "fr").await;
    tokio::time::sleep(QUIET_SPAN).await;
    let all_typed = typed(&records, "running");
    assert_eq!(all_typed.matches("Language: ").count(), 2, "{all_typed}");
    assert_eq!(waiting_entries(&mut client, &running).await, 0);

    client.start(&stopped).await;
    client.wait_for_status(&stopped, "waiting_for_input").await;
    let at_start = given_briefing(&mut client, &stopped).await;
    assert!(at_start.contains(&german), "{at_start}");

    // Back to the system language.
    client.set_setting("agent_language", "").await;
    typed_within(
        &records,
        "running",
        &language_words("French"),
        Instant::now(),
    )
    .await;
    office.serving.stop().await;
}

/// A system prompt long enough that a note without it is the shorter text.
const LONG_PROMPT: &str = "Follow the rules of this office in every step of your work, and say \
so when one of them stands in the way. Read before you write, check what you claim, and keep \
what you report short.";
const NOTE_START: &str = "The office changed what you were told (";

/// The briefing section of the agent.
async fn briefing_section(client: &mut Client, agent_id: &str) -> serde_json::Value {
    let view = client
        .ask("agent.briefing.get", json!({"agent_id": agent_id}))
        .await;
    assert_eq!(view["ok"], true, "{view}");
    view["result"].clone()
}

#[tokio::test]
async fn a_change_types_only_what_changed_and_the_section_keeps_the_whole_text() {
    let office = Office::open().await;
    let records = office.records_path().to_path_buf();
    office
        .clis
        .add("claude", &submitting_cli(&records, "member"));
    let mut client = office.client().await;
    let lead = client.create_agent(&office, "Boss", "bash", None).await;
    let member = client.create_agent(&office, "Mia", "claude", None).await;
    place(&office, &lead, Role::Ceo, None);
    let on = client
        .ask(
            "agent.expert_mode.set",
            json!({"agent_id": member, "is_on": true}),
        )
        .await;
    assert_eq!(on["ok"], true, "{on}");
    set_system_prompt(&mut client, &member, LONG_PROMPT).await;
    set_persona(&mut client, &member, "Careful with tests").await;
    client.start(&member).await;
    client.wait_for_status(&member, "waiting_for_input").await;
    let at_start = client.wait_for_given_briefing(&member).await;

    let changed_at = Instant::now();
    place(&office, &member, Role::Lead, Some(&lead));
    typed_within(&records, "member", "Your lead is Boss", changed_at).await;
    let first = typed(&records, "member");
    assert!(first.contains(NOTE_START), "{first}");
    assert!(
        !first.contains("Follow the rules of this office"),
        "{first}"
    );
    assert!(!first.contains("Careful with tests"), "{first}");

    tokio::time::sleep(SETTLE_AFTER_TYPING).await;
    let removed_at = Instant::now();
    set_persona(&mut client, &member, "").await;
    typed_within(&records, "member", "persona: none any more.", removed_at).await;

    tokio::time::sleep(SETTLE_AFTER_TYPING).await;
    let section = briefing_section(&mut client, &member).await;
    let text = section["text"].as_str().expect("text");
    assert!(
        text.contains("Follow the rules of this office"),
        "{section}"
    );
    assert!(text.contains("Your lead is Boss"), "{section}");
    let note = section["note_text"].as_str().expect("note");
    assert!(note.ends_with("persona: none any more."), "{section}");
    assert!(section["noted_at"].is_i64(), "{section}");
    assert_eq!(section["way"], at_start["way"]);
    assert_eq!(section["given_at"], at_start["given_at"]);
    office.serving.stop().await;
}

/// The programs of the three ways that reach a running agent: start
/// instructions, a first prompt, and typed text, because the command passes
/// the option of the first way itself.
const WAYS: [(&str, &str, &str); 3] = [
    ("start", "claude", "start_instructions"),
    ("prompt", "agy", "first_prompt"),
    ("typing", "claude --append-system-prompt Mine", "typed"),
];

/// 0100/FR-009: a pin gives no update, and the next note brings it.
#[tokio::test]
async fn a_changed_pin_queues_nothing_and_comes_with_the_next_change() {
    for (name, command, way) in WAYS {
        let office = Office::open().await;
        let records = office.records_path().to_path_buf();
        let program = command.split(' ').next().expect("program");
        office.clis.add(program, &submitting_cli(&records, name));
        let mut client = office.client().await;
        let project = ok(
            &mut client,
            "project.create",
            json!({"name": "Site", "folder": office.work_path()}),
        )
        .await;
        let project_id = project["id"].as_str().expect("id");
        let database =
            Connection::open(office.serving.office.config.database_path()).expect("database");
        let titles = ["Port of the site".to_owned(), "Branch names".to_owned()];
        let entries = seed(&database, ("project", project_id), &titles, "text");
        let agent = ok(
            &mut client,
            "agent.create",
            json!({"name": "Ana", "command": command, "project_id": project_id,
                   "working_folder": office.work_path()}),
        )
        .await;
        let agent = agent["id"].as_str().expect("id").to_owned();
        client.start(&agent).await;
        client.wait_for_status(&agent, "waiting_for_input").await;
        let at_start = client.wait_for_given_briefing(&agent).await;
        assert_eq!(at_start["way"], way, "{at_start}");
        tokio::time::sleep(SETTLE_AFTER_TYPING).await;
        let typed_before = typed(&records, name);

        for (entry, at) in entries.iter().zip(1..) {
            pin(&database, entry, at);
        }
        tokio::time::sleep(QUIET_SPAN).await;

        assert_eq!(typed(&records, name), typed_before, "{name}");
        assert_eq!(waiting_entries(&mut client, &agent).await, 0);
        let section = briefing_section(&mut client, &agent).await;
        assert_eq!(section["state"], "changed", "{section}");
        assert_eq!(section["delivery"], "next_start", "{section}");

        set_persona(&mut client, &agent, "Careful with tests").await;
        typed_within(&records, name, "Careful with tests", Instant::now()).await;
        let all_typed = typed(&records, name);
        let note = &all_typed[typed_before.len()..];
        assert!(note.starts_with(NOTE_START), "{note}");
        let newest_first = note
            .find("Branch names (id")
            .zip(note.find("Port of the site (id"));
        assert!(
            newest_first.is_some_and(|(newer, older)| newer < older),
            "{note}"
        );
        office.serving.stop().await;
    }
}

/// 0068/FR-004 as 0117 changes it, 0117/SC-004: a running CEO hears of each
/// change of a team in a note about the teams alone, and of a project only with
/// a team in it.
#[tokio::test]
async fn a_running_ceo_hears_of_a_team_that_is_made_renamed_moved_and_deleted() {
    let office = Office::open().await;
    let records = office.records_path().to_path_buf();
    office.clis.add("claude", &submitting_cli(&records, "ceo"));
    let mut client = office.client().await;
    let ceo = client.create_agent(&office, "Boss", "claude", None).await;
    place(&office, &ceo, Role::Ceo, None);
    let id_of = |made: &serde_json::Value| made["id"].as_str().expect("id").to_owned();
    let folder = office.work_path().to_owned();
    // The first project of an office brings the memory part with it (0100).
    let first = json!({"name": "Storefront", "folder": folder});
    let project = id_of(&ok(&mut client, "project.create", first).await);
    client.start(&ceo).await;
    client.wait_for_status(&ceo, "waiting_for_input").await;
    let at_start = client.wait_for_given_briefing(&ceo).await;
    assert!(!at_start.to_string().contains("Your teams"), "{at_start}");

    let second = json!({"name": "Docs", "folder": folder});
    ok(&mut client, "project.create", second).await;
    tokio::time::sleep(QUIET_SPAN).await;
    assert!(
        !typed(&records, "ceo").contains(UPDATE_START),
        "a project without a team is no news for the CEO"
    );

    let team = id_of(&ok(&mut client, "team.create", json!({"name": "Web"})).await);
    let made = "Your teams (1): Web (no project, no lead).";
    typed_within(&records, "ceo", made, Instant::now()).await;
    let changes = [
        (
            "team.rename",
            json!({"team_id": team, "name": "Shop", "expected_name": "Web"}),
            "Your teams (1): Shop (no project, no lead).",
        ),
        (
            "team.move",
            json!({"team_id": team, "project_id": project, "expected_project_id": null}),
            "Your teams (1): Shop (project Storefront, no lead).",
        ),
        (
            "project.rename",
            json!({"project_id": project, "name": "Store", "expected_name": "Storefront"}),
            "Your teams (1): Shop (project Store, no lead).",
        ),
        (
            "team.delete",
            json!({"team_id": team, "confirm": true}),
            "teams: none any more.",
        ),
    ];
    for (request, fields, words) in changes {
        tokio::time::sleep(SETTLE_AFTER_TYPING).await;
        ok(&mut client, request, fields).await;
        typed_within(&records, "ceo", words, Instant::now()).await;
    }

    let notes = typed(&records, "ceo");
    assert_eq!(notes.matches(UPDATE_START).count(), 5, "{notes}");
    assert_eq!(
        notes.matches("what you were told (teams).").count(),
        5,
        "{notes}"
    );
    office.serving.stop().await;
}

/// 0117/FR-001: a new lead shows with its team, in one note with the new
/// direct member.
#[tokio::test]
async fn a_team_that_gets_a_lead_shows_it_to_a_running_ceo_in_one_note() {
    let office = Office::open().await;
    let records = office.records_path().to_path_buf();
    office.clis.add("claude", &submitting_cli(&records, "ceo"));
    let mut client = office.client().await;
    let ceo = client.create_agent(&office, "Boss", "claude", None).await;
    place(&office, &ceo, Role::Ceo, None);
    let team = ok(&mut client, "team.create", json!({"name": "Web"})).await;
    client.start(&ceo).await;
    client.wait_for_status(&ceo, "waiting_for_input").await;
    let at_start = client.wait_for_given_briefing(&ceo).await;
    assert!(
        at_start
            .to_string()
            .contains("Your teams (1): Web (no project, no lead)."),
        "{at_start}"
    );

    ok(
        &mut client,
        "agent.create",
        json!({
            "name": "Ivy",
            "command": "bash",
            "working_folder": office.work_path(),
            "role": {"kind": "lead", "team_id": team["id"]},
        }),
    )
    .await;

    let words = "Your teams (1): Web (no project, lead Ivy).";
    typed_within(&records, "ceo", words, Instant::now()).await;
    let notes = typed(&records, "ceo");
    assert_eq!(notes.matches(UPDATE_START).count(), 1, "{notes}");
    assert!(
        notes.contains("Your direct members (1): Ivy (team lead"),
        "{notes}"
    );
    office.serving.stop().await;
}
