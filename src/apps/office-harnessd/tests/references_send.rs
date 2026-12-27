// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The references of a tray sent to an agent through a real server (0091,
//! T10): the one typed line in the form of the CLI, the delivery conditions of
//! 0012, the outcomes with their reasons, the refusals that reach the CLI with
//! no byte, the person-only request, and the kept entry across a restart. The
//! agents are stub CLIs that keep what is typed to them and wait for a marker
//! file before they show their input line.

mod support;

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use hierarchy_application::commands::send_directive::{Origin, Sender};
use hierarchy_application::common::ports::PersonMessageOutcomes;
use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use support::fake_cli::FakeClis;
use support::kept_lab::{Lab, Record, assert_nothing, entry};
use support::office_client::{Client, Leave, Office, error_text, recording_body, wait_for};

const SEND: &str = "agent.references.send";
const SETTLED: &str = "agent.references.settled";
const RECORD_ACTION: &str = "references";
const AGENT_NAME: &str = "Member";
const MESSAGE: &str = "please look";
const NOTE: &str = "the loop";
const FULL_COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";
const CLAUDE_LINE: &str = "please look References: @src/a.rs#L3-9 note: the loop; @src/b.rs#L5; src/c.rs:2-4 (old side, last commit 0123456)";
const GENERIC_LINE: &str = "please look References: src/a.rs:3-9 note: the loop; src/b.rs:5; src/c.rs:2-4 (old side, last commit 0123456)";
const MESSAGE_LIMIT: usize = 8_192;
const QUEUE_LIMIT: usize = 20;
const REFERENCES_LIMIT: usize = 50;
const NOT_SHOWN_REASON: &str = "the text did not show at the input line";
const WITHDRAWN_REASON: &str = "withdrawn by the person";
const QUEUE_FULL_REASON: &str = "the queue of Member is full: 20 directives wait";
const NOT_RUNNING_REASON: &str = "The agent does not run.";
/// How long a test watches a terminal to see that nothing more arrives.
const NOTHING_MORE_WAIT: Duration = Duration::from_millis(1500);
/// One minute of the idle setting; 5 minutes pass in half a second.
const MINUTE: Duration = Duration::from_millis(100);
const TICK: Duration = Duration::from_millis(50);
const CHECK_PERIOD: Duration = Duration::from_secs(2);
const IDLE_MINUTES: &str = "5";
const LONG_IDLE_MINUTES: &str = "1440";
const OUTCOME_LIMIT: Duration = Duration::from_secs(60);

/// A run that works until the marker `go` exists, then shows its input line
/// and keeps what is typed to it.
const WORKS_THEN_TAKES_THE_LINE: &str = "R=RECORDS\nwhile [ ! -e \"$R/go\" ]; do n=$((n+1)); echo tick $n; sleep 0.1; done\necho ready; stty raw echo; cat >> \"$R/typed\"\n";

/// A run that shows a yes-or-no question until `go` exists, notes what
/// reached it meanwhile, then clears the question and shows its input line.
const QUESTION_THEN_TAKES_THE_LINE: &str = "R=RECORDS\nprintf 'Do you want to proceed? (y/n)\\n'\nwhile [ ! -e \"$R/go\" ]; do sleep 0.1; done\nstty raw -echo min 0 time 1\ndd bs=1024 count=1 of=\"$R/early\" 2>/dev/null\nstty raw echo min 1 time 0\nprintf '\\033[2J\\033[H> '\ncat >> \"$R/typed\"\n";

/// A run whose terminal does not echo, so a typed text cannot show.
const DOES_NOT_ECHO: &str = "R=RECORDS\necho ready; stty raw -echo; cat >> \"$R/typed\"\n";

/// An office with a client of the person, a second client that only listens
/// for events, and one running agent.
struct World {
    office: Office,
    client: Client,
    watcher: Client,
    agent: String,
}

impl World {
    /// An agent whose command is `program` and whose CLI follows `body`.
    async fn open(program: &str, body: &str) -> Self {
        let office = Box::pin(Office::open_with(FakeClis::new())).await;
        office.clis.add(program, &with_records(&office, body));
        Self::start_agent(office, program).await
    }

    async fn start_agent(office: Office, program: &str) -> Self {
        let mut client = office.client().await;
        let watcher = office.client().await;
        let agent = client
            .create_agent(&office, AGENT_NAME, program, None)
            .await;
        client.start(&agent).await;
        Self {
            office,
            client,
            watcher,
            agent,
        }
    }

    fn typed_path(&self) -> PathBuf {
        self.office.records_path().join("typed")
    }

    fn typed(&self) -> String {
        fs::read_to_string(self.typed_path()).unwrap_or_default()
    }

    /// Lets the stub show its input line.
    fn release(&self) {
        fs::write(self.office.records_path().join("go"), "").expect("marker");
    }

    async fn send(&mut self, message: Option<&str>, references: &[Value]) -> Value {
        let fields = send_fields(&self.agent, message, references);
        self.client.ask(SEND, fields).await
    }

    /// Sends the tray of three and expects it to be taken.
    async fn send_tray(&mut self) -> String {
        let answer = self.send(Some(MESSAGE), &tray_of_three()).await;
        assert_eq!(answer["ok"], true, "{answer}");
        answer["result"]["entry_id"]
            .as_str()
            .expect("entry id")
            .to_owned()
    }

    async fn wait_for_typed_line(&self) -> String {
        wait_for("the typed line", || {
            Some(self.typed()).filter(|typed| typed.ends_with('\r'))
        })
        .await
    }

    /// The next `agent.references.settled` event of the agent.
    async fn settled(&mut self) -> Value {
        let event = tokio::time::timeout(OUTCOME_LIMIT, self.watcher.next_event(SETTLED))
            .await
            .expect("an outcome within the limit");
        assert_eq!(event["agent_id"], json!(self.agent), "{event}");
        event
    }

    /// The details of the references records of the agent, oldest first.
    async fn details(&mut self) -> Vec<String> {
        let answer = self
            .client
            .ask("agent.actions", json!({"agent_id": self.agent}))
            .await;
        answer["result"]
            .as_array()
            .expect("entries")
            .iter()
            .filter(|entry| entry["action"] == RECORD_ACTION)
            .map(|entry| {
                assert_eq!(entry["actor"], "user", "{entry}");
                entry["detail"].as_str().expect("detail").to_owned()
            })
            .collect()
    }

    async fn waiting_entries(&mut self) -> Vec<Value> {
        let listed = self
            .client
            .ask("directive.waiting.list", json!({"agent_id": self.agent}))
            .await;
        listed["result"]["entries"]
            .as_array()
            .expect("entries")
            .clone()
    }

    async fn stop(self) {
        Box::pin(self.office.serving.stop()).await;
    }
}

fn with_records(office: &Office, body: &str) -> String {
    body.replace("RECORDS", &office.records_path().display().to_string())
}

fn reference(path: &str, first: u32, last: u32) -> Value {
    json!({
        "path": path,
        "side": "new",
        "source": "file",
        "first": first,
        "last": last,
        "note": null,
        "commit": null,
    })
}

/// A tray of three: one with a note, one of the old side of the last commit.
fn tray_of_three() -> Vec<Value> {
    let mut noted = reference("src/a.rs", 3, 9);
    noted["note"] = json!(NOTE);
    let mut old = reference("src/c.rs", 2, 4);
    old["side"] = json!("old");
    old["source"] = json!("since_last_commit");
    old["commit"] = json!(FULL_COMMIT);
    vec![noted, reference("src/b.rs", 5, 5), old]
}

fn send_fields(agent: &str, message: Option<&str>, references: &[Value]) -> Value {
    json!({"agent_id": agent, "message": message, "references": references})
}

// SC-005: one typed and submitted line, in the form of the CLI, only while
// the stub waits at its input line.
async fn a_tray_is_typed_once_when_the_stub_waits(program: &str, expected: &str) {
    let mut world = Box::pin(World::open(program, WORKS_THEN_TAKES_THE_LINE)).await;
    world.client.wait_for_status(&world.agent, "working").await;

    let entry_id = world.send_tray().await;

    tokio::time::sleep(NOTHING_MORE_WAIT).await;
    assert_eq!(world.typed(), "", "nothing is typed while the stub works");
    world.release();
    let typed = world.wait_for_typed_line().await;
    assert_eq!(typed, format!("{expected}\r"));
    let settled = world.settled().await;
    assert_eq!(settled["entry_id"], json!(entry_id), "{settled}");
    assert_eq!(settled["outcome"], "submitted", "{settled}");
    assert_eq!(settled["reason"], Value::Null, "{settled}");
    tokio::time::sleep(NOTHING_MORE_WAIT).await;
    assert_eq!(world.typed(), typed, "exactly one line");
    // FR-008: the accept and the outcome, with the person as actor.
    assert_eq!(
        world.details().await,
        [
            format!("accepted {entry_id}"),
            format!("submitted {entry_id}")
        ]
    );
    world.stop().await;
}

#[tokio::test]
async fn a_tray_is_typed_once_in_the_at_form_for_claude() {
    Box::pin(a_tray_is_typed_once_when_the_stub_waits(
        "claude",
        CLAUDE_LINE,
    ))
    .await;
}

#[tokio::test]
async fn a_tray_is_typed_once_in_the_colon_form_for_another_cli() {
    Box::pin(a_tray_is_typed_once_when_the_stub_waits(
        "member-cli",
        GENERIC_LINE,
    ))
    .await;
}

// SC-006: a yes-or-no question holds the message until it is gone.
#[tokio::test]
async fn a_send_while_a_question_shows_types_nothing_until_the_question_is_gone() {
    let mut world = Box::pin(World::open("member-cli", QUESTION_THEN_TAKES_THE_LINE)).await;
    world
        .client
        .wait_for_status(&world.agent, "waiting_for_input")
        .await;

    let entry_id = world.send_tray().await;

    tokio::time::sleep(NOTHING_MORE_WAIT).await;
    assert_eq!(world.typed(), "");
    world.release();
    let typed = world.wait_for_typed_line().await;
    assert_eq!(typed, format!("{GENERIC_LINE}\r"));
    let early = fs::read(world.office.records_path().join("early")).expect("early read");
    assert!(early.is_empty(), "{early:?}");
    assert_eq!(world.settled().await["entry_id"], json!(entry_id));
    world.stop().await;
}

/// An asleep agent whose continued run keeps what is typed to it.
async fn asleep_agent() -> World {
    let office = Box::pin(Office::open_with_options(
        FakeClis::new(),
        ServerOptions {
            resume_check_period: CHECK_PERIOD,
            idle_sleep_tick: TICK,
            idle_sleep_minute: MINUTE,
            ..ServerOptions::default()
        },
    ))
    .await;
    let folder = office.records_path().display();
    let body = recording_body(
        office.records_path(),
        &format!(
            "cd {folder}\nif [ ! -e first-run-done ]; then : > first-run-done; echo ready; sleep 30; fi\ncase \"$1\" in --resume) echo ready; stty raw echo; cat >> typed;; *) echo ready; sleep 30;; esac"
        ),
    );
    office.clis.add("claude", &body);
    let mut world = World::start_agent(office, "claude").await;
    let agent = world.agent.clone();
    world
        .client
        .wait_for_status(&agent, "waiting_for_input")
        .await;
    world.client.dismiss_needs_you(&agent).await;
    world
        .client
        .set_setting("idle_sleep_minutes", IDLE_MINUTES)
        .await;
    world.client.wait_for_status(&agent, "asleep").await;
    // A woken agent must not fall asleep again during the checks.
    world
        .client
        .set_setting("idle_sleep_minutes", LONG_IDLE_MINUTES)
        .await;
    world
}

// SC-006: nothing is typed to an asleep agent; the send wakes it and the line
// is typed after the session continued.
#[tokio::test]
async fn a_send_to_an_asleep_agent_wakes_it_and_types_after_the_session_continued() {
    let mut world = Box::pin(asleep_agent()).await;

    let entry_id = world.send_tray().await;

    assert_eq!(world.typed(), "", "nothing is typed before the wake");
    let typed = world.wait_for_typed_line().await;
    assert_eq!(typed, format!("{CLAUDE_LINE}\r"));
    assert_eq!(world.settled().await["entry_id"], json!(entry_id));
    world.stop().await;
}

// SC-007: a text that did not show gets no Enter, and the outcome says why.
#[tokio::test]
async fn a_text_that_does_not_show_settles_not_submitted_with_its_reason() {
    let mut world = Box::pin(World::open("member-cli", DOES_NOT_ECHO)).await;
    world
        .client
        .wait_for_status(&world.agent, "waiting_for_input")
        .await;

    let entry_id = world.send_tray().await;

    let settled = world.settled().await;
    assert_eq!(settled["entry_id"], json!(entry_id), "{settled}");
    assert_eq!(settled["outcome"], "not_submitted", "{settled}");
    assert_eq!(settled["reason"], NOT_SHOWN_REASON, "{settled}");
    assert!(!world.typed().ends_with('\r'), "no Enter");
    assert_eq!(
        world.details().await.last().expect("a record"),
        &format!("not_submitted {entry_id}: {NOT_SHOWN_REASON}")
    );
    world.stop().await;
}

// SC-007: a message that the person withdraws settles withdrawn.
#[tokio::test]
async fn a_withdrawn_message_settles_withdrawn_with_its_reason() {
    let mut world = Box::pin(World::open("member-cli", WORKS_THEN_TAKES_THE_LINE)).await;
    world.client.wait_for_status(&world.agent, "working").await;
    let entry_id = world.send_tray().await;
    let waiting = world.waiting_entries().await;
    assert_eq!(waiting[0]["kind"], "references", "{waiting:?}");

    let withdrawn = world
        .client
        .ask(
            "directive.waiting.withdraw",
            json!({
                "agent_id": world.agent,
                "entry_id": entry_id,
                "version": waiting[0]["version"],
            }),
        )
        .await;

    assert_eq!(withdrawn["result"]["withdrawn"], true, "{withdrawn}");
    let settled = world.settled().await;
    assert_eq!(settled["entry_id"], json!(entry_id), "{settled}");
    assert_eq!(settled["outcome"], "withdrawn", "{settled}");
    assert_eq!(settled["reason"], WITHDRAWN_REASON, "{settled}");
    assert_eq!(
        world.details().await.last().expect("a record"),
        &format!("withdrawn {entry_id}: {WITHDRAWN_REASON}")
    );
    world.release();
    tokio::time::sleep(NOTHING_MORE_WAIT).await;
    assert_eq!(world.typed(), "", "a withdrawn message is never typed");
    world.stop().await;
}

// SC-007: the 21st entry is refused with the reason, and the refusal is
// recorded.
#[tokio::test]
async fn the_21st_entry_is_refused_with_the_queue_full_reason() {
    let mut world = Box::pin(World::open("member-cli", WORKS_THEN_TAKES_THE_LINE)).await;
    world.client.wait_for_status(&world.agent, "working").await;
    for _ in 0..QUEUE_LIMIT {
        world.send_tray().await;
    }

    let refused = world.send(Some(MESSAGE), &tray_of_three()).await;

    assert_eq!(refused["ok"], false, "{refused}");
    assert_eq!(
        error_text(&refused),
        ("refused", QUEUE_FULL_REASON),
        "{refused}"
    );
    let details = world.details().await;
    assert_eq!(
        details.last().expect("a record"),
        &format!("refused: {QUEUE_FULL_REASON}")
    );
    assert_eq!(world.waiting_entries().await.len(), QUEUE_LIMIT);
    world.stop().await;
}

/// What a refused send must show: the wire code and a text that holds
/// `needle`.
async fn assert_refused(world: &mut World, fields: Value, code: &str, needle: &str) {
    let before = world.details().await.len();
    let answer = world.client.ask(SEND, fields).await;
    assert_eq!(answer["ok"], false, "{answer}");
    let (found_code, text) = error_text(&answer);
    assert_eq!(found_code, code, "{answer}");
    assert!(text.contains(needle), "{needle:?} not in {text:?}");
    let details = world.details().await;
    assert_eq!(details.len(), before + 1, "one refusal record: {details:?}");
    assert!(details[before].starts_with("refused: "), "{details:?}");
}

// SC-009: a refused send reaches the CLI with no byte.
#[tokio::test]
async fn a_refused_send_reaches_the_stub_with_no_byte_and_is_recorded() {
    let mut world = Box::pin(World::open("member-cli", WORKS_THEN_TAKES_THE_LINE)).await;
    world.client.wait_for_status(&world.agent, "working").await;
    let agent = world.agent.clone();
    let send =
        |message: Option<&str>, references: &[Value]| send_fields(&agent, message, references);
    let link_outside = world.office.work_folder.path().join("link");
    let outside = tempfile::tempdir().expect("outside folder");
    std::os::unix::fs::symlink(outside.path(), &link_outside).expect("link");
    let long_message = "a".repeat(MESSAGE_LIMIT + 1);
    let mut noted = reference("src/a.rs", 1, 2);
    noted["note"] = json!("two\nlines");
    let mut old_without_commit = reference("src/a.rs", 1, 2);
    old_without_commit["side"] = json!("old");
    old_without_commit["source"] = json!("since_last_commit");
    let mut old_against_base = reference("src/a.rs", 1, 2);
    old_against_base["side"] = json!("old");
    old_against_base["source"] = json!("against_base");
    old_against_base["commit"] = json!(FULL_COMMIT);

    let cases = [
        (
            send(None, &[reference("src/a\nb.rs", 1, 2)]),
            "invalid",
            "control character",
        ),
        (
            send(Some(&long_message), &[reference("src/a.rs", 1, 2)]),
            "invalid",
            " characters too long.",
        ),
        (
            send(None, &[reference("/etc/passwd", 1, 2)]),
            "invalid",
            "Reference 1",
        ),
        (
            send(None, &[reference("../outside.rs", 1, 2)]),
            "invalid",
            "Reference 1",
        ),
        (
            send(None, &[reference("link/secret.txt", 1, 2)]),
            "refused",
            "outside",
        ),
        (send(None, &[noted]), "invalid", "control character"),
        (
            send(None, &[old_without_commit]),
            "invalid",
            "full id of a commit",
        ),
        (send(None, &[]), "invalid", "no reference"),
        (
            send(Some("!rm -rf x"), &[reference("src/a.rs", 1, 2)]),
            "invalid",
            "cannot start with !, / or #",
        ),
        (
            send(Some("/clear"), &[reference("src/a.rs", 1, 2)]),
            "invalid",
            "cannot start with !, / or #",
        ),
        (
            send(Some("#note"), &[reference("src/a.rs", 1, 2)]),
            "invalid",
            "cannot start with !, / or #",
        ),
        (
            send(None, &[old_against_base]),
            "invalid",
            "Reference 1 has no lines or no commit to name.",
        ),
    ];
    for (fields, code, needle) in cases {
        assert_refused(&mut world, fields, code, needle).await;
    }

    assert_nothing(&world.waiting_entries().await);
    world.release();
    tokio::time::sleep(NOTHING_MORE_WAIT).await;
    assert_eq!(world.typed(), "", "0 bytes reached the stub");
    world.stop().await;
}

// The tray holds 50 references: the 51st is refused before the bridge, so
// no record is left, and no byte reaches the CLI.
#[tokio::test]
async fn a_send_of_more_than_fifty_references_is_refused_with_no_byte() {
    let mut world = Box::pin(World::open("member-cli", WORKS_THEN_TAKES_THE_LINE)).await;
    world.client.wait_for_status(&world.agent, "working").await;
    let before = world.details().await.len();
    let tray = vec![reference("src/a.rs", 1, 2); REFERENCES_LIMIT + 1];

    let answer = world
        .client
        .ask(SEND, send_fields(&world.agent, None, &tray))
        .await;

    assert_eq!(answer["ok"], false, "{answer}");
    let (code, text) = error_text(&answer);
    assert_eq!(code, "invalid", "{answer}");
    assert_eq!(text, "The tray holds 50 references");
    assert_eq!(world.details().await.len(), before, "no record");
    assert_nothing(&world.waiting_entries().await);
    world.release();
    tokio::time::sleep(NOTHING_MORE_WAIT).await;
    assert_eq!(world.typed(), "", "0 bytes reached the stub");
    world.stop().await;
}

// FR-007: an agent that does not run takes no message.
#[tokio::test]
async fn a_send_to_an_agent_that_does_not_run_is_refused() {
    let office = Box::pin(Office::open_with(FakeClis::new())).await;
    office.clis.add(
        "member-cli",
        &with_records(&office, WORKS_THEN_TAKES_THE_LINE),
    );
    let mut client = office.client().await;
    let agent = client
        .create_agent(&office, AGENT_NAME, "member-cli", None)
        .await;

    let answer = client
        .ask(SEND, send_fields(&agent, None, &tray_of_three()))
        .await;

    assert_eq!(
        error_text(&answer),
        ("refused", NOT_RUNNING_REASON),
        "{answer}"
    );
    Box::pin(office.serving.stop()).await;
}

// PB-5: the request is the person's: an agent connection is refused, and the
// allowlist of agent requests holds no references request.
#[tokio::test]
async fn an_agent_connection_is_refused_the_references_request() {
    const HELPER: &str = env!("CARGO_BIN_EXE_office-harnessd");
    let office = Office::open().await;
    let folder = office.records_path().display();
    let body = format!(
        "{HELPER} agent-call {SEND} > {folder}/send.out 2> {folder}/send.err\nprintf '%s' $? > {folder}/send.code\nsleep 60\n"
    );
    office.clis.add("claude", &body);
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "claude", None).await;
    client.start(&agent).await;

    let code = wait_for("the helper's exit code", || {
        read_nonempty(&office.records_path().join("send.code"))
    })
    .await;
    let out = wait_for("the helper's answer", || {
        read_nonempty(&office.records_path().join("send.out"))
    })
    .await;

    let answer: Value = serde_json::from_str(out.trim()).expect("json");
    assert_eq!(code, "1", "{out}");
    assert_eq!(answer["ok"], false, "{answer}");
    assert_eq!(answer["error"]["code"], "refused", "{answer}");
    Box::pin(office.serving.stop()).await;
}

fn read_nonempty(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .filter(|text| !text.is_empty())
}

// 0063: a server restart keeps the waiting entry with its id, and its outcome
// after the restart still names that id. The kept entry of an agent that
// continues waits like any kept entry: counted waiting time of at most 10
// minutes while the agent runs, and 24 hours kept without a run.
#[tokio::test]
async fn a_restart_keeps_the_entry_and_its_outcome_names_the_same_entry() {
    let office = Box::pin(Office::open_with(FakeClis::new())).await;
    let body = recording_body(
        office.records_path(),
        &format!(
            "cd {}\nif [ \"$1\" = --resume ]; then echo ready; stty raw echo; cat >> typed; else while :; do n=$((n+1)); echo tick $n; sleep 0.1; done; fi\n",
            office.records_path().display()
        ),
    );
    office.clis.add("claude", &body);
    let mut client = office.client().await;
    let agent = client
        .create_agent(&office, AGENT_NAME, "claude", None)
        .await;
    let session = client.start(&agent).await["id"]
        .as_str()
        .expect("session id")
        .to_owned();
    client.wait_for_status(&agent, "working").await;
    let answer = client
        .ask(SEND, send_fields(&agent, Some(MESSAGE), &tray_of_three()))
        .await;
    let entry_id = answer["result"]["entry_id"]
        .as_str()
        .expect("entry id")
        .to_owned();
    drop(client);

    let office =
        Box::pin(office.restart_editing(Leave::ByCrash, ServerOptions::default(), |_| {})).await;

    let mut client = office.client().await;
    let mut watcher = office.client().await;
    let listed = client
        .ask("directive.waiting.list", json!({"agent_id": agent}))
        .await;
    let entries = listed["result"]["entries"].as_array().expect("entries");
    assert_eq!(entries.len(), 1, "{listed}");
    assert_eq!(entries[0]["entry_id"], json!(entry_id), "{listed}");
    let continued = client
        .ask("session.continue", json!({"session_id": session}))
        .await;
    assert_eq!(continued["ok"], true, "{continued}");
    let typed = office.records_path().join("typed");
    wait_for("the kept line", || {
        read_nonempty(&typed).filter(|text| text.ends_with('\r'))
    })
    .await;
    let settled = tokio::time::timeout(OUTCOME_LIMIT, watcher.next_event(SETTLED))
        .await
        .expect("an outcome after the restart");
    assert_eq!(settled["entry_id"], json!(entry_id), "{settled}");
    assert_eq!(settled["outcome"], "submitted", "{settled}");
    Box::pin(office.serving.stop()).await;
}

fn references_entry(
    target: kernel::AgentId,
) -> hierarchy_application::commands::send_directive::WaitingDirective {
    entry(Sender::Person, target, CLAUDE_LINE, Origin::References)
}

fn references_records(lab: &Lab, target: kernel::AgentId) -> Vec<Record> {
    lab.records(Some(target), RECORD_ACTION)
}

fn details_of(records: &[Record]) -> Vec<String> {
    records
        .iter()
        .map(|record| record.detail.clone().expect("detail"))
        .collect()
}

// 0063/D9 and 0091/D12: the stop came after the typing began: one cut off
// outcome, published for the entry id.
#[tokio::test]
async fn a_crash_after_typing_began_gives_one_cut_off_outcome() {
    let lab = Lab::new();
    let seed = lab.seed();
    let kept = references_entry(seed.member);
    seed.keep(&kept, true);
    let member = seed.member;
    drop(seed);

    let mut restarted = lab.restart().await;

    let id = kept.entry_id.as_uuid_text();
    let details = details_of(&references_records(&lab, member));
    assert_eq!(
        details,
        [format!(
            "cut_off {id}: cut off, it may have reached the agent"
        )]
    );
    assert_eq!(restarted.waiting_count(member), 0);
    assert_eq!(lab.kept_row_count(), 0);
    assert!(restarted.recorded_events() >= 1);
    assert_nothing(&lab.records(Some(member), "directive"));
}

// 0091/D12: the stop came between the outcome and the removal of the row, so
// the outcome is not reported twice.
#[tokio::test]
async fn a_crash_after_an_outcome_was_recorded_adds_no_cut_off() {
    let lab = Lab::new();
    let seed = lab.seed();
    let kept = references_entry(seed.member);
    seed.keep(&kept, true);
    seed.services.hierarchy.reference_outcomes.submitted(&kept);
    let member = seed.member;
    drop(seed);

    let restarted = lab.restart().await;

    let id = kept.entry_id.as_uuid_text();
    assert_eq!(
        details_of(&references_records(&lab, member)),
        [format!("submitted {id}")],
        "no second record"
    );
    assert_eq!(restarted.waiting_count(member), 0);
    assert_eq!(lab.kept_row_count(), 0);
}

// 0063/D9: an entry that cannot be read is lost, and no outcome names it: the
// tray falls back to its own words.
#[tokio::test]
async fn an_entry_lost_at_the_restart_gives_no_outcome() {
    let lab = Lab::new();
    let seed = lab.seed();
    let kept = references_entry(seed.member);
    seed.keep(&kept, false);
    seed.damage(&kept);
    let member = seed.member;
    drop(seed);

    let mut restarted = lab.restart().await;

    assert_nothing(&references_records(&lab, member));
    assert_eq!(restarted.waiting_count(member), 0);
    assert!(
        !lab.records(Some(member), "entries_lost").is_empty(),
        "the loss is counted in the record"
    );
    let mut text = String::new();
    while let Ok(event) = restarted.events.try_recv() {
        let _ = write!(text, "{event}");
    }
    assert!(!text.contains(SETTLED), "no settled event");
}
