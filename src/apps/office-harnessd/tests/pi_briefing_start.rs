// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! How a `pi` gets its briefing: as a setting of its start, or typed when the
//! start cannot take the setting (0106/FR-003, 0068/A1), through a real server
//! and a stand-in CLI.

mod support;

use std::fs;
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};
use support::fake_cli::{CliShape, FakeClis, PiScript, cli_refusing};
use support::office_client::{Client, Office, wait_for};
use support::session_runs::{runs_of, whole_arguments};

const BRIEFING_OPTION: &str = "--append-system-prompt";
const OLD_VERSION: &str = "1.9.0";
const UPDATE_START: &str = "The office changed what you were told";
const BRIEFING_START: &str = "You are Ana,";
const FIRST_PERSONA: &str = "Careful with tests";
const SECOND_PERSONA: &str = "Quick with answers";
const QUIET_PERIOD_MS: u64 = 400;
/// Two passes of the briefing watch and more than its bound of 2 seconds.
const QUIET_SPAN: Duration = Duration::from_millis(2500);

/// An office whose `pi` answers `version`, or the newest one that the office
/// checked.
async fn open_office(version: Option<&str>) -> Office {
    let clis = version.map_or_else(FakeClis::new, |version| {
        FakeClis::new().with_cli_version(version)
    });
    let office = Office::open_with_quiet_period(clis, QUIET_PERIOD_MS).await;
    office
        .clis
        .add_pi_cli(office.records_path(), &PiScript::default());
    office
}

async fn started(client: &mut Client, office: &Office, command: &str) -> String {
    let agent = client.create_agent(office, "Ana", command, None).await;
    client.start(&agent).await;
    client.wait_for_status(&agent, "waiting_for_input").await;
    agent
}

async fn set_persona(client: &mut Client, agent: &str, persona: &str) {
    let answer = client
        .ask(
            "agent.persona.set",
            json!({"agent_id": agent, "persona": persona}),
        )
        .await;
    assert_eq!(answer["ok"], true, "{answer}");
}

async fn typed_in_run(records: &Path, index: usize, words: &str) -> String {
    wait_for(words, || {
        let runs = runs_of(records);
        let typed = runs.get(index)?.typed.clone()?;
        typed.contains(words).then_some(typed)
    })
    .await
}

fn typed_so_far(records: &Path, index: usize) -> String {
    runs_of(records)[index].typed.clone().unwrap_or_default()
}

fn setting_text(records: &Path, index: usize) -> Option<String> {
    let arguments = whole_arguments(records, index).expect("a start");
    let at = arguments
        .iter()
        .position(|argument| argument == BRIEFING_OPTION)?;
    Some(arguments[at + 1..].join("\n"))
}

async fn continue_session(client: &mut Client, agent: &str, session: &Value) {
    let continued = client
        .ask("session.continue", json!({"session_id": session["id"]}))
        .await;
    assert_eq!(continued["ok"], true, "{continued}");
    client.wait_for_status(agent, "waiting_for_input").await;
}

/// SC-001 and SC-004: the setting holds the text of each start, and nothing
/// is typed.
#[tokio::test]
async fn a_pi_gets_its_briefing_as_a_setting_and_a_continued_session_takes_the_new_text() {
    let office = open_office(None).await;
    let records = office.records_path().to_path_buf();
    let mut client = office.client().await;
    let agent = started(&mut client, &office, "pi").await;
    let section = client.wait_for_given_briefing(&agent).await;
    assert_eq!(section["way"], "start_instructions", "{section}");
    assert_eq!(typed_so_far(&records, 0), "");
    let first = setting_text(&records, 0).expect("the setting");
    assert!(first.contains(BRIEFING_START), "{first}");
    client.press_enter(&agent).await;
    wait_for("the stored session", || {
        runs_of(&records)[0].cli_session_id.clone()
    })
    .await;
    let session = client.sessions(&agent).await[0].clone();
    client.ask("agent.stop", json!({"agent_id": agent})).await;
    client.wait_for_session_end(&agent).await;
    set_persona(&mut client, &agent, FIRST_PERSONA).await;

    continue_session(&mut client, &agent, &session).await;

    let second = setting_text(&records, 1).expect("the setting");
    assert!(second.contains(FIRST_PERSONA), "{second}");
    tokio::time::sleep(QUIET_SPAN).await;
    assert_eq!(typed_so_far(&records, 1), "");
    let section = client.wait_for_given_briefing(&agent).await;
    assert!(section.to_string().contains(FIRST_PERSONA), "{section}");
    office.serving.stop().await;
}

/// SC-002: a change reaches a running `pi` as one note.
#[tokio::test]
async fn a_change_reaches_a_running_pi_as_one_typed_note() {
    let office = open_office(None).await;
    let records = office.records_path().to_path_buf();
    let mut client = office.client().await;
    let agent = started(&mut client, &office, "pi").await;
    client.wait_for_given_briefing(&agent).await;

    set_persona(&mut client, &agent, SECOND_PERSONA).await;

    typed_in_run(&records, 0, SECOND_PERSONA).await;
    tokio::time::sleep(QUIET_SPAN).await;
    let typed = typed_so_far(&records, 0);
    assert_eq!(typed.matches(UPDATE_START).count(), 1, "{typed}");
    assert!(!typed.contains(BRIEFING_START), "{typed}");
    office.serving.stop().await;
}

/// SC-005 and D5: a version before the checked one, a command that keeps the
/// options of the office away, and a file of the person that the option would
/// switch off.
#[tokio::test]
async fn a_pi_that_cannot_take_the_setting_gets_the_text_typed_with_the_reason() {
    let own_file = "The start option would keep pi from reading its own APPEND_SYSTEM.md";
    let no_option = "The command chooses its own session or holds --, so the office adds no option";
    let too_old = "pi did not answer version 1.10.0 or later";
    for (version, command, has_own_file, reason) in [
        (Some(OLD_VERSION), "pi", false, too_old),
        (None, "pi --no-session", false, no_option),
        (None, "pi", true, own_file),
    ] {
        let office = open_office(version).await;
        let records = office.records_path().to_path_buf();
        if has_own_file {
            let folder = office.clis.home_folder().join(".pi/agent");
            fs::create_dir_all(&folder).expect("the folder of pi");
            fs::write(folder.join("APPEND_SYSTEM.md"), "Mine").expect("the file");
        }
        let mut client = office.client().await;
        let agent = started(&mut client, &office, command).await;

        typed_in_run(&records, 0, BRIEFING_START).await;

        assert_eq!(setting_text(&records, 0), None, "{reason}");
        let section = client.wait_for_given_briefing(&agent).await;
        assert_eq!(section["way"], "typed", "{section}");
        assert_eq!(section["reason"], reason, "{section}");
        office.serving.stop().await;
    }
}

/// SC-005: the start runs once more without the setting, the text is typed,
/// and nothing says that the refused text was given.
#[tokio::test]
async fn a_pi_that_refuses_the_setting_starts_once_more_and_gets_the_text_typed() {
    let clis = FakeClis::new().with_cli_version("1.10.0");
    let office = Office::open_with_quiet_period(clis, QUIET_PERIOD_MS).await;
    let records = office.records_path().to_path_buf();
    office.clis.add(
        CliShape::Pi.program(),
        &cli_refusing(&records, BRIEFING_OPTION),
    );
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "pi", None).await;

    client.start(&agent).await;

    let section = client.wait_for_given_briefing(&agent).await;
    assert_eq!(section["way"], "typed", "{section}");
    assert_eq!(
        section["reason"],
        "pi did not accept the start instructions"
    );
    let typed = fs::read_to_string(records.join("typed")).expect("typed");
    assert!(typed.contains(BRIEFING_START), "{typed}");
    let starts = fs::read_to_string(records.join("starts")).expect("starts");
    assert_eq!(starts, "refused\naccepted\n");
    let actions = client
        .ask("agent.actions", json!({"agent_id": agent}))
        .await;
    assert!(
        !actions.to_string().contains("start_instructions"),
        "{actions}"
    );
    office.serving.stop().await;
}
