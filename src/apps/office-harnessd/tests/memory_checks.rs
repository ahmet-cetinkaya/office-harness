// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The daily check of the memories (0101/FR-008, SC-007) through a real server
//! with a set clock. The rules of each flag are tested on the store; here
//! stand the folder of the project, the days, and the answers.

mod support;

use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Duration;

use jiff::tz::TimeZone;
use kernel::Timestamp;
use office_harnessd::bridges::ScheduleTime;
use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use support::archive_office::ok;
use support::fake_cli::FakeClis;
use support::memory_office::{Fixture, seed};
use support::office_client::{Client, Leave, Office, error_text};
use support::secret_agents::call;
use tokio::time::{sleep, timeout};

const TICK: Duration = Duration::from_millis(50);
/// Long enough for several rounds of the check.
const SEVERAL_ROUNDS: Duration = Duration::from_millis(400);
const CHECK_LIMIT: Duration = Duration::from_secs(20);
const DAY_MS: i64 = 24 * 60 * 60 * 1_000;
const NEAR_CAP: usize = 180;

/// The clock of the check, which starts with the real one that the writes use.
#[derive(Debug)]
struct SetClock(AtomicI64);

impl SetClock {
    /// The server keeps a reference for as long as it runs.
    fn leak() -> &'static Self {
        let now = jiff::Timestamp::now().as_millisecond();
        Box::leak(Box::new(Self(AtomicI64::new(now))))
    }

    fn pass_days(&self, days: i64) {
        self.0.fetch_add(days * DAY_MS, Ordering::SeqCst);
    }
}

impl ScheduleTime for SetClock {
    fn now(&self) -> Timestamp {
        Timestamp::from_unix_millis(self.0.load(Ordering::SeqCst))
    }

    fn zone(&self) -> TimeZone {
        TimeZone::UTC
    }
}

fn options(clock: &'static SetClock) -> ServerOptions {
    ServerOptions {
        memory_check_tick: TICK,
        schedule_time: Some(clock),
        ..ServerOptions::default()
    }
}

async fn open(clock: &'static SetClock) -> Fixture {
    let office = Box::pin(Office::open_with_options(FakeClis::new(), options(clock))).await;
    Box::pin(Fixture::in_office(office)).await
}

async fn list(client: &mut Client, scope: &Value) -> Value {
    ok(client, "memory.list", json!({"scope": scope})).await
}

/// The list after a check at the time of the clock.
async fn checked(client: &mut Client, scope: &Value, clock: &SetClock) -> Value {
    let now = json!(clock.now());
    timeout(CHECK_LIMIT, async {
        loop {
            let list = list(client, scope).await;
            if list["checks"]["last_check_at"] == now {
                return list;
            }
            sleep(TICK).await;
        }
    })
    .await
    .expect("a check in time")
}

/// The title and the reason of each flag, sorted.
fn flags_in(list: &Value) -> Vec<(String, String)> {
    let mut flags: Vec<(String, String)> = Vec::new();
    for item in list["items"].as_array().expect("items") {
        let own = item["flags"].as_array().expect("flags");
        let is_marked = item["marks"]
            .as_array()
            .expect("marks")
            .contains(&json!("needs_look"));
        assert_eq!(is_marked, !own.is_empty(), "{item}");
        flags.extend(own.iter().map(|flag| {
            let word = |value: &Value| value.as_str().expect("a word").to_owned();
            (word(&item["title"]), word(&flag["reason"]))
        }));
    }
    flags.sort();
    flags
}

fn flagged(title: &str, reason: &str) -> (String, String) {
    (title.to_owned(), reason.to_owned())
}

/// What the entries say, without what the check may keep about them.
fn kept_words(fixture: &Fixture) -> Vec<(String, i64, i64)> {
    fixture
        .database()
        .prepare(
            "SELECT title || text || state, version, changed_at FROM memory_entries ORDER BY id",
        )
        .expect("query")
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .expect("rows")
        .collect::<rusqlite::Result<_>>()
        .expect("entries")
}

/// Every look at a saved source is done.
async fn sources_seen(fixture: &Fixture) {
    timeout(CHECK_LIMIT, async {
        while fixture.count("memory_entries WHERE source IS NOT NULL AND source_was_file IS NULL")
            > 0
        {
            sleep(TICK).await;
        }
    })
    .await
    .expect("a look in time");
}

#[tokio::test]
async fn each_reason_is_flagged_and_nothing_else() {
    let clock = SetClock::leak();
    let mut fixture = open(clock).await;
    let scope = json!({"kind": "project", "id": fixture.project});
    let folder = fixture.office.work_path().to_owned();
    std::fs::create_dir(format!("{folder}/docs")).expect("docs");
    let absolute = format!("{folder}/docs/kept.md");
    for file in ["gone.md", "kept.md"] {
        std::fs::write(format!("{folder}/docs/{file}"), "x").expect("file");
    }
    let entries = [
        ("The port of the tests", None),
        ("The ports of the tests", None),
        ("Release steps", Some("docs/gone.md")),
        ("Branch names", Some(absolute.as_str())),
        ("Commit rules", Some("945cbbd")),
        ("Style guide", Some("https://example.com/guide")),
        ("Shared drive", Some("//server/share/a.md")),
        ("Parent folder", Some("../elsewhere.md")),
        ("Old plan", Some("docs/never.md")),
        ("Who reviews", None),
    ];
    for (title, source) in entries {
        let words = json!({"title": title, "text": "x", "kind": "fact", "source": source,
                           "scope": scope});
        ok(&mut fixture.client, "memory.save", words).await;
    }
    sources_seen(&fixture).await;
    let words = kept_words(&fixture);

    std::fs::remove_file(format!("{folder}/docs/gone.md")).expect("remove");
    clock.pass_days(1);
    let after_a_day = checked(&mut fixture.client, &scope, clock).await;
    let expected = [
        flagged("Release steps", "source_gone"),
        flagged("The port of the tests", "similar_title"),
        flagged("The ports of the tests", "similar_title"),
    ];
    assert_eq!(flags_in(&after_a_day), expected);
    assert_eq!(after_a_day["counts"]["needs_look"], 3);
    assert_eq!(after_a_day["checks"]["sources_checked"], true);
    assert_eq!(after_a_day["checks"]["is_near_cap"], false);

    clock.pass_days(90);
    let unread = checked(&mut fixture.client, &scope, clock).await;
    let not_read = flags_in(&unread)
        .iter()
        .filter(|(_, reason)| reason == "not_read")
        .count();
    assert_eq!(not_read, entries.len());
    assert_eq!(kept_words(&fixture), words, "a check changes no entry");

    let id = &unread["items"][0]["entry_id"];
    let title = unread["items"][0]["title"].as_str().expect("title");
    call(&fixture.max.caller, "memory.get", &json!({"entry_id": id})).await;
    let read = list(&mut fixture.client, &scope).await;
    assert!(!flags_in(&read).contains(&flagged(title, "not_read")));
    let entry = ok(&mut fixture.client, "memory.entry", json!({"entry_id": id})).await;
    let item = &read["items"][0];
    assert_eq!(entry["flags"], item["flags"]);
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_folder_that_is_missing_sets_no_flag_and_shows() {
    let clock = SetClock::leak();
    let mut fixture = open(clock).await;
    let scope = json!({"kind": "team", "id": fixture.web});
    let project = tempfile::tempdir().expect("folder");
    std::fs::write(project.path().join("port.md"), "x").expect("file");
    let moved = json!({"project_id": fixture.project, "folder": project.path(),
                       "expected_folder": fixture.office.work_path()});
    ok(&mut fixture.client, "project.set_folder", moved).await;
    let words = json!({"title": "Port", "text": "x", "kind": "fact", "source": "port.md",
                       "scope": scope});
    ok(&mut fixture.client, "memory.save", words).await;
    sources_seen(&fixture).await;

    project.close().expect("remove");
    clock.pass_days(1);
    let checked = checked(&mut fixture.client, &scope, clock).await;

    assert_eq!(checked["checks"]["sources_checked"], false);
    assert_eq!(flags_in(&checked), Vec::new());
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_server_that_was_off_for_days_checks_once() {
    let clock = SetClock::leak();
    let mut fixture = open(clock).await;
    let scope = json!({"kind": "team", "id": fixture.ops});
    let titles: Vec<String> = (1..=NEAR_CAP as u64)
        .map(|number| format!("{:016x}", number.wrapping_mul(0x9E37_79B9_7F4A_7C15)))
        .collect();
    seed(&fixture.database(), ("team", &fixture.ops), &titles, "x");
    let first = checked(&mut fixture.client, &scope, clock).await;
    assert_eq!(first["checks"]["is_near_cap"], true);

    let Fixture { office, client, .. } = fixture;
    drop(client);
    clock.pass_days(5);
    let office = Box::pin(office.restart_editing(Leave::Normally, options(clock), |_| ())).await;
    let mut client = office.client().await;
    let after = checked(&mut client, &scope, clock).await;
    sleep(SEVERAL_ROUNDS).await;
    let later = list(&mut client, &scope).await;
    assert_eq!(later["revision"], after["revision"], "one check");
    office.serving.stop().await;
}

#[tokio::test]
async fn the_person_turns_the_check_off_and_every_window_learns_it() {
    let clock = SetClock::leak();
    let mut fixture = open(clock).await;
    let scope = json!({"kind": "team", "id": fixture.web});
    seed(
        &fixture.database(),
        ("team", &fixture.web),
        &["Port".to_owned()],
        "x",
    );
    let before = checked(&mut fixture.client, &scope, clock).await;
    assert_eq!(flags_in(&before), [flagged("Port", "not_read")]);
    let mut second = fixture.office.client().await;

    let off = json!({"scope": scope, "daily_check": false});
    let answer = ok(&mut fixture.client, "memory.checks.set", off).await;
    assert_eq!(answer, json!({}));
    let news = timeout(CHECK_LIMIT, second.next_event("memory.changed"))
        .await
        .expect("an event in time");
    assert_eq!(news["scope"], scope);
    clock.pass_days(2);
    sleep(SEVERAL_ROUNDS).await;
    let after = list(&mut second, &scope).await;
    assert_eq!(after["checks"]["daily_check"], false);
    assert_eq!(
        after["checks"]["last_check_at"],
        before["checks"]["last_check_at"]
    );
    assert_eq!(flags_in(&after), Vec::new());

    let gone = json!({"scope": {"kind": "team", "id": "gone"}, "daily_check": true});
    let refused = fixture.client.ask("memory.checks.set", gone).await;
    assert_eq!(error_text(&refused).0, "not_found");
    fixture.office.serving.stop().await;
}
