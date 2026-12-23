// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! Sleep and wake by agents (0088 FR-007 to FR-009, US5, SC-007, SC-008)
//! through a real server, real agent sessions, and the real helper: a CEO or
//! a team lead puts an idle agent of its subtree to sleep and wakes an asleep
//! one, under the role, subtree, hold, and limit rules of its other
//! lifecycle requests, with the agent as actor.

mod support;

use std::time::{Duration, Instant};

use hierarchy_domain::Role;
use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use support::archive_office::{busy_until, mark_archived, place, running_placed};
use support::fake_cli::FakeClis;
use support::office_client::{
    Client, ENDLESS_TYPING_PAUSE, Office, QUEUE_KEEPS_AWAKE, error_text, recording_body, records_of,
};
use support::secret_agents::{Caller, actions_of, call, kind_entries};

const CHECK_PERIOD: Duration = Duration::from_secs(2);
const RESULT_WAIT: Duration = Duration::from_secs(60);
const STATUS_EVENT_WAIT: Duration = Duration::from_secs(2);
const ASK_LIMIT: Duration = Duration::from_secs(20);
const ASK_POLL: Duration = Duration::from_millis(25);
const NOTICE_POLL: Duration = Duration::from_millis(100);
const KEEPS_RUNNING: &str = "echo ready; sleep 30";
const ENDS_AT_ONCE: &str = "echo 'the session cannot be continued'; exit 1";
/// The first run of a fake CLI waits for the sleep; every later run follows
/// the test's behavior.
const FIRST_RUN_WAITS: &str =
    "if [ ! -e first-run-done ]; then : > first-run-done; echo ready; sleep 30; fi";
/// How long the status of an agent that got text may take to settle.
const INPUT_SETTLE: Duration = Duration::from_millis(1_500);
/// The longest agent name the office takes.
const LONG_NAME_CHARS: usize = 64;
const ASKED_BY: &str = "asked_by";
const IDLE_MINUTES: &str = "idle_minutes";
const NOT_ASLEEP: &str = "the agent is not asleep";
const ON_ITS_OWN: &str = "an agent does not act on itself";
const LIFECYCLE_LIMIT: &str = "starts, stops, new tasks, sleeps, and wakes by one agent";
const LIMIT_REFUSALS_BEFORE_HOLD: usize = 3;
const KINDS: [&str; 2] = ["agent.sleep", "agent.wake"];

/// A running CEO whose subtree the tests fill.
struct Fixture {
    office: Office,
    client: Client,
    ceo_id: String,
    ceo: Caller,
}

async fn fixture() -> Fixture {
    fixture_with_typing_pause(ServerOptions::default().person_typing_pause).await
}

async fn fixture_with_typing_pause(person_typing_pause: Duration) -> Fixture {
    let office = Office::open_with_options(
        FakeClis::new(),
        ServerOptions {
            resume_check_period: CHECK_PERIOD,
            person_typing_pause,
            ..ServerOptions::default()
        },
    )
    .await;
    let mut client = office.client().await;
    let (ceo_id, ceo) =
        running_placed(&office, &mut client, "ceo", (Role::Ceo, None), "echo ready").await;
    Fixture {
        office,
        client,
        ceo_id,
        ceo,
    }
}

/// A `claude` stand-in: `on_resume` runs for `--resume`, `on_new` for a new
/// session after the first run.
fn claude_body(office: &Office, on_resume: &str, on_new: &str) -> String {
    recording_body(
        office.records_path(),
        &format!(
            "cd {}\n{FIRST_RUN_WAITS}\ncase \"$1\" in --resume) {on_resume};; *) {on_new};; esac",
            office.records_path().display()
        ),
    )
}

fn reason_of(answer: &Value) -> &str {
    error_text(answer).1
}

impl Fixture {
    /// An agent that waits for input, placed under `parent`.
    async fn idle_member(&mut self, name: &str, command: &str, role: Role, parent: &str) -> String {
        let agent = self
            .client
            .create_agent(&self.office, name, command, None)
            .await;
        place(&self.office, &agent, role, Some(parent));
        self.client.start(&agent).await;
        self.client
            .wait_for_status(&agent, "waiting_for_input")
            .await;
        agent
    }

    /// An idle member that can call as itself, with `command` named as it.
    async fn calling_member(&mut self, name: &str, role: Role, parent: &str) -> (String, Caller) {
        let (agent, caller) = running_placed(
            &self.office,
            &mut self.client,
            name,
            (role, Some(parent)),
            "echo ready",
        )
        .await;
        self.client
            .wait_for_status(&agent, "waiting_for_input")
            .await;
        (agent, caller)
    }

    async fn plain_member(&mut self, name: &str) -> String {
        self.office.clis.add("plain-cli", KEEPS_RUNNING);
        let ceo = self.ceo_id.clone();
        self.idle_member(name, "plain-cli", Role::Lead, &ceo).await
    }

    /// Waits until the item of the agent says that it asks permission.
    async fn wait_for_permission_ask(&mut self, agent: &str) {
        let deadline = tokio::time::Instant::now() + ASK_LIMIT;
        loop {
            let listed = self.client.ask("needs_you.list", json!({})).await;
            let asks = listed["result"]["items"]
                .as_array()
                .expect("items")
                .iter()
                .any(|item| item["agent_id"] == agent && item["kind"] == "permission_asked");
            if asks {
                return;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "no ask of {agent}: {listed}"
            );
            tokio::time::sleep(ASK_POLL).await;
        }
    }

    async fn status(&mut self, agent: &str) -> String {
        self.client.status_of(agent).await
    }

    async fn ceo_asks(&self, kind: &str, agent: &str) -> Value {
        call(&self.ceo, kind, &json!({"agent_id": agent})).await
    }

    async fn refusals_of(&mut self, who: &str) -> Vec<String> {
        let entries = actions_of(&mut self.client, who).await;
        kind_entries(&entries, "refused")
            .iter()
            .filter_map(|entry| entry["result"].as_str().map(str::to_owned))
            .collect()
    }

    /// Asks as the CEO and asserts a refusal that names `reason` and is
    /// recorded once more with the CEO as actor.
    async fn assert_ceo_refused(&mut self, kind: &str, agent: &str, reason: &str) {
        let ceo = self.ceo_id.clone();
        let before = self.refusals_of(&ceo).await.len();

        let answer = self.ceo_asks(kind, agent).await;

        assert_eq!(answer["ok"], false, "{kind}: {answer}");
        assert!(
            reason_of(&answer).contains(reason),
            "{kind}: wanted {reason:?} in {answer}"
        );
        let refusals = self.refusals_of(&ceo).await;
        assert_eq!(refusals.len(), before + 1, "{kind}: {refusals:?}");
        assert!(
            refusals.last().is_some_and(|text| text.contains(reason)),
            "{refusals:?}"
        );
    }

    /// The CEO puts the member to sleep and the status shows it.
    async fn put_to_sleep(&mut self, agent: &str) {
        let answer = self.ceo_asks("agent.sleep", agent).await;
        assert_eq!(answer["ok"], true, "{answer}");
        self.client.wait_for_status(agent, "asleep").await;
    }

    async fn wake_results_of(&mut self, watcher: &mut Client, agent: &str) -> Vec<String> {
        let mut names = Vec::new();
        loop {
            let event = tokio::time::timeout(RESULT_WAIT, watcher.next_event("wake.result"))
                .await
                .expect("a wake result");
            if event["agent_id"] != agent {
                continue;
            }
            names.push(event["result"].as_str().expect("result").to_owned());
            if event["is_final"] == true {
                return names;
            }
        }
    }

    async fn notifications(&mut self) -> Vec<Value> {
        let listed = self.client.ask("notification.list", json!({})).await;
        listed["result"].as_array().expect("rows").clone()
    }

    /// Neither a sleep nor a wake notifies the person.
    async fn assert_only_waiting_notices(&mut self) {
        let notices = self.notifications().await;
        assert!(
            notices
                .iter()
                .all(|row| row["event"] == "waiting_for_input"),
            "{notices:?}"
        );
    }

    /// The notices about one agent. The notice of a wait follows the status,
    /// so this waits for the first one.
    async fn notices_of(&mut self, agent: &str) -> Vec<Value> {
        let deadline = Instant::now() + RESULT_WAIT;
        loop {
            let mut notices = self.notifications().await;
            notices.retain(|row| row["agent_id"] == agent);
            if !notices.is_empty() {
                return notices;
            }
            assert!(Instant::now() < deadline, "no notice for {agent}");
            tokio::time::sleep(NOTICE_POLL).await;
        }
    }

    async fn holds_of(&mut self, agent: &str) -> Vec<Value> {
        let holds = self.client.ask("hold.list", json!({})).await;
        holds["result"]["agents"]
            .as_array()
            .expect("holds")
            .iter()
            .filter(|hold| hold["agent_id"] == agent)
            .cloned()
            .collect()
    }
}

/// US5/S1 and SC-007: the CEO puts an idle member to sleep, with the CEO as
/// actor and the reason that names it, no notice for the person, and the
/// status event within 2 seconds.
#[tokio::test]
async fn a_ceo_puts_an_idle_member_to_sleep_as_the_actor_with_no_notification() {
    let mut fixture = fixture().await;
    let member = fixture.plain_member("Ana").await;
    let mut watcher = fixture.office.client().await;
    let notices_before = fixture.notices_of(&member).await;

    let answer = fixture.ceo_asks("agent.sleep", &member).await;

    assert_eq!(answer["ok"], true, "{answer}");
    assert_eq!(
        answer["result"],
        json!({"agent_id": member, "status": "asleep"})
    );
    let event = tokio::time::timeout(STATUS_EVENT_WAIT, async {
        loop {
            let event = watcher.next_event("agent.status").await;
            if event["agent_id"] == member.as_str() && event["status"] == "asleep" {
                return event;
            }
        }
    })
    .await;
    assert!(event.is_ok(), "no asleep status event within 2 seconds");
    assert_eq!(fixture.status(&member).await, "asleep");
    let entries = actions_of(&mut fixture.client, &member).await;
    let sleeps = kind_entries(&entries, "sleep");
    assert_eq!(sleeps.len(), 1, "{entries:?}");
    assert_eq!(sleeps[0]["actor"], format!("agent:{}", fixture.ceo_id));
    assert_eq!(sleeps[0]["detail"], "put to sleep by ceo");
    assert_eq!(fixture.notices_of(&member).await, notices_before);
    // The CEO may wait again meanwhile: the office types its startup report,
    // which names the asleep member, to the idle CEO.
    fixture.assert_only_waiting_notices().await;
    fixture.office.serving.stop().await;
}

/// SC-007: a team lead puts a member of its own team to sleep.
#[tokio::test]
async fn a_team_lead_puts_a_member_of_its_own_team_to_sleep() {
    let mut fixture = fixture().await;
    let ceo = fixture.ceo_id.clone();
    let (lead, lead_caller) = fixture.calling_member("Lead", Role::Lead, &ceo).await;
    fixture.office.clis.add("plain-cli", KEEPS_RUNNING);
    let member = fixture
        .idle_member("Ana", "plain-cli", Role::Member, &lead)
        .await;

    let answer = call(&lead_caller, "agent.sleep", &json!({"agent_id": member})).await;

    assert_eq!(answer["ok"], true, "{answer}");
    fixture.client.wait_for_status(&member, "asleep").await;
    let entries = actions_of(&mut fixture.client, &member).await;
    let sleeps = kind_entries(&entries, "sleep");
    assert_eq!(sleeps[0]["actor"], format!("agent:{lead}"), "{entries:?}");
    assert_eq!(sleeps[0]["detail"], "put to sleep by Lead");
    fixture.office.serving.stop().await;
}

/// US5/S2: a member that works and one with a running child are refused with
/// the condition, and each refusal is recorded.
#[tokio::test]
async fn a_member_that_works_or_has_a_running_child_is_refused_with_the_condition() {
    let mut fixture = fixture().await;
    let records = fixture.office.records_path().to_path_buf();
    fixture.office.clis.add(
        "busy-cli",
        &format!("echo ready; {}", busy_until(&records, "stop-busy")),
    );
    let ceo = fixture.ceo_id.clone();
    let working = fixture
        .client
        .create_agent(&fixture.office, "Busy", "busy-cli", None)
        .await;
    place(&fixture.office, &working, Role::Lead, Some(&ceo));
    fixture.client.start(&working).await;
    fixture.client.wait_for_status(&working, "working").await;
    fixture
        .assert_ceo_refused("agent.sleep", &working, "is not waiting for input")
        .await;

    let (lead, _) = fixture.calling_member("Lead", Role::Lead, &ceo).await;
    fixture.office.clis.add("child-cli", KEEPS_RUNNING);
    fixture
        .idle_member("Child", "child-cli", Role::Member, &lead)
        .await;
    fixture
        .assert_ceo_refused("agent.sleep", &lead, "one of its children runs")
        .await;
    fixture.office.serving.stop().await;
}

/// SC-007: a directive that waits in the queue of an idle member refuses the
/// sleep. A person's Enter leaves no text at the input line, so the queue is
/// the only reason.
#[tokio::test]
async fn a_member_with_a_queued_directive_is_refused_with_the_condition() {
    let mut fixture = fixture_with_typing_pause(ENDLESS_TYPING_PAUSE).await;
    let member = fixture.plain_member("Queued").await;
    fixture.client.press_enter(&member).await;
    // The input flips the status for a moment; the watch outlasts the flip.
    tokio::time::sleep(INPUT_SETTLE).await;
    fixture
        .client
        .wait_for_status(&member, "waiting_for_input")
        .await;
    assert_eq!(fixture.office.sleep_refusal(&member), None);
    let directive = call(
        &fixture.ceo,
        "directive.send",
        &json!({"target_agent_id": member, "text": "check the build"}),
    )
    .await;
    assert_eq!(directive["result"]["delivery"], "waiting", "{directive}");

    fixture
        .assert_ceo_refused("agent.sleep", &member, QUEUE_KEEPS_AWAKE)
        .await;
    assert_eq!(fixture.status(&member).await, "waiting_for_input");
    fixture.office.serving.stop().await;
}

/// US5/S2: an open question on the screen and text at the input line.
#[tokio::test]
async fn an_open_question_and_text_at_the_input_line_refuse_the_sleep() {
    let mut fixture = fixture().await;
    fixture
        .office
        .clis
        .add("asking-cli", "echo 'Overwrite the file? (y/n)'; sleep 30");
    let ceo = fixture.ceo_id.clone();
    let asking = fixture
        .idle_member("Asking", "asking-cli", Role::Lead, &ceo)
        .await;
    fixture
        .assert_ceo_refused("agent.sleep", &asking, "open question")
        .await;
    // The reason stays the same once the question is an ask in Needs you, and
    // after the person dismissed that item (0093/FR-001).
    fixture.wait_for_permission_ask(&asking).await;
    fixture
        .assert_ceo_refused("agent.sleep", &asking, "open question")
        .await;
    fixture.client.dismiss_needs_you(&asking).await;
    fixture
        .assert_ceo_refused("agent.sleep", &asking, "open question")
        .await;

    let typing = fixture.plain_member("Typing").await;
    let typed = fixture
        .client
        .ask(
            "terminal.input",
            json!({"agent_id": typing, "data": "aGk="}),
        )
        .await;
    assert_eq!(typed["ok"], true, "{typed}");
    // The input flips the status for a moment; the watch outlasts the flip.
    tokio::time::sleep(INPUT_SETTLE).await;
    fixture
        .client
        .wait_for_status(&typing, "waiting_for_input")
        .await;
    fixture
        .assert_ceo_refused("agent.sleep", &typing, "text waits at its input line")
        .await;
    assert_eq!(fixture.status(&typing).await, "waiting_for_input");
    fixture.office.serving.stop().await;
}

/// The role, self, subtree, and archive rules refuse before any effect, each
/// recorded with the caller as actor, for a sleep and for a wake.
#[tokio::test]
async fn the_role_self_subtree_and_archive_rules_refuse_a_sleep_and_a_wake_and_record_each() {
    let mut fixture = fixture().await;
    let ceo = fixture.ceo_id.clone();
    let (lead, lead_caller) = fixture.calling_member("Lead", Role::Lead, &ceo).await;
    let (other_lead, _) = fixture.calling_member("Other", Role::Lead, &ceo).await;
    let (_, sibling_caller) = fixture.calling_member("Sibling", Role::Member, &lead).await;
    fixture.office.clis.add("plain-cli", KEEPS_RUNNING);
    let target = fixture
        .idle_member("Target", "plain-cli", Role::Member, &lead)
        .await;
    let stranger = fixture
        .idle_member("Stranger", "plain-cli", Role::Member, &other_lead)
        .await;
    fixture.office.clis.add("archived-cli", KEEPS_RUNNING);
    let archived = fixture
        .idle_member("Gone", "archived-cli", Role::Lead, &ceo)
        .await;
    mark_archived(&fixture.office, &archived);

    for kind in KINDS {
        let sibling = call(&sibling_caller, kind, &json!({"agent_id": target})).await;
        assert_eq!(sibling["ok"], false, "{kind}: {sibling}");
        assert!(reason_of(&sibling).contains("member"), "{kind}: {sibling}");
        let outside = call(&lead_caller, kind, &json!({"agent_id": stranger})).await;
        assert_eq!(outside["ok"], false, "{kind}: {outside}");
        assert!(
            reason_of(&outside).contains("is not a descendant of"),
            "{kind}: {outside}"
        );
        fixture.assert_ceo_refused(kind, &ceo, ON_ITS_OWN).await;
        fixture
            .assert_ceo_refused(kind, &archived, "archived")
            .await;
    }
    for who in [&lead, &ceo] {
        assert!(!fixture.refusals_of(who).await.is_empty(), "{who}");
    }
    assert_eq!(fixture.status(&target).await, "waiting_for_input");
    assert_eq!(fixture.status(&stranger).await, "waiting_for_input");
    fixture.office.serving.stop().await;
}

/// A smuggled `actor` is refused first, for both kinds, and recorded.
#[tokio::test]
async fn a_smuggled_actor_is_refused_for_a_sleep_and_a_wake() {
    let mut fixture = fixture().await;
    let member = fixture.plain_member("Ana").await;
    let ceo = fixture.ceo_id.clone();
    let before = fixture.refusals_of(&ceo).await.len();

    for kind in KINDS {
        let answer = call(
            &fixture.ceo,
            kind,
            &json!({"agent_id": member, "actor": "user"}),
        )
        .await;
        assert_eq!(answer["ok"], false, "{kind}: {answer}");
        assert!(reason_of(&answer).contains("\"actor\""), "{kind}: {answer}");
    }

    assert_eq!(fixture.refusals_of(&ceo).await.len(), before + 2);
    assert_eq!(fixture.status(&member).await, "waiting_for_input");
    fixture.office.serving.stop().await;
}

/// US5/S3: the CEO wakes the asleep member; its last session continues, the
/// CEO is the actor, and the answer carries the result and its text.
#[tokio::test]
async fn a_ceo_wakes_an_asleep_member_into_its_last_session_as_the_actor() {
    let mut fixture = fixture().await;
    fixture.office.clis.add(
        "claude",
        &claude_body(&fixture.office, KEEPS_RUNNING, KEEPS_RUNNING),
    );
    let ceo = fixture.ceo_id.clone();
    let member = fixture.idle_member("Ana", "claude", Role::Lead, &ceo).await;
    fixture.put_to_sleep(&member).await;
    let mut watcher = fixture.office.client().await;

    let answer = fixture.ceo_asks("agent.wake", &member).await;

    assert_eq!(answer["ok"], true, "{answer}");
    assert_eq!(answer["result"]["agent_id"], member.as_str());
    assert_eq!(answer["result"]["result"], "continued", "{answer}");
    assert!(
        answer["result"]["text"]
            .as_str()
            .is_some_and(|text| !text.is_empty())
    );
    let names = fixture.wake_results_of(&mut watcher, &member).await;
    assert_eq!(names, ["checking", "continued"]);
    let entries = actions_of(&mut fixture.client, &member).await;
    let wakes = kind_entries(&entries, "wake");
    assert_eq!(wakes.len(), 1, "{entries:?}");
    assert_eq!(wakes[0]["actor"], format!("agent:{ceo}"));
    assert!(
        records_of(fixture.office.records_path())
            .last()
            .is_some_and(|record| record
                .arguments
                .first()
                .is_some_and(|arg| arg == "--resume")),
        "the last run continued the session"
    );
    fixture.assert_only_waiting_notices().await;
    fixture.office.serving.stop().await;
}

/// A wake of an agent that is not asleep is refused and starts nothing.
#[tokio::test]
async fn a_wake_of_an_agent_that_is_not_asleep_is_refused_and_starts_nothing() {
    let mut fixture = fixture().await;
    fixture.office.clis.add(
        "claude",
        &claude_body(&fixture.office, KEEPS_RUNNING, KEEPS_RUNNING),
    );
    let ceo = fixture.ceo_id.clone();
    let member = fixture.idle_member("Ana", "claude", Role::Lead, &ceo).await;
    let runs_before = records_of(fixture.office.records_path()).len();

    fixture
        .assert_ceo_refused("agent.wake", &member, NOT_ASLEEP)
        .await;

    assert_eq!(fixture.status(&member).await, "waiting_for_input");
    assert_eq!(records_of(fixture.office.records_path()).len(), runs_before);
    fixture.office.serving.stop().await;
}

/// The fallback of 0013 applies: a refused continue gets one new session.
#[tokio::test]
async fn a_wake_whose_continue_is_refused_gets_a_new_session() {
    let mut fixture = fixture().await;
    fixture.office.clis.add(
        "claude",
        &claude_body(&fixture.office, ENDS_AT_ONCE, KEEPS_RUNNING),
    );
    let ceo = fixture.ceo_id.clone();
    let member = fixture.idle_member("Ana", "claude", Role::Lead, &ceo).await;
    fixture.put_to_sleep(&member).await;

    let answer = fixture.ceo_asks("agent.wake", &member).await;

    assert_eq!(answer["ok"], true, "{answer}");
    assert_eq!(answer["result"]["result"], "new_session", "{answer}");
    fixture.office.serving.stop().await;
}

/// The resume hold of 0013 applies: a wake that fails twice holds the agent
/// and the result says so.
#[tokio::test]
async fn a_wake_that_fails_twice_holds_the_agent_and_says_so() {
    let mut fixture = fixture().await;
    fixture.office.clis.add(
        "claude",
        &claude_body(&fixture.office, ENDS_AT_ONCE, ENDS_AT_ONCE),
    );
    let ceo = fixture.ceo_id.clone();
    let member = fixture.idle_member("Ana", "claude", Role::Lead, &ceo).await;
    fixture.put_to_sleep(&member).await;

    let answer = fixture.ceo_asks("agent.wake", &member).await;

    assert_eq!(answer["ok"], true, "{answer}");
    assert_eq!(answer["result"]["result"], "held", "{answer}");
    assert_eq!(fixture.holds_of(&member).await.len(), 1);
    fixture.office.serving.stop().await;
}

/// The sign-in check of 0019 applies to the wake of an agent.
#[tokio::test]
async fn a_wake_of_a_cli_that_is_not_signed_in_ends_held_with_the_reason() {
    let mut fixture = fixture().await;
    let records = fixture.office.records_path().display().to_string();
    fixture.office.clis.add_with_status_answer(
        "claude",
        &format!(
            "if [ \"$1 $2\" = 'auth status' ]; then if [ -e {records}/not-signed ]; \
             then echo 'Not logged in.' >&2; exit 1; fi; exit 0; fi"
        ),
        &claude_body(&fixture.office, KEEPS_RUNNING, KEEPS_RUNNING),
    );
    let ceo = fixture.ceo_id.clone();
    let member = fixture.idle_member("Ana", "claude", Role::Lead, &ceo).await;
    fixture.put_to_sleep(&member).await;
    std::fs::write(fixture.office.records_path().join("not-signed"), "").expect("marker");

    let answer = fixture.ceo_asks("agent.wake", &member).await;

    assert_eq!(answer["ok"], true, "{answer}");
    assert_eq!(answer["result"]["result"], "held", "{answer}");
    assert!(
        answer["result"]["text"]
            .as_str()
            .is_some_and(|text| text.contains("not signed in")),
        "{answer}"
    );
    fixture.office.serving.stop().await;
}

/// US5/S4 and SC-008: the office hold, a hold on the asker, and a hold on
/// the target each refuse a sleep and a wake, and each refusal is recorded.
#[tokio::test]
async fn every_hold_refuses_a_sleep_and_a_wake() {
    for kind in KINDS {
        let mut fixture = fixture().await;
        fixture.office.clis.add(
            "claude",
            &claude_body(&fixture.office, KEEPS_RUNNING, KEEPS_RUNNING),
        );
        let ceo = fixture.ceo_id.clone();
        let member = fixture.idle_member("Ana", "claude", Role::Lead, &ceo).await;
        let wanted_status = if kind == "agent.wake" {
            fixture.put_to_sleep(&member).await;
            "asleep"
        } else {
            "waiting_for_input"
        };
        for scope in [
            json!({}),
            json!({"agent_id": ceo}),
            json!({"agent_id": member}),
        ] {
            let set = fixture.client.ask("hold.set", scope.clone()).await;
            assert_eq!(set["ok"], true, "{set}");

            fixture.assert_ceo_refused(kind, &member, "hold").await;

            assert_eq!(
                fixture.status(&member).await,
                wanted_status,
                "{kind} {scope}"
            );
            let released = fixture.client.ask("hold.release", scope).await;
            assert_eq!(released["ok"], true, "{released}");
        }
        fixture.office.serving.stop().await;
    }
}

/// US5/S4: the 11th lifecycle request in 60 seconds is refused with the
/// new name of the limit, and 3 refusals put the agent on hold, for a sleep
/// and for a wake.
#[tokio::test]
async fn the_eleventh_request_is_refused_by_the_limit_and_three_refusals_hold_the_caller() {
    for kind in KINDS {
        let mut fixture = fixture().await;
        let member = fixture.plain_member("Ana").await;
        // A request the use case refuses still counts toward the limit.
        for _ in 0..10 {
            let answer = fixture.ceo_asks(kind, &member).await;
            let reason = answer["error"]["message"].as_str().unwrap_or_default();
            assert!(!reason.contains("limit"), "{kind}: {answer}");
        }

        let limit = format!("the limit \"{LIFECYCLE_LIMIT}\" allows 10 per 60 seconds");
        for _ in 0..LIMIT_REFUSALS_BEFORE_HOLD {
            let answer = fixture.ceo_asks(kind, &member).await;
            assert_eq!(reason_of(&answer), limit, "{kind}: {answer}");
        }

        let ceo = fixture.ceo_id.clone();
        let holds = fixture.holds_of(&ceo).await;
        assert_eq!(holds.len(), 1, "{kind}: {holds:?}");
        assert_eq!(holds[0]["set_by"], "office");
        fixture.office.serving.stop().await;
    }
}

/// Name reuse: the person's client still gets the refusals of its own
/// connection for both kinds, and nothing happens.
#[tokio::test]
async fn the_desktop_client_still_gets_the_refusals_of_its_own_connection() {
    let mut fixture = fixture().await;
    let member = fixture.plain_member("Ana").await;

    let sleep = fixture
        .client
        .ask(
            "agent.sleep",
            json!({"agent_id": member, "idle_minutes": 5}),
        )
        .await;
    let wake = fixture
        .client
        .ask("agent.wake", json!({"agent_id": member}))
        .await;

    assert_eq!(
        error_text(&sleep),
        ("invalid", "agent.sleep is made by the office only")
    );
    assert_eq!(
        error_text(&wake),
        ("invalid", "agent.wake is made by wake.start only")
    );
    assert_eq!(fixture.status(&member).await, "waiting_for_input");
    fixture.office.serving.stop().await;
}

/// The reason of a conflict keeps the status even when the name is long.
#[tokio::test]
async fn a_long_target_name_keeps_the_status_in_the_refusal() {
    let mut fixture = fixture().await;
    let name = "N".repeat(LONG_NAME_CHARS);
    fixture.office.clis.add("plain-cli", KEEPS_RUNNING);
    let ceo = fixture.ceo_id.clone();
    let member = fixture
        .idle_member(&name, "plain-cli", Role::Lead, &ceo)
        .await;
    fixture.put_to_sleep(&member).await;

    fixture
        .assert_ceo_refused("agent.sleep", &member, "it is asleep")
        .await;
    fixture.office.serving.stop().await;
}

/// A sleep is refused while a wake of the target runs, and recorded.
#[tokio::test]
async fn a_sleep_is_refused_while_the_target_is_being_woken() {
    let mut fixture = fixture().await;
    fixture.office.clis.add(
        "claude",
        &claude_body(&fixture.office, KEEPS_RUNNING, KEEPS_RUNNING),
    );
    let ceo = fixture.ceo_id.clone();
    let member = fixture.idle_member("Ana", "claude", Role::Lead, &ceo).await;
    fixture.put_to_sleep(&member).await;
    let woken = fixture
        .client
        .ask("wake.start", json!({"agent_id": member}))
        .await;
    assert_eq!(woken["ok"], true, "{woken}");

    fixture
        .assert_ceo_refused("agent.sleep", &member, "the agent is being woken")
        .await;
    fixture.office.serving.stop().await;
}

/// The office's own fields are not the agent's to send: each is refused as
/// invalid and recorded, and nothing happens.
#[tokio::test]
async fn the_fields_of_the_office_sleep_are_refused_and_recorded() {
    let mut fixture = fixture().await;
    let member = fixture.plain_member("Ana").await;
    let ceo = fixture.ceo_id.clone();
    for kind in KINDS {
        for (field, value) in [(ASKED_BY, json!("boss")), (IDLE_MINUTES, json!(5))] {
            let before = fixture.refusals_of(&ceo).await.len();

            let answer = call(
                &fixture.ceo,
                kind,
                &json!({"agent_id": member, field: value}),
            )
            .await;

            assert_eq!(error_text(&answer).0, "invalid", "{kind} {field}: {answer}");
            assert!(reason_of(&answer).contains(field), "{kind}: {answer}");
            let refusals = fixture.refusals_of(&ceo).await;
            assert_eq!(refusals.len(), before + 1, "{kind} {field}: {refusals:?}");
        }
    }
    assert_eq!(fixture.status(&member).await, "waiting_for_input");
    fixture.office.serving.stop().await;
}
