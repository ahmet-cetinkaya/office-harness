// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The kept answers from Needs you across an end of the server (0055, T8b,
//! D6, D8) through the real 0063 start step on a scratch data folder, and one
//! real office that types a kept answer after the agent continues. Each lab
//! test seeds a kept answer row and the item that witnesses it the way an
//! end of the server leaves them, starts the server again, and reads the
//! action records, the item, and the queue.

mod support;

use std::fs;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use agent_domain::enums::AgentStatus;
use hierarchy_application::commands::send_directive::{
    AnswerEntry, AnswerItemState, Origin, Sender, WaitingDirective,
};
use kernel::{AgentId, Timestamp};
use notification_application::commands::needs_you::AnswerOutcome;
use notification_domain::{AnswerState, ItemReport, NeedsYouItem};
use office_harnessd::bootstrap::Services;
use rusqlite::params;
use serde_json::json;
use support::fake_cli::FakeClis;
use support::kept_lab::{
    Lab, QUEUE_LIMIT, Restarted, Seed, assert_nothing, entry, make_table_readable,
    make_table_unreadable,
};
use support::office_client::{Client, Office};
use tokio::time::sleep;

const ANSWER_RECORD: &str = "answer";
const SESSION: &str = "session-1";
const ANSWER_TEXT: &str = "use option B";
const REPORT_TEXT: &str = "Use option A or B?";
const REPORT_AT_MILLIS: i64 = 1_700_000_000_000;
const CUT_OFF_DETAIL: &str = "answer cut off, it may have reached the agent: use option B";
const CUT_OFF_REASON: &str = "cut off, it may have reached the agent";
const LOST_DETAIL: &str = "answer lost at the start";
const LOST_REASON: &str = "lost at the start";
const ASLEEP_REASON: &str = "the background server ended before the wake";
const TOO_LONG_REASON: &str = "the target did not run again within 24 hours";
const SECONDS_PER_HOUR: i64 = 3600;
const MILLIS_PER_SECOND: i64 = 1000;
const MARGIN_SECONDS: i64 = 120;
const POLL: Duration = Duration::from_millis(25);
const WAIT_LIMIT: Duration = Duration::from_secs(60);
/// How long a test watches for something that must not happen.
const NOTHING_MORE_WAIT: Duration = Duration::from_millis(1500);

fn answer_entry(target: AgentId, awaiting_wake: bool) -> WaitingDirective {
    entry(
        Sender::Person,
        target,
        ANSWER_TEXT,
        Origin::Answer(AnswerEntry {
            quoted: None,
            session: SESSION.to_owned(),
            item_state: AnswerItemState {
                report_id: None,
                event_id: "event-1".to_owned(),
            },
            awaiting_wake,
        }),
    )
}

fn report() -> ItemReport {
    ItemReport::new(
        "question".to_owned(),
        REPORT_TEXT.to_owned(),
        Timestamp::from_unix_millis(REPORT_AT_MILLIS),
    )
}

/// What a seeded server left for one agent: a kept answer row, and an item
/// that names it, in the state `shown`.
struct KeptAnswer {
    entry: WaitingDirective,
}

impl KeptAnswer {
    /// A kept answer of `target` as the accept leaves it: the row, and the
    /// item in `waits`.
    fn accepted(seed: &Seed, target: AgentId) -> Self {
        Self::kept(seed, target, false)
    }

    /// As `accepted`, with the typing begun.
    fn typed(seed: &Seed, target: AgentId) -> Self {
        Self::kept(seed, target, true)
    }

    fn kept(seed: &Seed, target: AgentId, typing_begun: bool) -> Self {
        let kept = Self {
            entry: answer_entry(target, false),
        };
        seed.keep(&kept.entry, typing_begun);
        kept.give_item(&seed.services);
        kept
    }

    fn give_item(&self, services: &Services) {
        let target = self.entry.target;
        services
            .needs_you_bridge
            .record_report(target, report(), None, || {});
        let item = services
            .notification
            .needs_you
            .item_of(target)
            .expect("item")
            .expect("the agent has an item");
        services
            .notification
            .needs_you
            .keep_waiting_answer(item, self.entry_id_text(), None)
            .expect("answer waits");
    }

    fn entry_id_text(&self) -> String {
        self.entry.entry_id.as_uuid_text()
    }

    /// An outcome that the seeded server wrote to the item before the end.
    fn settle(&self, services: &Services, outcome: AnswerOutcome) {
        services
            .notification
            .needs_you
            .settle_answer(self.entry.target, &self.entry_id_text(), outcome)
            .expect("settle");
    }
}

fn item_of(restarted: &Restarted, target: AgentId) -> Option<NeedsYouItem> {
    restarted
        .services
        .notification
        .needs_you
        .item_of(target)
        .expect("item")
}

fn answer_of(restarted: &Restarted, target: AgentId) -> notification_domain::ItemAnswer {
    item_of(restarted, target)
        .expect("the agent has an item")
        .answer
        .expect("the item shows an answer")
}

fn details(lab: &Lab, target: AgentId) -> Vec<String> {
    lab.records(Some(target), ANSWER_RECORD)
        .into_iter()
        .map(|record| record.detail.expect("detail"))
        .collect()
}

fn now_millis() -> i64 {
    i64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time")
            .as_millis(),
    )
    .expect("millis")
}

fn stamp_kept_since(seed: &Seed, target: AgentId, at_millis: i64) {
    seed.connection()
        .execute(
            "UPDATE hierarchy_kept_entries SET kept_since = ?2 WHERE target_id = ?1",
            params![target.to_string(), at_millis],
        )
        .expect("stamp");
}

async fn wait_until(what: &str, mut check: impl FnMut() -> bool) {
    let deadline = Instant::now() + WAIT_LIMIT;
    while !check() {
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        sleep(POLL).await;
    }
}

// SC-015: the stop came after the typing began and before any outcome.
#[tokio::test]
async fn a_crash_after_typing_began_with_the_item_waiting_gives_one_cut_off_record_with_the_text() {
    let lab = Lab::new();
    let seed = lab.seed();
    drop(KeptAnswer::typed(&seed, seed.member));
    let member = seed.member;
    drop(seed);

    let restarted = lab.restart().await;

    assert_eq!(details(&lab, member), [CUT_OFF_DETAIL]);
    let answer = answer_of(&restarted, member);
    assert_eq!(answer.state, AnswerState::NotDelivered);
    assert_eq!(answer.reason.as_deref(), Some(CUT_OFF_REASON));
    assert_eq!(answer.text.as_deref(), Some(ANSWER_TEXT));
    assert_nothing(&lab.records(Some(member), "directive"));
    assert_eq!(lab.kept_row_count(), 0);
    assert_eq!(restarted.waiting_count(member), 0);
    sleep(NOTHING_MORE_WAIT).await;
    assert_eq!(
        details(&lab, member).len(),
        1,
        "nothing is reconciled later"
    );
}

// D6: the item changed before the row went, so the outcome is recorded.
#[tokio::test]
async fn a_crash_between_the_item_update_and_the_row_drop_removes_the_row_with_no_second_record() {
    for settle in [Settle::Unsubmit, Settle::SubmitKeepingTheItem] {
        let lab = Lab::new();
        let seed = lab.seed();
        let kept = KeptAnswer::typed(&seed, seed.member);
        let shown = settle.apply(&seed.services, &kept);
        let member = seed.member;
        drop(seed);

        let restarted = lab.restart().await;

        assert_nothing(&lab.records(Some(member), ANSWER_RECORD));
        assert_eq!(lab.kept_row_count(), 0);
        assert_eq!(restarted.waiting_count(member), 0);
        assert_eq!(answer_of(&restarted, member).state, shown);
    }
}

#[derive(Clone, Copy)]
enum Settle {
    Unsubmit,
    SubmitKeepingTheItem,
}

impl Settle {
    /// Writes the item as the outcome left it, and gives its state.
    fn apply(self, services: &Services, kept: &KeptAnswer) -> AnswerState {
        match self {
            Self::Unsubmit => {
                kept.settle(
                    services,
                    AnswerOutcome::Unsubmitted {
                        reason: "no Enter".to_owned(),
                    },
                );
                AnswerState::TypedNotSent
            }
            Self::SubmitKeepingTheItem => {
                // A report that came after the answer keeps the item.
                services
                    .needs_you_bridge
                    .record_report(kept.entry.target, report(), None, || {});
                kept.settle(services, AnswerOutcome::Submitted);
                AnswerState::Settled
            }
        }
    }
}

// D6, OD-14: the item left, so it proves nothing and the row is cut off.
#[tokio::test]
async fn a_crash_after_a_submit_that_removed_the_item_cuts_the_row_off_once() {
    let lab = Lab::new();
    let seed = lab.seed();
    let kept = KeptAnswer::typed(&seed, seed.member);
    kept.settle(&seed.services, AnswerOutcome::Submitted);
    let member = seed.member;
    drop(seed);

    let restarted = lab.restart().await;

    assert!(item_of(&restarted, member).is_none());
    assert_eq!(details(&lab, member), [CUT_OFF_DETAIL]);
    assert_eq!(lab.kept_row_count(), 0);
}

// D6: a whole-table read failure marked the item lost, and the row survived.
#[tokio::test]
async fn a_row_whose_item_shows_not_delivered_is_removed_with_no_record_and_never_queued() {
    let lab = Lab::new();
    let seed = lab.seed();
    let kept = KeptAnswer::accepted(&seed, seed.member);
    kept.settle(&seed.services, AnswerOutcome::Lost);
    let member = seed.member;
    drop(seed);

    let restarted = lab.restart().await;

    assert_nothing(&lab.records(Some(member), ANSWER_RECORD));
    assert_eq!(lab.kept_row_count(), 0);
    assert_eq!(restarted.waiting_count(member), 0);
    assert_eq!(
        answer_of(&restarted, member).state,
        AnswerState::NotDelivered
    );
}

// FR-003, SC-015: the 24 hours of 0063 withdraw an answer through its port.
#[tokio::test]
async fn a_kept_answer_of_an_interrupted_agent_is_withdrawn_after_24_hours_and_not_before() {
    let lab = Lab::new();
    let seed = lab.seed();
    drop(KeptAnswer::accepted(&seed, seed.member));
    let fresh_member = seed.add_interrupted_member("Fresh");
    drop(KeptAnswer::accepted(&seed, fresh_member));
    let now = now_millis();
    let due_at = now - (24 * SECONDS_PER_HOUR + MARGIN_SECONDS) * MILLIS_PER_SECOND;
    let fresh_at = now - (24 * SECONDS_PER_HOUR - MARGIN_SECONDS) * MILLIS_PER_SECOND;
    stamp_kept_since(&seed, seed.member, due_at);
    stamp_kept_since(&seed, fresh_member, fresh_at);
    let member = seed.member;
    drop(seed);

    let restarted = lab.restart().await;

    wait_until("the due answer to be withdrawn", || {
        restarted.waiting_count(member) == 0
    })
    .await;
    sleep(NOTHING_MORE_WAIT).await;
    let records = lab.records(Some(member), ANSWER_RECORD);
    assert_eq!(records.len(), 1, "{records:?}");
    assert!(records[0].actor.contains("user"), "{}", records[0].actor);
    let detail = records[0].detail.as_deref().expect("detail");
    assert!(detail.contains(TOO_LONG_REASON), "{detail}");
    assert!(detail.contains(ANSWER_TEXT), "{detail}");
    assert_nothing(&lab.records(Some(member), "directive"));
    let answer = answer_of(&restarted, member);
    assert_eq!(answer.state, AnswerState::NotDelivered);
    assert_eq!(answer.reason.as_deref(), Some(TOO_LONG_REASON));
    assert_eq!(answer.text.as_deref(), Some(ANSWER_TEXT));
    assert_eq!(restarted.waiting_count(fresh_member), 1, "none at 23h58m");
    assert_nothing(&lab.records(Some(fresh_member), ANSWER_RECORD));
    assert_eq!(
        answer_of(&restarted, fresh_member).state,
        AnswerState::Waits
    );
    drop(restarted);

    let again = lab.restart().await;

    assert_eq!(
        lab.records(Some(member), ANSWER_RECORD).len(),
        1,
        "nothing is reconciled at the next start"
    );
    assert_eq!(answer_of(&again, member).state, AnswerState::NotDelivered);
}

// D6: the row went and the item did not change.
#[tokio::test]
async fn an_item_that_waits_for_an_answer_with_no_row_is_lost_once_with_no_text() {
    let lab = Lab::new();
    let seed = lab.seed();
    drop(KeptAnswer::accepted(&seed, seed.member));
    seed.connection()
        .execute("DELETE FROM hierarchy_kept_entries", [])
        .expect("delete");
    let member = seed.member;
    drop(seed);

    let restarted = lab.restart().await;

    assert_eq!(details(&lab, member), [LOST_DETAIL]);
    let answer = answer_of(&restarted, member);
    assert_eq!(answer.state, AnswerState::NotDelivered);
    assert_eq!(answer.reason.as_deref(), Some(LOST_REASON));
    assert_eq!(answer.text, None);
    drop(restarted);
    drop(lab.restart().await);
    assert_eq!(details(&lab, member).len(), 1, "recorded once");
}

// FR-003 step 4: the unreadable row counts as lost like any entry.
#[tokio::test]
async fn an_unreadable_answer_row_is_counted_lost_and_its_item_is_lost_at_the_start() {
    let lab = Lab::new();
    let seed = lab.seed();
    let kept = KeptAnswer::accepted(&seed, seed.member);
    seed.damage(&kept.entry);
    let member = seed.member;
    drop(seed);

    let restarted = lab.restart().await;

    assert_eq!(lab.records(Some(member), "entries_lost").len(), 1);
    assert_eq!(details(&lab, member), [LOST_DETAIL]);
    assert_eq!(answer_of(&restarted, member).text, None);
    assert_eq!(lab.kept_row_count(), 0);
}

// SC-015: no wake of its own survives a stop.
#[tokio::test]
async fn a_kept_answer_of_an_asleep_agent_is_withdrawn_at_the_start_and_never_drained() {
    let lab = Lab::new();
    let seed = lab.seed();
    seed.services
        .agents
        .update_status(seed.member, AgentStatus::Asleep)
        .expect("status");
    drop(KeptAnswer::accepted(&seed, seed.member));
    let member = seed.member;
    drop(seed);

    let restarted = lab.restart().await;

    assert_eq!(restarted.waiting_count(member), 0);
    sleep(NOTHING_MORE_WAIT).await;
    let records = lab.records(Some(member), ANSWER_RECORD);
    assert_eq!(records.len(), 1, "{records:?}");
    let detail = records[0].detail.as_deref().expect("detail");
    assert!(detail.contains(ASLEEP_REASON), "{detail}");
    assert!(detail.contains(ANSWER_TEXT), "{detail}");
    assert_nothing(&lab.records(Some(member), "directive"));
    let answer = answer_of(&restarted, member);
    assert_eq!(answer.state, AnswerState::NotDelivered);
    assert_eq!(answer.reason.as_deref(), Some(ASLEEP_REASON));
    assert_eq!(answer.text.as_deref(), Some(ANSWER_TEXT));
    assert_eq!(lab.kept_row_count(), 0);
}

// D5, SC-015: an answer sits outside the cap of 20.
#[tokio::test]
async fn a_target_with_20_kept_directives_and_a_kept_answer_restores_all_21() {
    let lab = Lab::new();
    let seed = lab.seed();
    for number in 0..QUEUE_LIMIT {
        seed.keep_directive(&format!("directive {number}"));
    }
    drop(KeptAnswer::accepted(&seed, seed.member));
    let member = seed.member;
    drop(seed);

    let restarted = lab.restart().await;

    assert_eq!(restarted.waiting_count(member), QUEUE_LIMIT + 1);
    assert_nothing(&lab.records(Some(member), "entries_lost"));
    assert_nothing(&lab.notifications());
    assert_nothing(&lab.records(Some(member), ANSWER_RECORD));
    assert_eq!(answer_of(&restarted, member).state, AnswerState::Waits);
}

// D5: the queue never holds two answers of one target.
#[tokio::test]
async fn a_second_answer_row_of_a_target_is_lost_and_counted() {
    let lab = Lab::new();
    let seed = lab.seed();
    drop(KeptAnswer::accepted(&seed, seed.member));
    seed.keep(&answer_entry(seed.member, false), false);
    let member = seed.member;
    drop(seed);

    let restarted = lab.restart().await;

    assert_eq!(restarted.waiting_count(member), 1);
    assert_eq!(lab.records(Some(member), "entries_lost").len(), 1);
    assert_eq!(answer_of(&restarted, member).state, AnswerState::Waits);
}

// D8: of two answer rows of a target, the one that its item waits for stays.
#[tokio::test]
async fn of_two_answer_rows_of_a_target_the_one_that_the_item_waits_for_stays() {
    let lab = Lab::new();
    let seed = lab.seed();
    seed.keep(&answer_entry(seed.member, false), false);
    let named = KeptAnswer::accepted(&seed, seed.member);
    let member = seed.member;
    drop(seed);

    let restarted = lab.restart().await;

    let listed = restarted
        .services
        .hierarchy
        .send_directive
        .waiting_list(member)
        .expect("list")
        .entries;
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].entry_id.as_uuid_text(), named.entry_id_text());
    assert_eq!(lab.records(Some(member), "entries_lost").len(), 1);
    assert_eq!(answer_of(&restarted, member).state, AnswerState::Waits);
}

// D6, OD-14: a table that cannot be read or cleared leaves the row, the item
// shows the answer not delivered, and the next start removes the row with no
// record and never types it.
#[tokio::test]
async fn a_row_that_survived_an_unreadable_table_is_removed_at_the_next_start_with_no_record() {
    let lab = Lab::new();
    let seed = lab.seed();
    drop(KeptAnswer::accepted(&seed, seed.member));
    let connection = seed.connection();
    make_table_unreadable(&connection);
    connection
        .execute_batch(
            "CREATE TRIGGER keep_rows BEFORE DELETE ON hierarchy_kept_entries \
             BEGIN SELECT RAISE(ABORT, 'delete refused'); END",
        )
        .expect("trigger");
    let member = seed.member;
    drop(connection);
    drop(seed);

    let first = lab.restart().await;

    assert_eq!(lab.kept_row_count(), 1, "the row survives");
    assert_eq!(answer_of(&first, member).state, AnswerState::NotDelivered);
    let recorded = details(&lab, member).len();
    drop(first);
    let connection = lab.database();
    connection
        .execute_batch("DROP TRIGGER keep_rows")
        .expect("drop trigger");
    make_table_readable(&connection);
    drop(connection);

    let second = lab.restart().await;

    assert_eq!(lab.kept_row_count(), 0);
    assert_eq!(details(&lab, member).len(), recorded, "no new record");
    assert_eq!(second.waiting_count(member), 0, "never typed");
    assert_eq!(answer_of(&second, member).state, AnswerState::NotDelivered);
}

// D8: the wake never survives a stop, so a restored answer blocks nothing.
#[tokio::test]
async fn a_kept_answer_never_comes_back_awaiting_a_wake() {
    let lab = Lab::new();
    let seed = lab.seed();
    let waiting = answer_entry(seed.member, true);
    seed.keep(&waiting, false);
    let member = seed.member;
    drop(seed);

    let restarted = lab.restart().await;

    let loaded = restarted
        .services
        .hierarchy
        .kept_store
        .load()
        .expect("load")
        .readable;
    assert_eq!(loaded.len(), 1);
    let answer = loaded[0].entry.origin.answer().expect("an answer");
    assert!(!answer.awaiting_wake);
    let listed = restarted
        .services
        .hierarchy
        .send_directive
        .waiting_list(member)
        .expect("list")
        .entries;
    assert_eq!(listed.len(), 1);
    assert!(
        !listed[0].waits_for_wake,
        "the restored entry blocks nothing"
    );
}

// D8: an answer that an earlier step settled is never also reconciled as
// lost, also when its row could not be removed at that start.
#[tokio::test]
async fn an_answer_settled_by_a_step_is_never_also_reconciled_as_lost_while_its_row_stays() {
    let lab = Lab::new();
    let seed = lab.seed();
    let asleep = seed.other;
    seed.services
        .agents
        .update_status(asleep, AgentStatus::Asleep)
        .expect("status");
    drop(KeptAnswer::typed(&seed, seed.member));
    drop(KeptAnswer::accepted(&seed, asleep));
    let connection = seed.connection();
    connection
        .execute_batch(
            "CREATE TRIGGER keep_rows BEFORE DELETE ON hierarchy_kept_entries \
             BEGIN SELECT RAISE(ABORT, 'delete refused'); END",
        )
        .expect("trigger");
    let member = seed.member;
    drop(connection);
    drop(seed);

    let blocked = lab.restart().await;

    for agent in [member, asleep] {
        assert_nothing(&lab.records(Some(agent), ANSWER_RECORD));
        assert_eq!(answer_of(&blocked, agent).state, AnswerState::Waits);
    }
    assert_eq!(lab.kept_row_count(), 2, "the rows stay");
    drop(blocked);
    lab.database()
        .execute_batch("DROP TRIGGER keep_rows")
        .expect("drop trigger");

    let _freed = lab.restart().await;

    assert_eq!(details(&lab, member), [CUT_OFF_DETAIL]);
    let withdrawn = details(&lab, asleep);
    assert_eq!(withdrawn.len(), 1, "{withdrawn:?}");
    assert!(withdrawn[0].contains(ASLEEP_REASON), "{withdrawn:?}");
    for agent in [member, asleep] {
        assert!(
            details(&lab, agent)
                .iter()
                .all(|detail| detail != LOST_DETAIL),
            "no answer is lost"
        );
    }
    assert_eq!(lab.kept_row_count(), 0);
}

/// The fake `claude`: a first run works without end, and a continued run
/// shows its prompt and keeps what it is typed.
const CONTINUES_AND_TAKES_THE_LINE: &str = "R=RECORDS\nif [ \"$1\" = --resume ]; then echo ready; stty raw echo; cat >> \"$R/typed\"; else i=0; while :; do i=$((i+1)); echo \"tick $i\"; sleep 0.1; done; fi\n";

// US3 scenario 5: the same session continues and the kept answer is typed
// once. The crash during a wake leaves the same kept row, because
// `awaiting_wake` is kept in memory only.
#[tokio::test]
async fn a_kept_answer_is_typed_once_after_the_agent_continues_the_same_session() {
    let office = Box::pin(Office::open_with_options(
        FakeClis::new(),
        office_harnessd::server::ServerOptions::default(),
    ))
    .await;
    let script = CONTINUES_AND_TAKES_THE_LINE
        .replace("RECORDS", &office.records_path().display().to_string());
    office.clis.add("claude", &script);
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "claude", None).await;
    let session = client.start(&agent).await["id"]
        .as_str()
        .expect("session id")
        .to_owned();
    client.wait_for_status(&agent, "working").await;
    let agent_id = AgentId::from_uuid_text(&agent).expect("agent id");
    record_report_of(&office, agent_id);
    let accepted = answer_to(&mut client, &agent).await;
    assert_eq!(accepted["ok"], true, "{accepted}");
    drop(client);

    let office = Box::pin(office.restart_editing(
        support::office_client::Leave::ByCrash,
        office_harnessd::server::ServerOptions::default(),
        |_| {},
    ))
    .await;

    let mut client = office.client().await;
    let continued = client
        .ask("session.continue", json!({"session_id": session}))
        .await;
    assert_eq!(continued["ok"], true, "{continued}");
    let typed = office.records_path().join("typed");
    wait_until("the answer to be typed", || {
        fs::read_to_string(&typed).is_ok_and(|text| text.ends_with('\r'))
    })
    .await;
    sleep(NOTHING_MORE_WAIT).await;
    let text = fs::read_to_string(&typed).expect("typed");
    assert_eq!(text.matches(ANSWER_TEXT).count(), 1, "{text:?}");
    Box::pin(office.serving.stop()).await;
}

fn record_report_of(office: &Office, agent: AgentId) {
    office
        .serving
        .office
        .services
        .needs_you_bridge
        .record_report(agent, report(), None, || {});
}

async fn answer_to(client: &mut Client, agent: &str) -> serde_json::Value {
    let listed = client.ask("needs_you.list", json!({})).await;
    let item = listed["result"]["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|item| item["agent_id"] == agent)
        .cloned()
        .expect("the agent has an item");
    client
        .ask(
            "needs_you.answer",
            json!({
                "agent_id": agent,
                "text": ANSWER_TEXT,
                "report_id": item["report"]["id"],
                "event_id": item["event_id"],
            }),
        )
        .await
}
