// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! How a `claude` gets a changed briefing when its session continues, and
//! what happens when it refuses the setting (0106/FR-001, FR-003), through a
//! real server and a stand-in CLI.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::json;
use support::fake_cli::{CliShape, FakeClis};
use support::office_client::{Client, Office, wait_for};
use support::session_runs::runs_of;

/// A version whose continued sessions take new start instructions, and one
/// before it.
const NEW_VERSION: &str = "2.1.354";
const OLD_VERSION: &str = "2.1.250";
const BRIEFING_OPTION: &str = "--append-system-prompt";
const SNAPSHOT_OPTION: &str = "--system-prompt-snapshot";
const UPDATE_START: &str = "The office changed what you were told";
const FIRST_PERSONA: &str = "Careful with tests";
const SECOND_PERSONA: &str = "Quick with answers";
/// Two passes of the briefing watch and more than its bound of 2 seconds.
const QUIET_SPAN: Duration = Duration::from_millis(2500);
const QUIET_PERIOD_MS: u64 = 400;
const SHOWN_LIMIT: Duration = Duration::from_secs(60);
const POLL: Duration = Duration::from_millis(50);

struct ClaudeRuns {
    office: Office,
    client: Client,
    agent: String,
}

impl ClaudeRuns {
    /// An agent whose `claude` answers `version` and waits for input.
    async fn open(version: &str) -> Self {
        let office = Office::open_with(FakeClis::new().with_cli_version(version)).await;
        office
            .clis
            .add_session_cli(CliShape::Claude, office.records_path());
        let mut client = office.client().await;
        let agent = client.create_agent(&office, "Ana", "claude", None).await;
        client.start(&agent).await;
        client.wait_for_status(&agent, "waiting_for_input").await;
        Self {
            office,
            client,
            agent,
        }
    }

    async fn set_persona(&mut self, persona: &str) {
        let answer = self
            .client
            .ask(
                "agent.persona.set",
                json!({"agent_id": self.agent, "persona": persona}),
            )
            .await;
        assert_eq!(answer["ok"], true, "{answer}");
    }

    /// Stops the agent and continues its session, once the CLI stored it.
    async fn stop_change_and_continue(&mut self, persona: &str) {
        let session = self.client.sessions(&self.agent).await[0].clone();
        let id = session["cli_session_id"].as_str().expect("id").to_owned();
        let home = self.office.clis.home_folder();
        let transcript = home.join(format!(".claude/projects/fake-project/{id}.jsonl"));
        wait_for("the stored session", || transcript.is_file().then_some(())).await;
        let stopped = self
            .client
            .ask("agent.stop", json!({"agent_id": self.agent}))
            .await;
        assert_eq!(stopped["ok"], true, "{stopped}");
        self.client.wait_for_session_end(&self.agent).await;
        self.set_persona(persona).await;
        let continued = self
            .client
            .ask("session.continue", json!({"session_id": session["id"]}))
            .await;
        assert_eq!(continued["ok"], true, "{continued}");
    }

    async fn typed_in_run(&self, index: usize, words: &str) -> String {
        let records = self.office.records_path().to_path_buf();
        wait_for(words, || {
            let runs = runs_of(&records);
            let typed = runs.get(index)?.typed();
            typed.contains(words).then(|| typed.to_owned())
        })
        .await
    }
}

/// The arguments of the start `index`, one line each and with the briefing,
/// which [`runs_of`] leaves out.
fn whole_arguments(records: &Path, index: usize) -> Option<Vec<String>> {
    let mut files: Vec<_> = fs::read_dir(records)
        .expect("records")
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("args-"))
        .map(|entry| {
            let modified = entry.metadata().and_then(|meta| meta.modified());
            (modified.expect("mtime"), entry.path())
        })
        .collect();
    files.sort();
    let text = fs::read_to_string(&files.get(index)?.1).expect("arguments");
    Some(text.lines().map(str::to_owned).collect())
}

/// SC-004: with no earlier note, a `claude` that takes the new text gets
/// nothing typed, and an older one gets the change once.
#[tokio::test]
async fn a_continued_session_takes_a_changed_briefing_and_only_an_older_claude_gets_it_typed() {
    for (version, takes_new_text) in [(NEW_VERSION, true), (OLD_VERSION, false)] {
        let mut claude = ClaudeRuns::open(version).await;
        let agent = claude.agent.clone();
        claude.client.press_enter(&agent).await;

        claude.stop_change_and_continue(FIRST_PERSONA).await;

        let records = claude.office.records_path().to_path_buf();
        let continued = wait_for("the continued run", || whole_arguments(&records, 1)).await;
        assert!(
            continued.iter().any(|line| line.contains(FIRST_PERSONA)),
            "{version}: the setting holds the new text"
        );
        let snapshot_off = [SNAPSHOT_OPTION.to_owned(), "off".to_owned()];
        assert_eq!(
            continued.windows(2).any(|pair| pair == snapshot_off),
            takes_new_text,
            "{version}: {continued:?}"
        );
        claude
            .client
            .wait_for_status(&agent, "waiting_for_input")
            .await;
        if !takes_new_text {
            claude.typed_in_run(1, FIRST_PERSONA).await;
        }
        tokio::time::sleep(QUIET_SPAN).await;
        let runs = runs_of(&records);
        let typed = runs[1].typed();
        assert_eq!(
            typed.matches(UPDATE_START).count(),
            usize::from(!takes_new_text),
            "{version}: {typed}"
        );
        let section = claude.client.wait_for_given_briefing(&agent).await;
        assert!(section.to_string().contains(FIRST_PERSONA), "{section}");
        claude.office.serving.stop().await;
    }
}

/// The note that stands in the session would contradict the new setting.
#[tokio::test]
async fn a_continued_session_that_got_a_note_before_gets_the_next_change_typed_too() {
    let mut claude = ClaudeRuns::open(NEW_VERSION).await;
    claude.set_persona(FIRST_PERSONA).await;
    claude.typed_in_run(0, FIRST_PERSONA).await;

    claude.stop_change_and_continue(SECOND_PERSONA).await;

    let typed = claude.typed_in_run(1, SECOND_PERSONA).await;
    assert!(typed.contains(UPDATE_START), "{typed}");
    claude.office.serving.stop().await;
}

/// A `claude` that ends with an error when it gets `option`, as one that does
/// not know it. Each start adds a line to `starts`.
fn claude_refusing(records: &Path, option: &str) -> String {
    let folder = records.display();
    format!(
        "for argument in \"$@\"; do\n\
         if [ \"$argument\" = '{option}' ]; then\n\
         echo refused >> {folder}/starts\necho \"error: unknown option '{option}'\"\nexit 1\n\
         fi\ndone\n\
         echo accepted >> {folder}/starts\n\
         echo ready\nstty raw echo -echoctl\ncat >> {folder}/typed"
    )
}

/// SC-005: the start runs once more without the setting, the text is typed,
/// and nothing says that the refused text was given.
#[tokio::test]
async fn a_claude_that_refuses_a_setting_starts_once_more_and_no_record_names_the_refused_text() {
    for option in [BRIEFING_OPTION, SNAPSHOT_OPTION] {
        let clis = FakeClis::new().with_cli_version(NEW_VERSION);
        let office = Office::open_with_quiet_period(clis, QUIET_PERIOD_MS).await;
        let records: PathBuf = office.records_path().to_path_buf();
        office
            .clis
            .add("claude", &claude_refusing(&records, option));
        let mut client = office.client().await;
        let agent = client.create_agent(&office, "Ana", "claude", None).await;

        client.start(&agent).await;

        let section = client.wait_for_given_briefing(&agent).await;
        assert_eq!(section["way"], "typed", "{option}: {section}");
        assert_eq!(
            section["reason"], "claude did not accept the start instructions",
            "{option}"
        );
        let typed = fs::read_to_string(records.join("typed")).expect("typed");
        assert!(typed.contains("You are Ana,"), "{option}: {typed}");
        let starts = fs::read_to_string(records.join("starts")).expect("starts");
        assert_eq!(starts, "refused\naccepted\n", "{option}");
        let actions = client
            .ask("agent.actions", json!({"agent_id": agent}))
            .await;
        assert_eq!(actions["ok"], true, "{actions}");
        assert!(
            !actions.to_string().contains("start_instructions"),
            "{option}: {actions}"
        );
        office.serving.stop().await;
    }
}

/// A person's key keeps the office from starting the run again, and the
/// refused text is still not a given one. The next start does not try the
/// setting again.
#[tokio::test]
async fn a_refused_setting_leaves_no_record_when_the_person_typed_before_the_exit() {
    let clis = FakeClis::new().with_cli_version(NEW_VERSION);
    let office = Office::open_with_quiet_period(clis, QUIET_PERIOD_MS).await;
    let records: PathBuf = office.records_path().to_path_buf();
    let refusing = claude_refusing(&records, BRIEFING_OPTION);
    let waits_for_enter = refusing.replace("exit 1", "read -r line\nexit 1");
    office.clis.add("claude", &waits_for_enter);
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "claude", None).await;
    client.start(&agent).await;
    let starts = || fs::read_to_string(records.join("starts")).unwrap_or_default();
    wait_for("the refusing start", || {
        (starts() == "refused\n").then_some(())
    })
    .await;

    client.press_enter(&agent).await;

    client.wait_for_status(&agent, "failed").await;
    let actions = client
        .ask("agent.actions", json!({"agent_id": agent}))
        .await;
    assert_eq!(actions["ok"], true, "{actions}");
    assert!(
        !actions.to_string().contains("start_instructions"),
        "{actions}"
    );
    let section = client.briefing_section(&agent).await;
    assert!(section["given_at"].is_null(), "{section}");

    client.start(&agent).await;
    let section = client.wait_for_given_briefing(&agent).await;
    assert_eq!(section["way"], "typed", "{section}");
    assert_eq!(starts(), "refused\naccepted\n");
    office.serving.stop().await;
}

/// A `claude` with instructions of its own gets the text typed. When a new
/// session does not show it, the row of the session before, with the same
/// text, does not hide that this one never got it.
#[tokio::test]
async fn a_new_session_that_did_not_show_the_typed_text_says_so_although_the_last_one_got_it() {
    let clis = FakeClis::new().with_cli_version(NEW_VERSION);
    let office = Office::open_with_quiet_period(clis, QUIET_PERIOD_MS).await;
    let typed = office.records_path().join("typed").display().to_string();
    let showing = format!("echo ready\nstty raw echo -echoctl\ncat >> {typed}");
    office.clis.add("claude", &showing);
    let mut client = office.client().await;
    let command = "claude --append-system-prompt mine";
    let agent = client.create_agent(&office, "Ana", command, None).await;
    client.start(&agent).await;
    let first = client.wait_for_given_briefing(&agent).await;
    assert_eq!(first["way"], "typed", "{first}");
    client.ask("agent.stop", json!({"agent_id": agent})).await;
    client.wait_for_status(&agent, "stopped").await;
    let hiding = showing.replace("raw echo", "raw -echo");
    office.clis.add("claude", &hiding);

    client.start(&agent).await;

    let not_shown = "the briefing was typed but did not show at the input line";
    let deadline = Instant::now() + SHOWN_LIMIT;
    loop {
        let section = client.briefing_section(&agent).await;
        if section["reason"] == not_shown {
            break;
        }
        assert!(Instant::now() < deadline, "{section}");
        tokio::time::sleep(POLL).await;
    }
    tokio::time::sleep(QUIET_SPAN).await;
    let section = client.briefing_section(&agent).await;
    assert_eq!(section["reason"], not_shown, "the watch keeps the reason");
    assert!(section["given_at"].is_null(), "{section}");
    office.serving.stop().await;
}
