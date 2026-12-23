// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! A running agent sends a directive to its member over the agent-call
//! helper (0002, T5 acceptance d, e, f). The member's fake CLI records the
//! bytes the terminal typed, so the test reads the directive back as one
//! input followed by the Enter the server appended (SC-006).

mod support;

use std::fs;
use std::path::Path;
use std::process::{Command, Output};
use std::sync::Arc;

use agent_infrastructure::persistence::SharedConnection;
use hierarchy_application::commands::place_agent::{PlaceAgentHandler, PlaceAgentRequest};
use hierarchy_application::common::interfaces::HierarchyStore;
use hierarchy_domain::Role;
use hierarchy_infrastructure::persistence::repositories::hierarchy_repository::HierarchyRepository;
use hierarchy_infrastructure::services::agent_places::AgentPlaces;
use kernel::AgentId;
use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use support::fake_cli::FakeClis;
use support::office_client::{Client, ENDLESS_TYPING_PAUSE, Office, QUEUE_KEEPS_AWAKE, wait_for};

/// The real server binary that the fake CLIs run as the helper.
const HELPER: &str = env!("CARGO_BIN_EXE_office-harnessd");

/// The bytes one directive delivers: the text and the Enter (SC-006).
const DIRECTIVE: &str = "hello member";
const DIRECTIVE_BYTES: usize = DIRECTIVE.len() + 1;

/// How long a fake CLI of a sender stays alive: past the longest test, so
/// the credential of its session stays valid.
const SENDER_LIFETIME_SECONDS: u32 = 600;

/// A fake CLI that hands its environment to the records folder and stays
/// alive: the test then holds the credential of its live session.
fn env_cli(records: &Path) -> String {
    let folder = records.display();
    format!(
        "env > {folder}/env.part\nmv {folder}/env.part {folder}/env\nsleep {SENDER_LIFETIME_SECONDS}\n"
    )
}

/// A fake CLI that hands its environment to the records folder, calls the
/// helper once with the given request, keeps the answer and exit code, and
/// stays alive for the test.
fn calling_cli(records: &Path, kind: &str, request: &Value) -> String {
    let folder = records.display();
    format!(
        "env > {folder}/env.part\nmv {folder}/env.part {folder}/env\n{HELPER} agent-call {kind} '{request}' > {folder}/call.out 2> {folder}/call.err\nprintf '%s' $? > {folder}/call.code\nsleep 30\n"
    )
}

/// Places an agent through the same store the server built: the wire has no
/// placement request yet, so the test writes the place directly, as
/// `agent_subtree.rs` does.
fn place(office: &Office, agent_id: &str, role: Role, parent: Option<&str>) {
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

/// The action entries the wire holds for `agent_id`.
async fn actions_of(client: &mut Client, agent_id: &str) -> Vec<Value> {
    let actions = client
        .ask("agent.actions", json!({"agent_id": agent_id}))
        .await;
    assert_eq!(actions["ok"], true, "{actions}");
    actions["result"].as_array().expect("entries").clone()
}

/// The live credential of the first started CLI, from the environment the
/// server gave its session.
async fn live_credential(records: &Path) -> (String, String) {
    credential_in(records, "env").await
}

/// The live credential of the session whose environment the CLI dumped to
/// `<records>/<file>`.
async fn credential_in(records: &Path, file: &str) -> (String, String) {
    let env = wait_for("the session's environment", || {
        fs::read_to_string(records.join(file)).ok()
    })
    .await;
    let value = |name: &str| {
        env.lines()
            .find_map(|line| line.strip_prefix(&format!("{name}=")))
            .expect(name)
            .to_owned()
    };
    (
        value("OFFICE_HARNESS_AGENT_TOKEN"),
        value("OFFICE_HARNESS_SERVER_FILE"),
    )
}

/// Runs `directive.send` through the helper.
async fn send_directive(credential: &str, server_file: &str, request: &Value) -> Output {
    call_helper("directive.send", credential, server_file, request).await
}

/// Runs the helper with a credential, on a blocking thread: waiting for it
/// on the runtime thread would stop the server it talks to.
async fn call_helper(kind: &str, credential: &str, server_file: &str, request: &Value) -> Output {
    let kind = kind.to_owned();
    let credential = credential.to_owned();
    let server_file = server_file.to_owned();
    let request = request.to_string();
    tokio::task::spawn_blocking(move || {
        Command::new(HELPER)
            .args(["agent-call", &kind, &request])
            .env("OFFICE_HARNESS_AGENT_TOKEN", credential)
            .env("OFFICE_HARNESS_SERVER_FILE", server_file)
            .output()
            .expect("helper")
    })
    .await
    .expect("helper task")
}

/// The entry of the next `action.recorded` event that the watcher receives
/// with this action on this agent. The watcher sent no request, so the event
/// can only arrive through the server's publish to every client.
async fn next_recorded(watcher: &mut Client, action: &str, agent_id: &str) -> Value {
    loop {
        let event = watcher.next_event("action.recorded").await;
        let entry = &event["entry"];
        if entry["action"] == action && entry["agent_id"] == agent_id {
            return entry.clone();
        }
    }
}

/// The JSON answer of a failed helper call.
fn answer_of(outcome: &Output) -> Value {
    serde_json::from_str(String::from_utf8_lossy(&outcome.stdout).trim()).expect("json")
}

/// Builds the office, a CEO over a placed or unplaced subordinate, both
/// started, and returns the caller's credential. The CEO's CLI is the
/// environment dumper, so the test holds its live session's credential.
async fn office_with(office: &Office, member: Option<Role>) -> (String, String, String, String) {
    office_with_member_cli(office, member, "echo ready; sleep 30").await
}

/// As `office_with`, with the subordinate's CLI given as a script.
async fn office_with_member_cli(
    office: &Office,
    member: Option<Role>,
    member_cli: &str,
) -> (String, String, String, String) {
    office.clis.add("member-cli", member_cli);
    office.clis.add("lead-cli", &env_cli(office.records_path()));
    let mut client = office.client().await;
    let lead = client.create_agent(office, "Lead", "lead-cli", None).await;
    let member_id = client
        .create_agent(office, "Member", "member-cli", None)
        .await;
    place(office, &lead, Role::Ceo, None);
    if let Some(role) = member {
        place(office, &member_id, role, Some(&lead));
    }
    let started = client
        .ask("agent.start", json!({"agent_id": member_id}))
        .await;
    assert_eq!(started["ok"], true, "{started}");
    client.wait_for_status(&member_id, "working").await;
    let lead_started = client.ask("agent.start", json!({"agent_id": lead})).await;
    assert_eq!(lead_started["ok"], true, "{lead_started}");
    let (token, server_file) = live_credential(office.records_path()).await;
    (lead, member_id, token, server_file)
}

#[tokio::test]
async fn a_lead_sends_a_directive_and_the_member_takes_it_as_one_input_with_enter() {
    let office = Office::open().await;
    let typed = office.records_path().join("typed");
    // The member reads exactly the bytes of one directive: the text and the
    // Enter the server appends. Its terminal echoes, as a CLI's input line
    // shows typed text, so the server sees the text and presses Enter
    // (0012/FR-003).
    office.clis.add(
        "member-cli",
        &format!(
            "echo ready\nstty raw echo\ndd bs=1 count={DIRECTIVE_BYTES} of={} 2>/dev/null\nsleep 30",
            typed.display()
        ),
    );
    let mut client = office.client().await;
    let member_id = client
        .create_agent(&office, "Member", "member-cli", None)
        .await;
    // The lead calls the helper itself, with its own session credential.
    let request = json!({"target_agent_id": member_id, "text": DIRECTIVE});
    office.clis.add(
        "lead-cli",
        &calling_cli(office.records_path(), "directive.send", &request),
    );
    let lead = client.create_agent(&office, "Lead", "lead-cli", None).await;
    place(&office, &lead, Role::Ceo, None);
    place(&office, &member_id, Role::Lead, Some(&lead));
    let member_started = client
        .ask("agent.start", json!({"agent_id": member_id}))
        .await;
    assert_eq!(member_started["ok"], true, "{member_started}");
    // The directive is typed at once only into a member that waits for
    // input (0012/FR-002).
    client
        .wait_for_status(&member_id, "waiting_for_input")
        .await;
    let lead_started = client.ask("agent.start", json!({"agent_id": lead})).await;
    assert_eq!(lead_started["ok"], true, "{lead_started}");

    // A redirect creates its file empty and fills it afterwards, so an
    // existing file is not a whole one: the wait needs content, not
    // existence.
    let code = wait_for("the helper's exit code", || {
        fs::read_to_string(office.records_path().join("call.code"))
            .ok()
            .filter(|text| !text.is_empty())
    })
    .await;
    let out = wait_for("the helper's answer", || {
        fs::read_to_string(office.records_path().join("call.out"))
            .ok()
            .filter(|text| !text.is_empty())
    })
    .await;
    assert_eq!(code, "0", "{out}");
    let answer: Value = serde_json::from_str(out.trim()).expect("json");
    assert_eq!(answer["ok"], true, "{answer}");
    assert_eq!(answer["result"]["delivery"], "submitted", "{answer}");

    // SC-006: the text arrives as one input followed by Enter, nothing
    // between.
    let received = wait_for("the typed directive", || {
        fs::read(&typed)
            .ok()
            .filter(|bytes| bytes.len() == DIRECTIVE_BYTES)
    })
    .await;
    assert_eq!(received.len(), DIRECTIVE_BYTES, "{received:?}");
    assert_eq!(String::from_utf8_lossy(&received), format!("{DIRECTIVE}\r"));

    // The delivered attempt is in the record as the lead's directive on the
    // member (FR-011); the record is kept per target agent.
    let entries = actions_of(&mut client, &member_id).await;
    let entry = entries
        .iter()
        .find(|entry| entry["action"] == "directive")
        .expect("the directive is recorded");
    assert_eq!(entry["result"], "ok", "{entry}");
    assert_eq!(entry["actor"], json!(format!("agent:{lead}")), "{entry}");
    assert_eq!(entry["agent_id"], member_id, "{entry}");
    client.ask("agent.stop", json!({"agent_id": lead})).await;
    client
        .ask("agent.stop", json!({"agent_id": member_id}))
        .await;
    office.serving.stop().await;
}

#[tokio::test]
async fn a_directive_to_a_running_non_descendant_is_refused_and_recorded() {
    let office = Office::open().await;
    // The stranger stays unplaced, so it is outside the lead's subtree.
    let (lead, stranger, token, server_file) = office_with(&office, None).await;

    let request = json!({"target_agent_id": stranger, "text": "you there?"});
    let outcome = send_directive(&token, &server_file, &request).await;
    assert!(!outcome.status.success(), "{outcome:?}");
    let answer = answer_of(&outcome);
    assert_eq!(answer["error"]["code"], "refused", "{answer}");
    assert!(
        answer["error"]["message"]
            .as_str()
            .expect("message")
            .contains("not a descendant"),
        "{answer}"
    );

    // The refusal is recorded for the sender (FR-009), kept on the target's
    // entry like every action.
    let mut client = office.client().await;
    let entries = actions_of(&mut client, &stranger).await;
    let entry = entries
        .iter()
        .find(|entry| entry["action"] == "directive")
        .expect("the refused attempt is recorded");
    assert_ne!(entry["result"], "ok", "{entry}");
    assert_eq!(entry["actor"], json!(format!("agent:{lead}")), "{entry}");
    assert_eq!(entry["agent_id"], stranger, "{entry}");
    office.serving.stop().await;
}

#[tokio::test]
async fn a_refused_directive_is_recorded_for_the_sender_and_for_the_target() {
    let office = Office::open().await;
    // The stranger stays unplaced, so the tree refuses the directive.
    let (lead, stranger, token, server_file) = office_with(&office, None).await;

    let request = json!({"target_agent_id": stranger, "text": "you there?"});
    let outcome = send_directive(&token, &server_file, &request).await;
    assert!(!outcome.status.success(), "{outcome:?}");

    // Both agents' records, read back, list the refusal once.
    let mut client = office.client().await;
    for agent in [&lead, &stranger] {
        let entries = actions_of(&mut client, agent).await;
        let refused = entries
            .iter()
            .filter(|entry| entry["action"] == "directive" && entry["result"] != "ok")
            .count();
        assert_eq!(refused, 1, "{agent}: {entries:?}");
    }
    office.serving.stop().await;
}

#[tokio::test]
async fn an_escape_in_the_text_is_invalid_and_recorded() {
    let office = Office::open().await;
    let (lead, member, token, server_file) = office_with(&office, Some(Role::Lead)).await;

    let request = json!({"target_agent_id": member, "text": "\u{1b}[D"});
    let outcome = send_directive(&token, &server_file, &request).await;
    assert!(!outcome.status.success(), "{outcome:?}");
    let answer = answer_of(&outcome);
    assert_eq!(answer["error"]["code"], "invalid", "{answer}");

    // The refused attempt is recorded with the text as it was sent (FR-011),
    // kept on the target's entry.
    let mut client = office.client().await;
    let entries = actions_of(&mut client, &member).await;
    let entry = entries
        .iter()
        .find(|entry| entry["action"] == "directive")
        .expect("the refused attempt is recorded");
    assert_ne!(entry["result"], "ok", "{entry}");
    assert_eq!(entry["actor"], json!(format!("agent:{lead}")), "{entry}");
    assert!(
        entry["result"]
            .as_str()
            .expect("result")
            .contains("control"),
        "{entry}"
    );
    office.serving.stop().await;
}

#[tokio::test]
async fn a_request_carrying_an_actor_field_is_refused_and_recorded() {
    let office = Office::open().await;
    let (lead, member, token, server_file) = office_with(&office, Some(Role::Lead)).await;

    let request = json!({
        "target_agent_id": member,
        "text": "hello",
        "actor": AgentId::generate().as_uuid_text(),
    });
    let outcome = send_directive(&token, &server_file, &request).await;
    assert!(!outcome.status.success(), "{outcome:?}");
    let answer = answer_of(&outcome);
    assert_eq!(answer["error"]["code"], "refused", "{answer}");
    assert!(
        answer["error"]["message"]
            .as_str()
            .expect("message")
            .contains("actor"),
        "{answer}"
    );

    // The gateway refusal is recorded too (FR-008).
    let mut client = office.client().await;
    let entries = actions_of(&mut client, &lead).await;
    let entry = entries
        .iter()
        .find(|entry| entry["action"] == "refused")
        .expect("the gateway refusal is recorded");
    assert_eq!(entry["actor"], json!(format!("agent:{lead}")), "{entry}");
    office.serving.stop().await;
}

#[tokio::test]
async fn a_refused_directive_of_an_agent_reaches_a_client_that_did_not_send_it() {
    let office = Office::open().await;
    let (lead, stranger, token, server_file) = office_with(&office, None).await;
    let mut watcher = office.client().await;

    let request = json!({"target_agent_id": stranger, "text": "you there?"});
    let outcome = send_directive(&token, &server_file, &request).await;
    assert_eq!(answer_of(&outcome)["error"]["code"], "refused");

    // The target's entry arrives; a second entry for the sender may come with
    // it, so the test looks for the target's.
    let entry = next_recorded(&mut watcher, "directive", &stranger).await;
    assert_ne!(entry["result"], "ok", "{entry}");
    assert_eq!(entry["actor"], json!(format!("agent:{lead}")), "{entry}");
    office.serving.stop().await;
}

#[tokio::test]
async fn an_accepted_directive_of_an_agent_reaches_a_client_that_did_not_send_it() {
    let office = Office::open().await;
    let (lead, member, token, server_file) = office_with(&office, Some(Role::Lead)).await;
    let mut watcher = office.client().await;

    let request = json!({"target_agent_id": member, "text": DIRECTIVE});
    let outcome = send_directive(&token, &server_file, &request).await;
    assert!(outcome.status.success(), "{outcome:?}");

    let entry = next_recorded(&mut watcher, "directive", &member).await;
    assert_eq!(entry["result"], "ok", "{entry}");
    assert_eq!(entry["actor"], json!(format!("agent:{lead}")), "{entry}");
    office.serving.stop().await;
}

#[tokio::test]
async fn a_gateway_refusal_of_an_agent_reaches_a_client_that_did_not_send_it() {
    let office = Office::open().await;
    let (lead, _member, token, server_file) = office_with(&office, Some(Role::Lead)).await;
    let mut watcher = office.client().await;

    // `agent.delete` is outside the agent allowlist, so the gateway itself
    // refuses it and writes the entry.
    let outcome = call_helper(
        "agent.delete",
        &token,
        &server_file,
        &json!({"agent_id": lead}),
    )
    .await;
    assert_eq!(answer_of(&outcome)["error"]["code"], "refused");

    let entry = next_recorded(&mut watcher, "refused", &lead).await;
    assert_eq!(entry["actor"], json!(format!("agent:{lead}")), "{entry}");
    office.serving.stop().await;
}

/// How many times a test reads the record again while it waits for an
/// entry the delivery thread writes.
const RECORD_READS: usize = 600;

/// The agent's directive entry whose result contains `needle`, read back
/// until the delivery thread has written it.
async fn failure_containing(client: &mut Client, agent_id: &str, needle: &str) -> Value {
    for _ in 0..RECORD_READS {
        let entries = actions_of(client, agent_id).await;
        let found = entries.into_iter().find(|entry| {
            entry["action"] == "directive"
                && entry["result"]
                    .as_str()
                    .is_some_and(|result| result.contains(needle))
        });
        if let Some(entry) = found {
            return entry;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    panic!("no directive entry of {agent_id} contains {needle:?}");
}

/// A permission question with a yes-or-no choice, as `printf` text.
const YES_NO_QUESTION: &str = "Do you want to proceed? (y/n)\\n";

/// A start-up question whose choices have no numbers, as `printf` text:
/// a marked entry, one more entry under it, and a key hint.
const UNNUMBERED_CHOICES: &str =
    " Pick a mode for this folder.\\n\\n ❯ Leave\\n   Stay and work here\\n\\n Enter to confirm\\n";

/// A choice inside a frame, as `printf` text: the frame stands before the
/// selection mark.
const FRAMED_CHOICES: &str = "╭──────────────╮\\n│ Which one?   │\\n│ ● 1.  First  │\\n│   2.  Second │\\n╰──────────────╯\\n";

/// A member that shows the question for a while, notes whatever reached it
/// meanwhile, then clears the question, shows an input line with echo, and
/// reads one directive. The terminal takes echo before the question is
/// cleared: the office may type as soon as the screen is clear, and a text
/// typed before the echo is on would not show.
fn questioning_cli(records: &Path, question: &str) -> String {
    let folder = records.display();
    format!(
        "printf '{question}'\nsleep 4\nstty raw -echo min 0 time 1\ndd bs=64 count=1 of={folder}/early 2>/dev/null\nstty raw echo min 1 time 0\nprintf '\\033[2J\\033[H> '\ndd bs=1 count={DIRECTIVE_BYTES} of={folder}/typed 2>/dev/null\nsleep 30\n"
    )
}

#[tokio::test]
async fn a_directive_waits_while_a_question_shows_and_is_typed_after_it() {
    Box::pin(directive_waits_for_the_question_and_is_typed_after_it(
        YES_NO_QUESTION,
    ))
    .await;
}

#[tokio::test]
async fn a_directive_waits_while_a_choice_list_without_numbers_shows_and_is_typed_after_it() {
    Box::pin(directive_waits_for_the_question_and_is_typed_after_it(
        UNNUMBERED_CHOICES,
    ))
    .await;
}

#[tokio::test]
async fn a_directive_waits_while_a_framed_choice_shows_and_is_typed_after_it() {
    Box::pin(directive_waits_for_the_question_and_is_typed_after_it(
        FRAMED_CHOICES,
    ))
    .await;
}

async fn directive_waits_for_the_question_and_is_typed_after_it(question: &str) {
    let office = Office::open().await;
    let cli = questioning_cli(office.records_path(), question);
    let (_lead, member, token, server_file) =
        office_with_member_cli(&office, Some(Role::Lead), &cli).await;
    let mut client = office.client().await;
    client.wait_for_status(&member, "waiting_for_input").await;

    let request = json!({"target_agent_id": member, "text": DIRECTIVE});
    let outcome = send_directive(&token, &server_file, &request).await;
    assert!(outcome.status.success(), "{outcome:?}");
    let answer = answer_of(&outcome);
    assert_eq!(answer["result"]["delivery"], "waiting", "{answer}");
    assert_eq!(answer["result"]["position"], 1, "{answer}");

    // SC-001: nothing reached the member while the question showed; the
    // directive came after it, text and Enter.
    let typed = wait_for("the typed directive", || {
        fs::read(office.records_path().join("typed"))
            .ok()
            .filter(|bytes| bytes.len() == DIRECTIVE_BYTES)
    })
    .await;
    let early = fs::read(office.records_path().join("early")).expect("early read");
    assert!(early.is_empty(), "{early:?}");
    assert_eq!(String::from_utf8_lossy(&typed), format!("{DIRECTIVE}\r"));
    office.serving.stop().await;
}

#[tokio::test]
async fn a_text_that_does_not_show_gets_no_enter_and_holds_the_next_directive() {
    let office = Office::open().await;
    let typed = office.records_path().join("typed");
    // An unknown question that does not echo: the text cannot show.
    let cli = format!(
        "echo 'Pick a fruit'\nstty raw -echo\ndd bs=1 count={DIRECTIVE_BYTES} of={} 2>/dev/null\nsleep 30",
        typed.display()
    );
    let (lead, member, token, server_file) =
        office_with_member_cli(&office, Some(Role::Lead), &cli).await;
    let mut client = office.client().await;
    client.wait_for_status(&member, "waiting_for_input").await;

    let request = json!({"target_agent_id": member, "text": DIRECTIVE});
    let first = answer_of(&send_directive(&token, &server_file, &request).await);
    assert_eq!(first["result"]["delivery"], "unsubmitted", "{first}");
    // SC-002: the text, and no Enter.
    let received = wait_for("the typed text", || {
        fs::read(&typed)
            .ok()
            .filter(|bytes| bytes.len() == DIRECTIVE.len())
    })
    .await;
    assert_eq!(String::from_utf8_lossy(&received), DIRECTIVE);

    // The unsubmitted text holds the queue (0012 A11, SC-007).
    let second = answer_of(&send_directive(&token, &server_file, &request).await);
    assert_eq!(second["result"]["delivery"], "waiting", "{second}");

    // SC-005: both records carry the reason.
    for agent in [&lead, &member] {
        let entry = failure_containing(&mut client, agent, "not submitted").await;
        assert_eq!(entry["actor"], json!(format!("agent:{lead}")), "{entry}");
    }
    assert_eq!(fs::read(&typed).expect("typed").len(), DIRECTIVE.len());
    office.serving.stop().await;
}

#[tokio::test]
async fn a_startup_prompt_that_waits_for_the_person_holds_directives() {
    let office = Office::open().await;
    let typed = office.records_path().join("typed");
    let prompt = "review me";
    let cli = format!(
        "echo ready\nstty raw\ndd bs=1 count=64 of={} 2>/dev/null\nsleep 30",
        typed.display()
    );
    office.clis.add("member-cli", &cli);
    office.clis.add("lead-cli", &env_cli(office.records_path()));
    let mut client = office.client().await;
    let lead = client.create_agent(&office, "Lead", "lead-cli", None).await;
    let member = client
        .create_agent(&office, "Member", "member-cli", None)
        .await;
    place(&office, &lead, Role::Ceo, None);
    place(&office, &member, Role::Lead, Some(&lead));
    let set = client
        .ask(
            "agent.additions.set",
            json!({"agent_id": member, "additions": {"startup_prompt": prompt}}),
        )
        .await;
    assert_eq!(set["ok"], true, "{set}");
    client.start(&member).await;
    wait_for("the pasted startup prompt", || {
        fs::read_to_string(&typed)
            .ok()
            .filter(|text| text.contains(prompt))
    })
    .await;
    client.wait_for_status(&member, "waiting_for_input").await;
    client.start(&lead).await;
    let (token, server_file) = live_credential(office.records_path()).await;

    let request = json!({"target_agent_id": member, "text": DIRECTIVE});
    let answer = answer_of(&send_directive(&token, &server_file, &request).await);

    // SC-007: the directive waits, so no Enter submits the prompt.
    assert_eq!(answer["result"]["delivery"], "waiting", "{answer}");
    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    let received = fs::read_to_string(&typed).expect("typed");
    assert!(!received.contains(DIRECTIVE), "{received:?}");
    assert!(!received.contains('\r'), "{received:?}");
    office.serving.stop().await;
}

/// How long a test watches a terminal to see that nothing more arrives.
const NOTHING_MORE_WAIT: std::time::Duration = std::time::Duration::from_millis(1500);

#[tokio::test]
async fn a_half_typed_line_of_a_person_holds_a_directive_and_nothing_is_typed() {
    let office = Office::open().await;
    let typed = office.records_path().join("typed");
    let cli = format!("echo ready\nstty raw echo\ncat >> {}\n", typed.display());
    let (_lead, member, token, server_file) =
        office_with_member_cli(&office, Some(Role::Lead), &cli).await;
    let mut client = office.client().await;
    client.wait_for_status(&member, "waiting_for_input").await;
    // "hi" as a person types it, without Enter (0012 A5).
    let half_typed = client
        .ask(
            "terminal.input",
            json!({"agent_id": member, "data": "aGk="}),
        )
        .await;
    assert_eq!(half_typed["ok"], true, "{half_typed}");

    let request = json!({"target_agent_id": member, "text": DIRECTIVE});
    let answer = answer_of(&send_directive(&token, &server_file, &request).await);

    assert_eq!(answer["result"]["delivery"], "waiting", "{answer}");
    tokio::time::sleep(NOTHING_MORE_WAIT).await;
    let received = fs::read_to_string(&typed).expect("typed");
    assert_eq!(received, "hi");
    office.serving.stop().await;
}

/// The person's typing as the terminal gets it: "hi" first, then " there"
/// and Enter, each in base64 as `terminal.input` takes it.
const PERSON_FIRST_PART: (&str, &str) = ("aGk=", "hi");
const PERSON_SECOND_PART: (&str, &str) = ("IHRoZXJl", " there");
const PERSON_ENTER: (&str, &str) = ("DQ==", "\r");
/// A short typing pause for the test office, so a wave ends in seconds.
const SHORT_TYPING_PAUSE: std::time::Duration = std::time::Duration::from_secs(1);
/// 0002 SC-004 sends 100 directives. A target's queue holds 20 at most
/// (0012/FR-004), so they go in waves that the queue holds, each wave sent
/// while a person types.
const WAVES: usize = 10;
const DIRECTIVES_PER_WAVE: usize = 10;
/// The rate limits (0007) are not what this test is about: wide enough for
/// every directive of the run.
const WIDE_LIMIT: &str = "1000";

fn directive_text(index: usize) -> String {
    format!("directive-{index:03}")
}

async fn type_as_person(client: &mut Client, agent_id: &str, part: (&str, &str)) {
    let answer = client
        .ask(
            "terminal.input",
            json!({"agent_id": agent_id, "data": part.0}),
        )
        .await;
    assert_eq!(answer["ok"], true, "{answer}");
}

#[tokio::test]
async fn a_hundred_directives_sent_while_a_person_types_wait_and_arrive_whole_after_the_input() {
    let office = Office::open_with_options(
        FakeClis::new(),
        ServerOptions {
            person_typing_pause: SHORT_TYPING_PAUSE,
            ..ServerOptions::default()
        },
    )
    .await;
    let typed = office.records_path().join("typed");
    let cli = format!("echo ready\nstty raw echo\ncat >> {}\n", typed.display());
    let (_lead, member, token, server_file) =
        office_with_member_cli(&office, Some(Role::Lead), &cli).await;
    let mut client = office.client().await;
    client.wait_for_status(&member, "waiting_for_input").await;
    client
        .set_setting("limit_directives_per_agent", WIDE_LIMIT)
        .await;
    client
        .set_setting("limit_directives_per_target", WIDE_LIMIT)
        .await;
    let mut expected = String::new();

    for wave in 0..WAVES {
        type_as_person(&mut client, &member, PERSON_FIRST_PART).await;
        expected.push_str(PERSON_FIRST_PART.1);
        for number in 0..DIRECTIVES_PER_WAVE {
            let text = directive_text(wave * DIRECTIVES_PER_WAVE + number);
            let request = json!({"target_agent_id": member, "text": text});
            let outcome = send_directive(&token, &server_file, &request).await;
            assert!(outcome.status.success(), "{text}: {outcome:?}");
            let answer = answer_of(&outcome);
            assert_eq!(answer["result"]["delivery"], "waiting", "{answer}");
        }
        // Past the typing pause, the half-typed line still holds them.
        tokio::time::sleep(NOTHING_MORE_WAIT).await;
        let received = fs::read_to_string(&typed).expect("typed");
        assert_eq!(
            received, expected,
            "nothing is typed into the person's line"
        );

        type_as_person(&mut client, &member, PERSON_SECOND_PART).await;
        type_as_person(&mut client, &member, PERSON_ENTER).await;
        expected.push_str(PERSON_SECOND_PART.1);
        expected.push_str(PERSON_ENTER.1);
        for number in 0..DIRECTIVES_PER_WAVE {
            let index = wave * DIRECTIVES_PER_WAVE + number;
            expected.push_str(&directive_text(index));
            expected.push('\r');
        }
        wait_for("the wave of directives", || {
            fs::read_to_string(&typed)
                .ok()
                .filter(|received| received.len() >= expected.len())
        })
        .await;
    }

    let received = fs::read_to_string(&typed).expect("typed");
    assert_eq!(received, expected);
    office.serving.stop().await;
}

#[tokio::test]
async fn a_waiting_directive_is_withdrawn_and_recorded_when_its_target_stops() {
    let office = Office::open().await;
    let cli = "echo 'Do you want to proceed? (y/n)'; sleep 30";
    let (lead, member, token, server_file) =
        office_with_member_cli(&office, Some(Role::Lead), cli).await;
    let mut client = office.client().await;
    client.wait_for_status(&member, "waiting_for_input").await;
    let request = json!({"target_agent_id": member, "text": DIRECTIVE});
    let answer = answer_of(&send_directive(&token, &server_file, &request).await);
    assert_eq!(answer["result"]["delivery"], "waiting", "{answer}");

    let stopped = client.ask("agent.stop", json!({"agent_id": member})).await;
    assert_eq!(stopped["ok"], true, "{stopped}");

    // FR-005, SC-005: in both records, with the text and the reason.
    for agent in [&lead, &member] {
        let entry = failure_containing(&mut client, agent, "withdrawn before typing").await;
        let result = entry["result"].as_str().expect("result");
        assert!(result.contains("no longer running"), "{entry}");
        assert!(result.contains(DIRECTIVE), "{entry}");
    }
    office.serving.stop().await;
}

/// An office whose idle sleep minute lasts 100 ms, checked every 50 ms
/// (0018); the tests turn idle sleep on with 5 minutes.
async fn office_with_fast_idle_sleep() -> Office {
    Office::open_with_options(
        FakeClis::new(),
        ServerOptions {
            idle_sleep_tick: std::time::Duration::from_millis(50),
            idle_sleep_minute: std::time::Duration::from_millis(100),
            person_typing_pause: ENDLESS_TYPING_PAUSE,
            ..ServerOptions::default()
        },
    )
    .await
}

/// Three idle times of the fast office: long enough for any sleep the rule
/// would allow.
const AWAKE_WATCH: std::time::Duration = std::time::Duration::from_millis(1_500);

#[tokio::test]
async fn a_directive_to_an_asleep_member_that_cannot_continue_is_refused_and_recorded() {
    let office = office_with_fast_idle_sleep().await;
    let (lead, member, token, server_file) =
        office_with_member_cli(&office, Some(Role::Lead), "echo ready; sleep 30").await;
    let mut client = office.client().await;
    client.wait_for_status(&member, "waiting_for_input").await;
    client.dismiss_needs_you(&member).await;
    client.set_setting("idle_sleep_minutes", "5").await;
    client.wait_for_status(&member, "asleep").await;

    let request = json!({"target_agent_id": member, "text": DIRECTIVE});
    let answer = answer_of(&send_directive(&token, &server_file, &request).await);

    let message = answer["error"]["message"].as_str().expect("message");
    assert!(message.contains("cannot be continued"), "{answer}");
    for agent in [&lead, &member] {
        failure_containing(&mut client, agent, "cannot be continued").await;
    }
    office.serving.stop().await;
}

#[tokio::test]
async fn a_waiting_directive_keeps_its_target_awake() {
    let office = office_with_fast_idle_sleep().await;
    let (_lead, member, token, server_file) =
        office_with_member_cli(&office, Some(Role::Lead), "echo ready; sleep 30").await;
    let mut client = office.client().await;
    client.wait_for_status(&member, "waiting_for_input").await;
    client.dismiss_needs_you(&member).await;
    client.press_enter(&member).await;
    let request = json!({"target_agent_id": member, "text": DIRECTIVE});
    let answer = answer_of(&send_directive(&token, &server_file, &request).await);
    assert_eq!(answer["result"]["delivery"], "waiting", "{answer}");

    client.set_setting("idle_sleep_minutes", "5").await;
    tokio::time::sleep(AWAKE_WATCH).await;

    assert_eq!(
        office.sleep_refusal(&member).as_deref(),
        Some(QUEUE_KEEPS_AWAKE)
    );
    assert_eq!(client.status_of(&member).await, "waiting_for_input");
    office.serving.stop().await;
}

#[tokio::test]
async fn office_text_that_waits_at_the_input_line_keeps_its_target_awake() {
    let office = office_with_fast_idle_sleep().await;
    // The terminal does not echo, so the pasted directive is not shown and
    // the office leaves it unsent for the person (0012 A5).
    let (_lead, member, token, server_file) = office_with_member_cli(
        &office,
        Some(Role::Lead),
        "echo ready; stty -echo; sleep 30",
    )
    .await;
    let mut client = office.client().await;
    client.wait_for_status(&member, "waiting_for_input").await;
    let request = json!({"target_agent_id": member, "text": DIRECTIVE});
    let answer = answer_of(&send_directive(&token, &server_file, &request).await);
    assert_eq!(answer["result"]["delivery"], "unsubmitted", "{answer}");
    client.dismiss_needs_you(&member).await;

    client.set_setting("idle_sleep_minutes", "5").await;
    tokio::time::sleep(AWAKE_WATCH).await;

    assert_eq!(client.status_of(&member).await, "waiting_for_input");
    office.serving.stop().await;
}

#[tokio::test]
async fn a_running_child_keeps_its_parent_awake() {
    let office = office_with_fast_idle_sleep().await;
    office.clis.add("idle-cli", "echo ready; sleep 30");
    office.clis.add(
        "busy-cli",
        "echo ready; while :; do n=$((n+1)); echo tick $n; sleep 0.1; done",
    );
    let mut client = office.client().await;
    let lead = client.create_agent(&office, "Lead", "idle-cli", None).await;
    let member = client
        .create_agent(&office, "Member", "busy-cli", None)
        .await;
    place(&office, &lead, Role::Ceo, None);
    place(&office, &member, Role::Lead, Some(&lead));
    client.start(&member).await;
    client.start(&lead).await;
    client.wait_for_status(&lead, "waiting_for_input").await;
    client.dismiss_needs_you(&lead).await;
    // The keep-awake switch would keep a CEO awake on its own.
    let switched = client
        .ask(
            "agent.keep_awake.set",
            json!({"agent_id": lead, "on": false}),
        )
        .await;
    assert_eq!(switched["ok"], true, "{switched}");

    client.set_setting("idle_sleep_minutes", "5").await;
    tokio::time::sleep(AWAKE_WATCH).await;

    assert_eq!(client.status_of(&member).await, "working");
    assert_eq!(
        office.sleep_refusal(&lead).as_deref(),
        Some("one of its children runs")
    );
    assert_eq!(client.status_of(&lead).await, "waiting_for_input");
    office.serving.stop().await;
}

#[tokio::test]
async fn a_directive_with_the_sign_in_words_in_the_first_seconds_ends_no_session() {
    let office = Office::open().await;
    // The CLI echoes what it is typed, so the sign-in words of the directive
    // show on its screen (0019 SC-010).
    office
        .clis
        .add("gemini", "echo ready; stty raw echo; cat > /dev/null");
    office.clis.add("lead-cli", &env_cli(office.records_path()));
    let mut client = office.client().await;
    let lead = client.create_agent(&office, "Lead", "lead-cli", None).await;
    let member = client.create_agent(&office, "Member", "gemini", None).await;
    place(&office, &lead, Role::Ceo, None);
    place(&office, &member, Role::Lead, Some(&lead));
    client.start(&member).await;
    client.wait_for_status(&member, "waiting_for_input").await;
    client.start(&lead).await;
    let (token, server_file) = live_credential(office.records_path()).await;
    let request = json!({
        "target_agent_id": member,
        "text": "How would you like to authenticate for this project?",
    });

    let answer = answer_of(&send_directive(&token, &server_file, &request).await);
    tokio::time::sleep(std::time::Duration::from_secs(3)).await;

    assert_eq!(answer["result"]["delivery"], "submitted", "{answer}");
    assert_eq!(client.status_of(&member).await, "waiting_for_input");
    office.serving.stop().await;
}

/// Sends a task directive from the lead and answers the helper's JSON.
async fn send_task(credential: &str, server_file: &str, member: &str, task: Value) -> Value {
    let mut request = json!({"target_agent_id": member, "text": "fix the login form"});
    for (key, value) in task.as_object().expect("task fields") {
        request[key] = value.clone();
    }
    answer_of(&send_directive(credential, server_file, &request).await)
}

#[tokio::test]
async fn a_task_directive_answers_its_task_id_and_a_plain_one_answers_none() {
    let office = Office::open().await;
    let (_lead, member, token, server_file) = office_with(&office, Some(Role::Lead)).await;

    // Three directives: the rate limit allows three to one target a minute,
    // and a task directive counts as one (PB-5).
    let first = send_task(
        &token,
        &server_file,
        &member,
        json!({"task_name": "fix login"}),
    )
    .await;
    let again = send_task(&token, &server_file, &member, json!({"task_id": "t-1"})).await;
    let plain = answer_of(
        &send_directive(
            &token,
            &server_file,
            &json!({"target_agent_id": member, "text": "status?"}),
        )
        .await,
    );

    assert_eq!(first["result"]["task_id"], "T-1", "{first}");
    // An id in another case names the task as first stored.
    assert_eq!(again["result"]["task_id"], "T-1", "{again}");
    // The task session opens first, so a task directive always waits.
    for answer in [&first, &again] {
        assert_eq!(answer["result"]["delivery"], "waiting", "{answer}");
    }
    assert_eq!(plain["ok"], true, "{plain}");
    assert_eq!(plain["result"].get("task_id"), None, "{plain}");
    office.serving.stop().await;
}

#[tokio::test]
async fn task_directives_that_break_a_task_rule_are_refused_and_recorded_for_both() {
    let office = Office::open().await;
    let (lead, member, token, server_file) = office_with(&office, Some(Role::Lead)).await;
    let stored = send_task(
        &token,
        &server_file,
        &member,
        json!({"task_name": "secret plan", "task_id": "issue-318"}),
    )
    .await;
    assert_eq!(stored["result"]["task_id"], "issue-318", "{stored}");

    let unknown = send_task(&token, &server_file, &member, json!({"task_id": "T-9"})).await;
    let other_name = send_task(
        &token,
        &server_file,
        &member,
        json!({"task_name": "fix login", "task_id": "issue-318"}),
    )
    .await;
    let bad_name = send_task(&token, &server_file, &member, json!({"task_name": " fix"})).await;
    let bad_id = send_task(&token, &server_file, &member, json!({"task_id": "T 1"})).await;

    assert_eq!(unknown["error"]["code"], "invalid", "{unknown}");
    assert!(
        unknown["error"]["message"]
            .as_str()
            .expect("message")
            .contains("a new task needs a task name"),
        "{unknown}"
    );
    assert_eq!(other_name["error"]["code"], "conflict", "{other_name}");
    let other_message = other_name["error"]["message"].as_str().expect("message");
    assert!(other_message.contains("names another task"), "{other_name}");
    assert!(!other_message.contains("secret plan"), "{other_name}");
    assert_eq!(bad_name["error"]["code"], "invalid", "{bad_name}");
    assert_eq!(bad_id["error"]["code"], "invalid", "{bad_id}");

    let mut client = office.client().await;
    for agent in [&lead, &member] {
        let refused = actions_of(&mut client, agent)
            .await
            .into_iter()
            .filter(|entry| entry["action"] == "directive" && entry["result"] != "ok")
            .count();
        assert_eq!(refused, 4, "{agent}");
    }
    office.serving.stop().await;
}

/// The check period of a wake in the tests below, short so that they pass
/// in seconds.
const SHORT_CHECK_PERIOD: std::time::Duration = std::time::Duration::from_millis(1500);
const SENDER_NAME: &str = "Lead";
const RECEIVER_NAME: &str = "Member";
const WAKE_ANSWER: &str = "asleep_being_woken";
const NOT_CONTINUABLE_TEXT: &str = "the agent is asleep and its session cannot be continued: Member (the agent's command does not support continuing a session)";
const LONG_IDLE_MINUTES: &str = "1440";

/// An office with fast idle sleep and a short check period for the wake.
async fn office_with_fast_wake() -> Office {
    Office::open_with_options(
        FakeClis::new(),
        ServerOptions {
            idle_sleep_tick: std::time::Duration::from_millis(50),
            idle_sleep_minute: std::time::Duration::from_millis(100),
            resume_check_period: SHORT_CHECK_PERIOD,
            ..ServerOptions::default()
        },
    )
    .await
}

/// A CLI that hands its environment to the records folder and keeps what its
/// terminal receives in `lead-typed`, so a test sees that an agent is told
/// nothing in its terminal (0059/PB-9).
fn listening_sender_cli(records: &Path) -> String {
    let folder = records.display();
    format!(
        "env > {folder}/env.part\nmv {folder}/env.part {folder}/env\nstty raw -echo\ncat > {folder}/lead-typed\n"
    )
}

/// A member whose command `claude` continues its last session with
/// `--resume` and then keeps what is typed to it in `typed`.
fn continuable_member_cli(records: &Path) -> String {
    let folder = records.display();
    support::office_client::recording_body(
        records,
        &format!(
            "cd {folder}\ncase \"$1\" in --resume) echo ready; stty raw echo; cat >> typed;; *) echo ready; sleep 30;; esac"
        ),
    )
}

/// A lead over an asleep member that runs `member_command`, with the lead's
/// call credential. The lead starts after the member sleeps, so it never
/// sleeps in the test.
async fn lead_over_asleep_member(
    office: &Office,
    member_command: &str,
) -> (String, String, String, String) {
    office
        .clis
        .add("lead-cli", &listening_sender_cli(office.records_path()));
    let mut client = office.client().await;
    let lead = client
        .create_agent(office, SENDER_NAME, "lead-cli", None)
        .await;
    let member = client
        .create_agent(office, RECEIVER_NAME, member_command, None)
        .await;
    place(office, &lead, Role::Ceo, None);
    place(office, &member, Role::Lead, Some(&lead));
    client.start(&member).await;
    client.wait_for_status(&member, "waiting_for_input").await;
    client.dismiss_needs_you(&member).await;
    client.set_setting("idle_sleep_minutes", "5").await;
    client.wait_for_status(&member, "asleep").await;
    client
        .set_setting("idle_sleep_minutes", LONG_IDLE_MINUTES)
        .await;
    client.start(&lead).await;
    let (token, server_file) = live_credential(office.records_path()).await;
    (lead, member, token, server_file)
}

#[tokio::test]
async fn a_directive_to_an_asleep_member_answers_with_its_place_and_the_wake_and_records_the_sender_as_actor()
 {
    let office = office_with_fast_wake().await;
    office
        .clis
        .add("claude", &continuable_member_cli(office.records_path()));
    let (lead, member, token, server_file) = lead_over_asleep_member(&office, "claude").await;
    let mut client = office.client().await;

    let request = json!({"target_agent_id": member, "text": DIRECTIVE});
    let answer = answer_of(&send_directive(&token, &server_file, &request).await);

    assert_eq!(
        answer["result"],
        json!({"delivery": "waiting", "position": 1, "wake": WAKE_ANSWER}),
        "{answer}"
    );
    let typed = office.records_path().join("typed");
    wait_for("the directive in the continued session", || {
        fs::read_to_string(&typed)
            .ok()
            .filter(|text| text.contains(DIRECTIVE))
    })
    .await;
    let wakes: Vec<Value> = actions_of(&mut client, &member)
        .await
        .into_iter()
        .filter(|entry| entry["action"] == "wake")
        .collect();
    assert_eq!(wakes.len(), 1, "{wakes:?}");
    assert_eq!(
        wakes[0]["actor"],
        json!(format!("agent:{lead}")),
        "{wakes:?}"
    );
    assert_eq!(
        wakes[0]["detail"],
        format!("a directive from {SENDER_NAME}"),
        "{wakes:?}"
    );
    // PB-9: the sender learned of the wake from the answer alone.
    let sender_input =
        fs::read_to_string(office.records_path().join("lead-typed")).unwrap_or_default();
    assert_eq!(sender_input, "", "an agent gets no event in its terminal");
    office.serving.stop().await;
}

#[tokio::test]
async fn a_directive_to_an_asleep_member_that_cannot_continue_is_refused_with_the_text_of_the_contract_and_starts_nothing()
 {
    let office = office_with_fast_wake().await;
    office.clis.add(
        "plain-cli",
        &support::office_client::recording_body(office.records_path(), "echo ready; sleep 30"),
    );
    let (lead, member, token, server_file) = lead_over_asleep_member(&office, "plain-cli").await;
    let mut client = office.client().await;
    let starts_before = support::office_client::records_of(office.records_path()).len();

    let request = json!({"target_agent_id": member, "text": DIRECTIVE});
    let answer = answer_of(&send_directive(&token, &server_file, &request).await);

    assert_eq!(answer["error"]["code"], "refused", "{answer}");
    // The wire gives every `Invalid` refusal the prefix "invalid: ", as it
    // does for the refusal of an agent that does not run.
    assert_eq!(
        answer["error"]["message"],
        format!("invalid: {NOT_CONTINUABLE_TEXT}"),
        "{answer}"
    );
    let sender_entries = actions_of(&mut client, &lead).await;
    let refusal = sender_entries
        .iter()
        .find(|entry| entry["action"] == "directive")
        .expect("the refusal is recorded for the sender");
    assert!(
        refusal["result"]
            .as_str()
            .is_some_and(|result| result.contains(NOT_CONTINUABLE_TEXT)),
        "{refusal}"
    );
    assert_eq!(
        refusal["actor"],
        json!(format!("agent:{lead}")),
        "{refusal}"
    );
    let started = actions_of(&mut client, &member)
        .await
        .iter()
        .filter(|entry| entry["action"] == "wake")
        .count();
    assert_eq!(started, 0, "nothing starts");
    assert_eq!(
        support::office_client::records_of(office.records_path()).len(),
        starts_before
    );
    assert_eq!(client.status_of(&member).await, "asleep");
    office.serving.stop().await;
}

#[tokio::test]
async fn an_agent_made_start_of_an_asleep_member_stays_a_start_with_a_new_session_and_no_wake() {
    let office = office_with_fast_wake().await;
    office
        .clis
        .add("claude", &continuable_member_cli(office.records_path()));
    let (_lead, member, token, server_file) = lead_over_asleep_member(&office, "claude").await;
    let mut client = office.client().await;
    let before = support::office_client::records_of(office.records_path()).len();

    let started = call_helper(
        "agent.start",
        &token,
        &server_file,
        &json!({"agent_id": member}),
    )
    .await;

    assert!(started.status.success(), "{started:?}");
    let records = support::office_client::wait_for_records(office.records_path(), before + 1).await;
    let new_run = records.last().expect("the new run");
    assert_ne!(
        new_run.arguments.first().map(String::as_str),
        Some("--resume")
    );
    let wakes = actions_of(&mut client, &member)
        .await
        .iter()
        .filter(|entry| entry["action"] == "wake")
        .count();
    assert_eq!(wakes, 0, "an agent-made start is not a wake (PB-8)");
    office.serving.stop().await;
}

#[tokio::test]
async fn an_agent_made_stop_of_an_asleep_member_makes_it_stopped() {
    let office = office_with_fast_wake().await;
    office
        .clis
        .add("claude", &continuable_member_cli(office.records_path()));
    let (_lead, member, token, server_file) = lead_over_asleep_member(&office, "claude").await;
    let mut client = office.client().await;

    let stopped = call_helper(
        "agent.stop",
        &token,
        &server_file,
        &json!({"agent_id": member}),
    )
    .await;

    assert!(stopped.status.success(), "{stopped:?}");
    client.wait_for_status(&member, "stopped").await;
    office.serving.stop().await;
}

#[tokio::test]
async fn a_report_to_an_asleep_parent_answers_with_its_place_and_the_wake_and_records_the_reporter_as_actor()
 {
    let office = office_with_fast_wake().await;
    office
        .clis
        .add("claude", &continuable_member_cli(office.records_path()));
    let (_lead, member, _token, _server_file) = lead_over_asleep_member(&office, "claude").await;
    let records = office.records_path();
    let folder = records.display();
    office.clis.add(
        "leaf-cli",
        &format!("env > {folder}/leaf.part\nmv {folder}/leaf.part {folder}/leaf.env\nsleep 600\n"),
    );
    let mut client = office.client().await;
    let leaf = client.create_agent(&office, "Leaf", "leaf-cli", None).await;
    place(&office, &leaf, Role::Member, Some(&member));
    client.start(&leaf).await;
    let (token, server_file) = credential_in(records, "leaf.env").await;

    let request = json!({"kind": "info", "text": DIRECTIVE});
    let outcome = call_helper("report.send", &token, &server_file, &request).await;

    let answer = answer_of(&outcome);
    assert_eq!(
        answer["result"],
        json!({"receiver": "parent", "delivery": "waiting", "position": 1, "wake": WAKE_ANSWER}),
        "{answer}"
    );
    let typed = records.join("typed");
    wait_for("the report in the continued session", || {
        fs::read_to_string(&typed)
            .ok()
            .filter(|text| text.contains(DIRECTIVE))
    })
    .await;
    let wakes: Vec<Value> = actions_of(&mut client, &member)
        .await
        .into_iter()
        .filter(|entry| entry["action"] == "wake")
        .collect();
    assert_eq!(wakes.len(), 1, "{wakes:?}");
    assert_eq!(
        wakes[0]["actor"],
        json!(format!("agent:{leaf}")),
        "{wakes:?}"
    );
    assert_eq!(wakes[0]["detail"], "a report from Leaf", "{wakes:?}");
    office.serving.stop().await;
}
