// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! How an `opencode` gets its briefing: from a file of its own that the inline
//! configuration of the run names, or the next way when the start cannot pass
//! one (0106/FR-002, FR-003), through a real server and a stand-in CLI.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[cfg(target_os = "linux")]
use office_harnessd::bridges::{NotHiddenReason, Protection};
#[cfg(target_os = "linux")]
use office_harnessd::confine::cause::Cause;
use rusqlite::Connection;
use serde_json::{Value, json};
#[cfg(target_os = "linux")]
use support::confine_gate::can_confine;
use support::entries_under;
use support::fake_cli::{CliShape, FakeClis, session_store_body};
use support::office_client::{Client, Office, wait_for};
use support::secret_agents::save;
use support::session_runs::{runs_of, whole_arguments};

const VARIABLE: &str = "OPENCODE_CONFIG_CONTENT";
const CHECKED_VERSION: &str = "2.5.1";
const OLD_VERSION: &str = "2.4.0";
const FIRST_PERSONA: &str = "Careful with tests";
const SECOND_PERSONA: &str = "Quick with answers";
const SECRET_NAME: &str = "API_KEY";
const SECRET_VALUE: &str = "hq7Lm29xZpa1";
const NEXT_SECRET_VALUE: &str = "vb4Nc83wRte6";
const QUIET_PERIOD_MS: u64 = 400;
/// Two passes of the briefing watch and more than its bound of 2 seconds.
const QUIET_SPAN: Duration = Duration::from_millis(2500);

/// An office whose `opencode` answers `version`. Each own command of the
/// program adds the inline configuration that it got to `own-commands`.
async fn open_office(version: &str) -> Office {
    let clis = FakeClis::new().with_cli_version(version);
    let office = Office::open_with_quiet_period(clis, QUIET_PERIOD_MS).await;
    let records = office.records_path();
    let body = session_store_body(CliShape::Opencode, records);
    let own_commands = format!(
        "case \"$1\" in session|api) printf '%s\\n' \"${{{VARIABLE}-none}}\" >> '{}';; esac\n",
        records.join("own-commands").display()
    );
    office
        .clis
        .add("opencode", &format!("{own_commands}{body}"));
    office
}

async fn started(client: &mut Client, office: &Office, name: &str, command: &str) -> String {
    let agent = client.create_agent(office, name, command, None).await;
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

/// The inline configuration of the start `index`, once it is recorded.
async fn configuration(records: &Path, index: usize) -> Option<Value> {
    let text = wait_for("the environment of the start", || {
        let runs = runs_of(records);
        let run = runs.get(index)?;
        run.variable("PATH")?;
        Some(run.variable(VARIABLE).map(str::to_owned))
    })
    .await;
    text.map(|text| serde_json::from_str(&text).expect("a JSON object"))
}

/// The instructions file of the start `index`: the last entry.
async fn instructions_file(records: &Path, index: usize) -> PathBuf {
    let configuration = configuration(records, index).await.expect("configuration");
    let entries = configuration["instructions"].as_array().expect("entries");
    PathBuf::from(entries.last().and_then(Value::as_str).expect("a path"))
}

fn folder_of(office: &Office) -> PathBuf {
    office.serving.office.config.instructions_folder_path()
}

fn files_in(folder: &Path) -> usize {
    fs::read_dir(folder).expect("the folder").count()
}

/// SC-001, SC-004, US2/S1: the file holds the text of each start, and nothing
/// of it is typed or stands on the command line. PB-1: no file of the program
/// or of the project changes.
#[tokio::test]
async fn an_opencode_reads_its_briefing_from_a_file_that_goes_with_its_session() {
    let office = open_office(CHECKED_VERSION).await;
    let records = office.records_path().to_path_buf();
    let xdg_folders = office.clis.xdg_folders();
    let watched: Vec<&Path> = xdg_folders
        .iter()
        .map(PathBuf::as_path)
        .chain([Path::new(office.work_path())])
        .collect();
    let before = entries_under(&watched);
    let mut client = office.client().await;
    let agent = started(&mut client, &office, "Ana", "opencode --model p/m").await;

    let file = instructions_file(&records, 0).await;
    assert_eq!(file.parent(), Some(folder_of(&office).as_path()));
    let section = client.wait_for_given_briefing(&agent).await;
    assert_eq!(section["way"], "start_instructions", "{section}");
    assert_eq!(fs::read_to_string(&file).expect("file"), section["text"]);
    assert_eq!(
        configuration(&records, 0).await.expect("one")["model"],
        "p/m"
    );
    let arguments = whole_arguments(&records, 0).expect("arguments").join("\n");
    assert!(!arguments.contains("You are"), "{arguments}");
    assert_eq!(arguments.matches("--standalone").count(), 1);
    assert_eq!(runs_of(&records)[0].typed(), "");
    assert_eq!(entries_under(&watched), before);

    client.press_enter(&agent).await;
    wait_for("the stored session", || {
        runs_of(&records)[0].cli_session_id.clone()
    })
    .await;
    let session = client.sessions(&agent).await[0].clone();
    client.ask("agent.stop", json!({"agent_id": agent})).await;
    client.wait_for_session_end(&agent).await;
    assert!(!file.exists(), "the file of an ended session is gone");
    set_persona(&mut client, &agent, FIRST_PERSONA).await;

    let continued = client
        .ask("session.continue", json!({"session_id": session["id"]}))
        .await;

    assert_eq!(continued["ok"], true, "{continued}");
    let second = instructions_file(&records, 1).await;
    assert_ne!(second, file);
    let text = fs::read_to_string(&second).expect("file");
    assert!(text.contains(FIRST_PERSONA), "{text}");
    tokio::time::sleep(QUIET_SPAN).await;
    assert_eq!(runs_of(&records)[1].typed(), "");
    office.serving.stop().await;
    assert!(!second.exists(), "a server that stops leaves no file");
}

/// US2/S2: two agents in one folder have a file each, with their own text.
#[tokio::test]
async fn two_opencode_agents_get_a_file_each() {
    let office = open_office(CHECKED_VERSION).await;
    let records = office.records_path().to_path_buf();
    let mut client = office.client().await;
    for name in ["Ana", "Bo"] {
        started(&mut client, &office, name, "opencode").await;
    }

    for (index, own, other) in [(0, "Ana", "Bo"), (1, "Bo", "Ana")] {
        let text = fs::read_to_string(instructions_file(&records, index).await).expect("file");
        assert!(text.contains(&format!("You are {own},")), "{text}");
        assert!(!text.contains(&format!("You are {other},")), "{text}");
    }
    assert_eq!(files_in(&folder_of(&office)), 2);
    office.serving.stop().await;
}

/// 0096 with 0106/FR-002: the value leaves the file of a running session with
/// the change of the secret.
#[tokio::test]
async fn a_saved_secret_leaves_the_file_of_a_running_session() {
    let office = open_office(CHECKED_VERSION).await;
    let records = office.records_path().to_path_buf();
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "opencode", None).await;
    set_persona(&mut client, &agent, &format!("Keep {SECRET_VALUE} safe.")).await;
    client.start(&agent).await;
    let file = instructions_file(&records, 0).await;
    let text = || fs::read_to_string(&file).expect("file");
    assert!(text().contains(SECRET_VALUE));

    let saved = save(&mut client, SECRET_NAME, SECRET_VALUE).await;

    assert_eq!(saved["ok"], true, "{saved}");
    assert!(!text().contains(SECRET_VALUE));
    assert!(text().contains(&format!("[secret {SECRET_NAME}]")));
    office.serving.stop().await;
}

/// A running file that cannot be rewritten keeps the secret from changing.
#[tokio::test]
async fn a_file_that_cannot_be_rewritten_fails_the_save_of_the_secret() {
    let office = open_office(CHECKED_VERSION).await;
    let records = office.records_path().to_path_buf();
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "opencode", None).await;
    let persona = format!("Keep {SECRET_VALUE} safe.");
    set_persona(&mut client, &agent, &persona).await;
    client.start(&agent).await;
    let file = instructions_file(&records, 0).await;
    fs::remove_file(&file).expect("removed");
    std::os::unix::fs::symlink("elsewhere", &file).expect("link");

    let saved = save(&mut client, SECRET_NAME, SECRET_VALUE).await;

    assert_eq!(saved["ok"], false, "{saved}");
    assert!(!saved.to_string().contains(SECRET_VALUE), "{saved}");
    let agents = client.ask("agent.list", json!({})).await;
    assert_eq!(agents["result"][0]["persona"], persona, "{agents}");
    office.serving.stop().await;
}

/// The agent `Ana` that runs with both values in its persona, and its file.
async fn started_with_values(office: &Office, client: &mut Client) -> PathBuf {
    let agent = client.create_agent(office, "Ana", "opencode", None).await;
    let persona = format!("Keep {SECRET_VALUE} and {NEXT_SECRET_VALUE} safe.");
    set_persona(client, &agent, &persona).await;
    client.start(&agent).await;
    instructions_file(office.records_path(), 0).await
}

async fn stored_persona(client: &mut Client) -> String {
    let agents = client.ask("agent.list", json!({})).await;
    let persona = agents["result"][0]["persona"].as_str();
    persona.expect("a persona").to_owned()
}

/// A replaced secret takes its new value out of the file, as a save does. A
/// deleted one brings no value back; its value left the file before.
#[tokio::test]
async fn a_replaced_or_deleted_secret_leaves_no_value_in_the_file_of_a_running_session() {
    let office = open_office(CHECKED_VERSION).await;
    let mut client = office.client().await;
    let file = started_with_values(&office, &mut client).await;
    let text = || fs::read_to_string(&file).expect("file");
    save(&mut client, SECRET_NAME, SECRET_VALUE).await;
    assert!(text().contains(NEXT_SECRET_VALUE));

    let replaced = save(&mut client, SECRET_NAME, NEXT_SECRET_VALUE).await;

    assert_eq!(replaced["ok"], true, "{replaced}");
    let placeholders = format!("Keep [secret {SECRET_NAME}] and [secret {SECRET_NAME}] safe.");
    assert!(text().contains(&placeholders), "{}", text());

    let deleted = client
        .ask("secret.delete", json!({"name": SECRET_NAME}))
        .await;

    assert_eq!(deleted["ok"], true, "{deleted}");
    assert!(text().contains(&placeholders), "{}", text());
    office.serving.stop().await;
}

/// The files change before the stored texts, so they must go back when the
/// database refuses: file and stored text say the same, and a later save works.
#[tokio::test]
async fn a_database_that_refuses_the_texts_puts_the_file_back() {
    let office = open_office(CHECKED_VERSION).await;
    let mut client = office.client().await;
    let file = started_with_values(&office, &mut client).await;
    let text = || fs::read_to_string(&file).expect("file");
    let before = text();
    let database = Connection::open(office.serving.office.config.database_path()).expect("db");
    database
        .execute_batch(
            "CREATE TRIGGER refuse_persona BEFORE UPDATE OF persona ON agent_agents \
             BEGIN SELECT RAISE(ABORT, 'refused by the test'); END;",
        )
        .expect("trigger");

    let refused = save(&mut client, SECRET_NAME, SECRET_VALUE).await;

    assert_eq!(refused["ok"], false, "{refused}");
    assert_eq!(text(), before);
    assert!(stored_persona(&mut client).await.contains(SECRET_VALUE));

    database
        .execute_batch("DROP TRIGGER refuse_persona;")
        .expect("no trigger");
    let saved = save(&mut client, SECRET_NAME, SECRET_VALUE).await;
    assert_eq!(saved["ok"], true, "{saved}");
    assert!(!text().contains(SECRET_VALUE));
    assert!(!stored_persona(&mut client).await.contains(SECRET_VALUE));
    office.serving.stop().await;
}

/// The program starts once both files are there, reads its own, lists the
/// folder, and tries every file of it by its path.
#[cfg(target_os = "linux")]
fn curious_body(records: &Path, folder: &Path) -> String {
    let (records, folder) = (records.display(), folder.display());
    format!(
        "own=$(printf '%s' \"${VARIABLE}\" | sed 's/.*\"\\([^\"]*\\.md\\)\".*/\\1/')\n\
         echo ready\n\
         until [ -e '{records}/paths' ]; do sleep 0.05; done\n\
         {{\n\
         echo \"own=${{own##*/}}\"\n\
         echo \"list=$(ls -A '{folder}')\"\n\
         while read -r path; do cat \"$path\" >/dev/null 2>&1 && echo \"read=${{path##*/}}\"; done < '{records}/paths'\n\
         }} > \"{records}/part-$unique\"\n\
         mv \"{records}/part-$unique\" \"{records}/seen-$unique\"\n\
         sleep 60"
    )
}

/// Security of FR-002 through a whole server: two hidden sessions, and
/// neither lists or reads the file of the other.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn two_hidden_opencode_agents_see_their_own_file_alone() {
    if !can_confine() {
        return;
    }
    let office = open_office(CHECKED_VERSION).await;
    let records = office.records_path().to_path_buf();
    let folder = folder_of(&office);
    office
        .clis
        .add("opencode", &curious_body(&records, &folder));
    let mut client = office.client().await;
    for name in ["Ana", "Bo"] {
        started(&mut client, &office, name, "opencode").await;
    }
    let paths: Vec<String> = fs::read_dir(&folder)
        .expect("the folder")
        .flatten()
        .map(|entry| format!("{}\n", entry.path().display()))
        .collect();
    assert_eq!(paths.len(), 2);
    let protections = office.serving.office.services.confinement.running();
    assert_eq!(protections.len(), 2);
    for (_, protection) in protections {
        assert_eq!(protection, Protection::Hidden);
    }

    fs::write(records.join("paths.part"), paths.concat()).expect("paths");
    fs::rename(records.join("paths.part"), records.join("paths")).expect("paths");

    let seen = wait_for("what both sessions saw", || {
        let seen: Vec<String> = fs::read_dir(&records)
            .ok()?
            .flatten()
            .filter(|entry| entry.file_name().to_string_lossy().starts_with("seen-"))
            .filter_map(|entry| fs::read_to_string(entry.path()).ok())
            .collect();
        (seen.len() == 2).then_some(seen)
    })
    .await;
    assert_ne!(seen[0], seen[1]);
    for text in seen {
        let own = text
            .lines()
            .next()
            .and_then(|line| line.strip_prefix("own="))
            .expect("the own file");
        assert_eq!(text, format!("own={own}\nlist={own}\nread={own}\n"));
    }
    office.serving.stop().await;
}

/// A folder that cannot be made cannot be covered, and one made later would
/// show in the session, so the session is not called hidden (0106/FR-002).
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_session_without_the_folder_of_the_files_is_not_called_hidden() {
    if !can_confine() {
        return;
    }
    let office = open_office(CHECKED_VERSION).await;
    let folder = folder_of(&office);
    if folder.exists() {
        fs::remove_dir(&folder).expect("an empty folder");
    }
    fs::write(&folder, "no folder").expect("a file in its place");
    let mut client = office.client().await;

    started(&mut client, &office, "Ana", "opencode").await;

    let protections = office.serving.office.services.confinement.running();
    let shown: Vec<Protection> = protections.into_iter().map(|(_, shown)| shown).collect();
    assert_eq!(
        shown,
        [Protection::NotHidden(NotHiddenReason::SystemRefuses(
            Cause::FolderNotFound
        ))]
    );
    office.serving.stop().await;
}

/// The program is there for the check of its version and gone after it.
#[tokio::test]
async fn a_program_that_cannot_be_started_leaves_no_file() {
    let office = Office::open_without_hiding(FakeClis::new()).await;
    let records = office.records_path().to_path_buf();
    office.clis.add_raw(
        "opencode",
        &format!(
            "if [ \"$1\" = --version ] && [ -e '{records}/armed' ]; then\n\
             rm \"$0\"; echo asked >> '{records}/asked'\n\
             fi\n\
             echo '{CHECKED_VERSION}'",
            records = records.display(),
        ),
    );
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "opencode", None).await;
    fs::write(records.join("armed"), "").expect("signal");

    let session = client.start(&agent).await;

    assert_eq!(client.status_of(&agent).await, "failed", "{session}");
    let exit_result = session["exit_result"].as_str().expect("exit result");
    assert!(exit_result.starts_with("spawn-error: "), "{exit_result}");
    let asked = fs::read_to_string(records.join("asked")).expect("the version check");
    assert_eq!(asked, "asked\n");
    assert_eq!(files_in(&folder_of(&office)), 0);
    office.serving.stop().await;
}

/// SC-005, US3/S2 and the refusals of FR-002: the text is typed and never on
/// the command line, the section says why, and no file is made.
#[tokio::test]
async fn an_opencode_that_cannot_take_a_file_gets_the_text_typed_with_the_reason() {
    let too_old = "opencode did not answer version 2.5.1 or later";
    let no_own_server = "The command names a server, switches the own server off, holds --, \
                         or starts a subcommand, so the run may share its server";
    let unreadable = "The office cannot add its file to the inline configuration of opencode";
    for (version, command, inline, reason) in [
        (OLD_VERSION, "opencode", "{}", too_old),
        (
            CHECKED_VERSION,
            "opencode --server http://127.0.0.1:1",
            "{}",
            no_own_server,
        ),
        (
            CHECKED_VERSION,
            "opencode --no-standalone",
            "{}",
            no_own_server,
        ),
        (CHECKED_VERSION, "opencode", "no object", unreadable),
    ] {
        let office = open_office(version).await;
        let records = office.records_path().to_path_buf();
        let mut client = office.client().await;
        let additions = json!({"env": [{"name": VARIABLE, "value": inline}]});
        let agent = client
            .create_agent(&office, "Ana", command, Some(additions))
            .await;

        client.start(&agent).await;

        let section = client.wait_for_given_briefing(&agent).await;
        assert_eq!(section["way"], "typed", "{section}");
        assert_eq!(section["reason"], reason, "{section}");
        let arguments = whole_arguments(&records, 0).expect("arguments");
        assert!(
            !arguments
                .iter()
                .any(|argument| argument == "--prompt" || argument.contains("You are Ana")),
            "{arguments:?}"
        );
        let run = &runs_of(&records)[0];
        assert_eq!(run.variable(VARIABLE), Some(inline));
        assert_eq!(files_in(&folder_of(&office)), 0);
        office.serving.stop().await;
    }
}

/// SC-005 and US3/S1: a program that names the file in its error starts once
/// more without it, the text is typed, and nothing says that it was given.
#[tokio::test]
async fn an_opencode_that_refuses_the_file_starts_once_more_and_gets_the_text_typed() {
    let office = open_office(CHECKED_VERSION).await;
    let records = office.records_path().to_path_buf();
    let folder = records.display();
    office.clis.add(
        "opencode",
        &format!(
            "case \"${VARIABLE}\" in *instructions*)\n\
             echo refused >> {folder}/starts\n\
             echo \"error: cannot use ${VARIABLE}\"\nexit 1;;\nesac\n\
             echo accepted >> {folder}/starts\n\
             echo ready\nstty raw echo -echoctl\ncat >> {folder}/typed"
        ),
    );
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "opencode", None).await;

    client.start(&agent).await;

    let section = client.wait_for_given_briefing(&agent).await;
    assert_eq!(section["way"], "typed", "{section}");
    assert_eq!(
        section["reason"],
        "opencode did not accept the start instructions"
    );
    let typed = fs::read_to_string(records.join("typed")).expect("typed");
    assert!(typed.contains("You are Ana,"), "{typed}");
    let starts = fs::read_to_string(records.join("starts")).expect("starts");
    assert_eq!(starts, "refused\naccepted\n");
    assert_eq!(files_in(&folder_of(&office)), 0);
    let actions = client
        .ask("agent.actions", json!({"agent_id": agent}))
        .await;
    assert!(
        !actions.to_string().contains("start_instructions"),
        "{actions}"
    );
    office.serving.stop().await;
}

/// The own commands of the program, such as the one that sets a title, never
/// get the configuration of a run: it names the text of an agent.
#[tokio::test]
async fn the_title_command_gets_no_part_of_the_configuration_of_the_run() {
    let office = open_office(CHECKED_VERSION).await;
    let records = office.records_path().to_path_buf();
    let mut client = office.client().await;
    let agent = started(&mut client, &office, "Ana", "opencode").await;
    client.press_enter(&agent).await;
    wait_for("the stored session", || {
        runs_of(&records)[0].cli_session_id.clone()
    })
    .await;

    let renamed = client
        .ask(
            "session.rename",
            json!({"agent_id": agent, "name": SECOND_PERSONA}),
        )
        .await;

    assert_eq!(renamed["ok"], true, "{renamed}");
    let configurations = wait_for("the title command", || {
        fs::read_to_string(records.join("own-commands")).ok()
    })
    .await;
    assert!(
        configurations.lines().all(|line| line == "none"),
        "{configurations}"
    );
    office.serving.stop().await;
}
