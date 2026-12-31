// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The search by meaning (0120) through a real server, real agent sessions,
//! and a model program of the test.

mod support;

use std::collections::HashSet;
use std::fs;
use std::time::{Duration, Instant};

use office_harnessd::bridges::MeaningOptions;
use office_harnessd::server::ServerOptions;
use rusqlite::Connection;
use serde_json::{Value, json};
use support::archive_office::ok;
use support::backup_transfer::export_text;
use support::fake_cli::FakeClis;
use support::memory_office::{Fixture, added, archive_agent, seed, started};
use support::model_program::{FakeModelProgram, MODEL, OTHER_MODEL, SLOW, THINGS, UNREADABLE};
use support::office_client::{Client, Leave, Office, wait_for};
use support::secret_agents::{call, save};
use tokio::time::sleep;

const READY_LIMIT: Duration = Duration::from_secs(60);
/// The bound of 0100/SC-004.
const SEARCH_BOUND: Duration = Duration::from_secs(1);
const SOON: Duration = Duration::from_millis(20);
const NO_ENTRY: &str = "No entry has every word. These have some of them.";
const NEAR: &str =
    "No entry has every word. These may be near in meaning, or have some of the words.";
const VALUE: &str = "Marker-Value-0120";

/// The usual addresses are the ones of the test, so that no test asks a
/// program of the person. Such options live as long as the process.
fn options(sight_lifetime: Duration, usual_addresses: [&'static str; 2]) -> ServerOptions {
    ServerOptions {
        meaning: Box::leak(Box::new(MeaningOptions {
            usual_addresses,
            sight_lifetime,
            first_retry: SOON,
            ask_secrets_every: MeaningOptions::USUAL.ask_secrets_every,
        })),
        ..ServerOptions::default()
    }
}

async fn open(sight_lifetime: Duration, usual_addresses: [&'static str; 2]) -> Fixture {
    let options = options(sight_lifetime, usual_addresses);
    let office = Box::pin(Office::open_with_options(FakeClis::new(), options)).await;
    let mut fixture = Box::pin(Fixture::in_office(office)).await;
    fixture
        .client
        .set_setting("limit_memory_writes_per_agent", "100")
        .await;
    fixture
}

/// An address of this computer where nothing answers.
const NOWHERE: [&str; 2] = ["http://127.0.0.1:9", "http://127.0.0.1:9"];

async fn open_quiet() -> Fixture {
    open(Duration::from_mins(1), NOWHERE).await
}

fn switch_on(program: &FakeModelProgram, model: &str) -> Value {
    json!({"enabled": true, "address": program.address, "model": model,
           "confirmed_reach": "this_computer"})
}

async fn standing(client: &mut Client) -> Value {
    ok(client, "memory.meaning.get", json!({})).await
}

/// Waits for the state, with every entry prepared or failed.
async fn wait_for_state(client: &mut Client, state: &str) -> Value {
    let since = Instant::now();
    loop {
        let now = standing(client).await;
        let count = |field: &str| now[field].as_u64().expect("number");
        let is_done = state != "ready" || count("prepared") + count("failed") == count("total");
        if now["state"] == state && is_done {
            return now;
        }
        assert!(since.elapsed() < READY_LIMIT, "no {state}: {now}");
        sleep(SOON).await;
    }
}

async fn ready_with(fixture: &mut Fixture, program: &FakeModelProgram) -> Value {
    let answer = ok(
        &mut fixture.client,
        "memory.meaning.set",
        switch_on(program, MODEL),
    )
    .await;
    assert_eq!(answer["enabled"], true, "{answer}");
    wait_for_state(&mut fixture.client, "ready").await
}

/// One entry of the team for each thing.
fn seed_things(fixture: &Fixture) -> Vec<String> {
    let titles: Vec<String> = THINGS
        .iter()
        .map(|(_, kept)| format!("About the {kept}"))
        .collect();
    seed(&fixture.database(), ("team", &fixture.web), &titles, "note")
}

async fn search(fixture: &Fixture, query: &str) -> Value {
    let fields = json!({"query": query});
    call(&fixture.max.caller, "memory.search", &fields).await["result"].clone()
}

fn titles(found: &Value) -> Vec<String> {
    found["entries"]
        .as_array()
        .expect("entries")
        .iter()
        .map(|entry| entry["title"].as_str().expect("title").to_owned())
        .collect()
}

/// SC-001.
#[tokio::test]
async fn nothing_goes_out_while_it_is_off() {
    let (first, second) = (
        FakeModelProgram::open().await,
        FakeModelProgram::open().await,
    );
    // The options take addresses that live as long as the process.
    let usual = [&first, &second].map(|program| &*program.address.clone().leak());
    let mut fixture = open(Duration::ZERO, usual).await;
    for number in 0..20 {
        let fields = json!({"title": format!("Note {number}"), "text": "a car", "kind": "fact"});
        let kept = call(&fixture.max.caller, "memory.add", &fields).await;
        assert_eq!(kept["ok"], true, "{kept}");
    }
    for _ in 0..50 {
        assert_eq!(search(&fixture, "automobile").await["entries"], json!([]));
    }
    assert_eq!(standing(&mut fixture.client).await["state"], "off");
    assert_eq!((first.requests(), second.requests()), (0, 0));
    assert_eq!(fixture.count("memory_vectors"), 0);

    // Only the dialog asks, and it sends no text.
    let found = ok(&mut fixture.client, "memory.meaning.models", json!({})).await;
    let programs = found["programs"].as_array().expect("programs");
    assert_eq!(programs.len(), 2, "{found}");
    assert_eq!(programs[0]["address"], first.address);
    assert_eq!(programs[0]["program"], "ollama");
    assert_eq!(programs[0]["reach"], "this_computer");
    assert_eq!(
        programs[0]["models"],
        json!([{"name": MODEL, "size_bytes": 319_000_000},
               {"name": OTHER_MODEL, "size_bytes": 319_000_000}])
    );
    assert!(first.texts().is_empty() && second.texts().is_empty());
    fixture.office.serving.stop().await;
}

/// SC-002: other words, a stopped program, and a model that was unloaded.
#[tokio::test]
async fn a_search_in_other_words_finds_the_entry_and_never_waits_long() {
    let mut program = FakeModelProgram::open().await;
    // Each search looks first whether the program still offers the model.
    let mut fixture = open(Duration::ZERO, NOWHERE).await;
    seed_things(&fixture);
    ready_with(&mut fixture, &program).await;
    for (asked, kept) in THINGS {
        let found = search(&fixture, asked).await;
        assert_eq!(titles(&found)[0], format!("About the {kept}"), "{found}");
        assert_eq!(found["message"], NEAR);
        assert_eq!(found["more"], 0);
        assert_eq!(found["entries"].as_array().map(Vec::len), Some(5));
    }

    for _ in 0..3 {
        program.change(|behavior| behavior.load = Duration::from_secs(3));
        let since = Instant::now();
        assert_eq!(search(&fixture, "automobile").await["entries"], json!([]));
        assert!(since.elapsed() < SEARCH_BOUND, "{:?}", since.elapsed());
        // One request runs on, and the next search asks nothing.
        let asked = program.texts().len();
        assert_eq!(search(&fixture, "automobile").await["entries"], json!([]));
        assert_eq!(program.texts().len(), asked);
        sleep(Duration::from_secs(5)).await;
        assert_eq!(
            titles(&search(&fixture, "automobile").await)[0],
            "About the car"
        );
    }

    program.stop();
    for (asked, _) in THINGS {
        let since = Instant::now();
        assert_eq!(search(&fixture, asked).await["entries"], json!([]));
        assert!(since.elapsed() < SEARCH_BOUND, "{:?}", since.elapsed());
    }
    let away = wait_for_state(&mut fixture.client, "unavailable").await;
    assert_eq!(away["reason"], "program_unreachable");
    program.start_again().await;
    wait_for_state(&mut fixture.client, "ready").await;
    assert_eq!(
        titles(&search(&fixture, "automobile").await)[0],
        "About the car"
    );
    fixture.office.serving.stop().await;
}

/// The words come first, and nothing that they find gets lost (SC-009).
#[tokio::test]
async fn the_words_come_first_and_lose_nothing() {
    let program = FakeModelProgram::open().await;
    let mut fixture = open_quiet().await;
    seed_things(&fixture);
    let database = fixture.database();
    let both = ["Blue one".to_owned(), "Blue two".to_owned()];
    seed(&database, ("team", &fixture.web), &both, "paint");
    ready_with(&mut fixture, &program).await;

    let found = search(&fixture, "blue paint").await;
    let shown = titles(&found);
    assert_eq!(shown.len(), 7, "{found}");
    assert_eq!(
        shown[..2].iter().collect::<HashSet<_>>(),
        both.iter().collect()
    );
    assert_eq!(
        found["message"],
        "5 of these do not have every word. They may be near in meaning."
    );

    // An entry without a vector that has 3 of the 4 words.
    let one = ["Red green white".to_owned()];
    let late = seed(&database, ("team", &fixture.web), &one, "x").remove(0);
    assert_eq!(fixture.count("memory_vectors"), 12);
    for (asked, _) in THINGS.iter().cycle().take(30) {
        let found = search(&fixture, &format!("red green white {asked}")).await;
        let ids = found["entries"].as_array().expect("entries");
        assert!(ids.iter().any(|entry| entry["id"] == *late), "{found}");
        assert_eq!(found["message"], NEAR);
    }

    // A page mark, no word, and five matches ask the model nothing.
    let many: Vec<String> = (0..6).map(|number| format!("Many {number}")).collect();
    seed(&database, ("team", &fixture.web), &many, "x");
    let asked = program.texts().len();
    let page = json!({"query": "automobile", "after": ""});
    let paged = call(&fixture.max.caller, "memory.search", &page).await;
    assert_eq!(paged["result"]["entries"], json!([]), "{paged}");
    for query in ["many", ""] {
        let found = search(&fixture, query).await;
        assert!(found.get("message").is_none(), "{found}");
        assert_eq!(found["entries"].as_array().map(Vec::len), Some(5));
    }
    assert_eq!(program.texts().len(), asked);
    fixture.office.serving.stop().await;
}

/// SC-010.
#[tokio::test]
async fn an_agent_gets_nothing_from_outside_its_search() {
    let program = FakeModelProgram::open().await;
    let mut fixture = open_quiet().await;
    let database = fixture.database();
    let near: Vec<String> = (0..10).map(|number| format!("car {number}")).collect();
    seed(&database, ("team", &fixture.ops), &near, "outside");
    let of_project = ["A project car".to_owned()];
    seed(&database, ("project", &fixture.project), &of_project, "x");
    seed(
        &database,
        ("team", &fixture.web),
        &["Lunch".to_owned()],
        "x",
    );
    ready_with(&mut fixture, &program).await;

    for _ in 0..10 {
        let fields = json!({"query": "automobile", "scope": "team"});
        let found = call(&fixture.max.caller, "memory.search", &fields).await;
        assert_eq!(titles(&found["result"]), ["Lunch"], "{found}");
        assert_eq!(found["result"]["more"], 0);
    }
    let fields = json!({"query": "automobile", "kind": "decision"});
    let found = call(&fixture.max.caller, "memory.search", &fields).await;
    assert_eq!(found["result"]["entries"], json!([]), "{found}");
    assert_eq!(found["result"]["message"], "No entry matches");

    let kinds = ["get", "models", "set", "cancel"].map(|name| format!("memory.meaning.{name}"));
    for kind in &kinds {
        let refused = call(&fixture.max.caller, kind, &json!({"enabled": false})).await;
        assert_eq!(refused["error"]["code"], "refused", "{refused}");
    }
    let id = fixture.max.id.clone();
    let recorded = fixture.refusals_of(&id).await;
    assert_eq!(recorded.len(), 4, "{recorded:?}");
    assert_eq!(standing(&mut fixture.client).await["state"], "ready");
    fixture.office.serving.stop().await;
}

/// SC-004.
#[tokio::test]
async fn the_program_never_gets_the_value_of_a_secret() {
    let program = FakeModelProgram::open().await;
    let mut fixture = open_quiet().await;
    assert_eq!(
        save(&mut fixture.client, "API_KEY", VALUE).await["ok"],
        true
    );
    // The store can hold a value that the office learned later.
    let title = [format!("Key {VALUE}")];
    let text = format!("Use {VALUE}");
    seed(&fixture.database(), ("team", &fixture.web), &title, &text);
    ready_with(&mut fixture, &program).await;
    let found = search(&fixture, &format!("automobile {VALUE}")).await;
    assert_eq!(titles(&found), ["Key [secret API_KEY]"]);
    assert!(program.has_text_with("title: Key [secret API_KEY] | text: Use [secret API_KEY]"));
    assert!(program.has_text_with("query: automobile [secret API_KEY]"));
    assert!(!program.has_text_with(VALUE));
    fixture.office.serving.stop().await;
}

/// SC-004 after a start with a locked store of the secrets: the office cannot
/// replace the values, so no text goes out until it can.
#[tokio::test]
async fn no_text_goes_out_while_the_secrets_are_locked() {
    let program = FakeModelProgram::open().await;
    let mut fixture = open_quiet().await;
    assert_eq!(
        save(&mut fixture.client, "API_KEY", VALUE).await["ok"],
        true
    );
    let title = ["Key".to_owned()];
    let web = fixture.web.clone();
    seed(&fixture.database(), ("team", &web), &title, VALUE);
    ready_with(&mut fixture, &program).await;
    let texts = program.texts().len();

    let Fixture {
        office,
        client,
        max,
        ..
    } = fixture;
    drop(client);
    let key = office.serving.office.config.secret_key_path();
    let away = key.with_extension("away");
    fs::remove_file(office.records_path().join("max.env")).expect("the old environment");
    let options = options(Duration::from_mins(1), NOWHERE);
    let office = Box::pin(office.restart_editing(Leave::Normally, options, |_| {
        fs::rename(&key, &away).expect("lock");
    }))
    .await;
    let mut client = office.client().await;
    let locked = wait_for_state(&mut client, "unavailable").await;
    assert_eq!(locked["reason"], "secrets_locked");
    assert_eq!(locked["unknown_secrets"], json!(["API_KEY"]));
    let max = started(&office, &mut client, &max.id, "max").await;
    let query = json!({"query": format!("automobile {VALUE}")});
    let found = call(&max.caller, "memory.search", &query).await;
    assert_eq!(found["ok"], true, "{found}");
    assert_eq!(program.texts().len(), texts);

    // The first save after the unlock opens the store.
    fs::rename(&away, &key).expect("unlock");
    added(&max, "Port").await;
    wait_for_state(&mut client, "ready").await;
    call(&max.caller, "memory.search", &query).await;
    assert!(program.has_text_with("query: automobile [secret API_KEY]"));
    assert!(!program.has_text_with(VALUE));
    office.serving.stop().await;
}

/// One secret that does not open, among others that do.
#[tokio::test]
async fn a_lost_secret_stops_the_texts_until_the_person_deletes_it() {
    let program = FakeModelProgram::open().await;
    let mut fixture = open_quiet().await;
    for (name, value) in [("API_KEY", VALUE), ("OTHER_KEY", "Other-Value-0120")] {
        assert_eq!(save(&mut fixture.client, name, value).await["ok"], true);
    }
    let Fixture { office, client, .. } = fixture;
    drop(client);
    let options = options(Duration::from_mins(1), NOWHERE);
    let office = Box::pin(
        office.restart_editing(Leave::Normally, options, |database| {
            let damaged = Connection::open(database).expect("database").execute(
                "UPDATE secret_secrets SET sealed = zeroblob(64) WHERE name = 'API_KEY'",
                [],
            );
            assert_eq!(damaged, Ok(1));
        }),
    )
    .await;
    let mut client = office.client().await;
    let on = switch_on(&program, MODEL);
    ok(&mut client, "memory.meaning.set", on).await;
    let stopped = wait_for_state(&mut client, "unavailable").await;
    assert_eq!(stopped["unknown_secrets"], json!(["API_KEY"]));
    ok(&mut client, "secret.delete", json!({"name": "API_KEY"})).await;
    let ready = wait_for_state(&mut client, "ready").await;
    assert_eq!(ready["unknown_secrets"], json!([]));
    office.serving.stop().await;
}

/// A switch off or another model while a request runs (FR-004, FR-006).
#[tokio::test]
async fn a_late_answer_is_not_kept() {
    let program = FakeModelProgram::open().await;
    let mut fixture = open_quiet().await;
    seed_things(&fixture);
    program.change(|behavior| behavior.slow_word = Some("About"));
    let on = switch_on(&program, MODEL);
    ok(&mut fixture.client, "memory.meaning.set", on.clone()).await;
    wait_for("the first texts", || {
        program.has_text_with("About").then_some(())
    })
    .await;
    let off = json!({"enabled": false});
    ok(&mut fixture.client, "memory.meaning.set", off).await;
    let texts = program.texts().len();
    sleep(SLOW * 2).await;
    assert_eq!(fixture.count("memory_vectors"), 0);
    assert_eq!(program.texts().len(), texts);

    ok(&mut fixture.client, "memory.meaning.set", on).await;
    wait_for("the texts again", || {
        (program.texts().len() > texts + 1).then_some(())
    })
    .await;
    program.change(|behavior| behavior.slow_word = None);
    let other = switch_on(&program, OTHER_MODEL);
    ok(&mut fixture.client, "memory.meaning.set", other).await;
    wait_for_state(&mut fixture.client, "ready").await;
    let marks = marks_of(&fixture);
    sleep(SLOW * 2).await;
    assert_eq!(marks_of(&fixture), marks);
    fixture.office.serving.stop().await;
}

/// The person ends a switch on and a change that wait for a slow model
/// (FR-004). The request to the model program ends too.
#[tokio::test]
async fn a_cancelled_switch_on_leaves_the_setting_as_it_was() {
    let program = FakeModelProgram::open().await;
    let mut fixture = open_quiet().await;
    let mut other_window = fixture.office.client().await;
    let nothing_runs = ok(&mut other_window, "memory.meaning.cancel", json!({})).await;
    assert_eq!(nothing_runs["state"], "off");

    for (model, standing_model) in [(MODEL, Value::Null), (OTHER_MODEL, json!(MODEL))] {
        let texts = program.texts().len();
        program.change(|behavior| behavior.load = SLOW);
        let wanted = switch_on(&program, model);
        let waiting = fixture.client.send("memory.meaning.set", wanted).await;
        wait_for("the text that tests the model", || {
            (program.texts().len() > texts).then_some(())
        })
        .await;
        let now = ok(&mut other_window, "memory.meaning.cancel", json!({})).await;
        assert_eq!(now["model"], standing_model, "{now}");
        let refused = fixture.client.answer_of(waiting).await;
        let broken = &refused["error"]["fields"][0];
        assert_eq!(
            (&broken["field"], &broken["rule"]),
            (&json!("enabled"), &json!("cancelled")),
            "{refused}"
        );
        sleep(SLOW * 2).await;
        // Only a request that lives to its end leaves the model loaded.
        let mut load = Duration::ZERO;
        program.change(|behavior| load = std::mem::take(&mut behavior.load));
        assert_eq!(load, SLOW);
        assert_eq!(standing(&mut fixture.client).await["model"], standing_model);
        if model == MODEL {
            ready_with(&mut fixture, &program).await;
        }
    }
    let changes: i64 = fixture
        .database()
        .query_row(
            "SELECT count(*) FROM audit_actions WHERE action LIKE 'memory_meaning_%'",
            [],
            |row| row.get(0),
        )
        .expect("actions");
    assert_eq!(changes, 1, "only the switch on that was not cancelled");
    fixture.office.serving.stop().await;
}

/// The hash of the sent text, which is another one for each model.
fn marks_of(fixture: &Fixture) -> Vec<Vec<u8>> {
    fixture
        .database()
        .prepare("SELECT mark FROM memory_vectors ORDER BY entry_id")
        .expect("query")
        .query_map([], |row| row.get(0))
        .expect("rows")
        .collect::<Result<_, _>>()
        .expect("marks")
}

/// A program that names no digest gives longer vectors under the same name.
#[tokio::test]
async fn a_switch_on_with_longer_vectors_prepares_all_again() {
    let program = FakeModelProgram::open().await;
    program.change(|behavior| behavior.digest = None);
    let mut fixture = open_quiet().await;
    seed_things(&fixture);
    ready_with(&mut fixture, &program).await;
    program.change(|behavior| behavior.extra_numbers = 1);
    search(&fixture, "automobile").await;
    let unusable = wait_for_state(&mut fixture.client, "unavailable").await;
    assert_eq!(unusable["reason"], "answer_unusable");

    ready_with(&mut fixture, &program).await;
    let found = search(&fixture, "automobile").await;
    assert_eq!(titles(&found)[0], "About the car", "{found}");
    fixture.office.serving.stop().await;
}

/// SC-005.
#[tokio::test]
async fn old_vectors_go_and_none_leaves_the_office() {
    let program = FakeModelProgram::open().await;
    let mut fixture = open_quiet().await;
    let ids = seed_things(&fixture);
    let of_ops = [format!("Ops {VALUE}")];
    let of_ops = seed(&fixture.database(), ("team", &fixture.ops), &of_ops, "x").remove(0);
    let ready = ready_with(&mut fixture, &program).await;
    assert_eq!(
        (&ready["prepared"], &ready["total"]),
        (&json!(11), &json!(11))
    );

    let (backup, _) = export_text(&mut fixture.client).await;
    let scope = json!({"scope": {"kind": "team", "id": fixture.web}});
    let export = ok(&mut fixture.client, "memory.export", scope)
        .await
        .to_string();
    for text in [backup, export] {
        assert!(
            !text.contains(MODEL) && !text.contains(&program.address),
            "{text}"
        );
    }

    // The program is away, so that no new vector hides an old one.
    program.stop();
    let shown = |id: &str| json!({"entry_id": id, "version": 1});
    ok(&mut fixture.client, "memory.archive", shown(&ids[0])).await;
    assert!(!has_vector(&fixture, &ids[0]));
    let archived = json!({"entry_id": ids[1], "version": 1});
    ok(&mut fixture.client, "memory.archive", archived.clone()).await;
    ok(&mut fixture.client, "memory.delete", archived).await;
    assert!(!has_vector(&fixture, &ids[1]));
    assert!(has_vector(&fixture, &of_ops));
    assert_eq!(
        save(&mut fixture.client, "API_KEY", VALUE).await["ok"],
        true
    );
    assert!(!has_vector(&fixture, &of_ops));
    assert_eq!(fixture.count("memory_vectors"), 8);
    let lead = fixture.lea.id.clone();
    archive_agent(&mut fixture.client, &lead).await;
    assert_eq!(fixture.count("memory_vectors"), 0);
    let away = standing(&mut fixture.client).await;
    assert_eq!(
        away["total"], 1,
        "the entries of an archived team do not count"
    );
    fixture.office.serving.stop().await;
}

fn has_vector(fixture: &Fixture, id: &str) -> bool {
    fixture
        .database()
        .query_row(
            "SELECT COUNT(*) FROM memory_vectors WHERE entry_id = ?1",
            [id],
            |row| row.get::<_, i64>(0),
        )
        .expect("count")
        > 0
}

/// SC-005 and FR-006: another model, other content of the model, off.
#[tokio::test]
async fn a_change_of_the_model_prepares_all_again_and_off_removes_all() {
    let program = FakeModelProgram::open().await;
    let mut fixture = open(Duration::ZERO, NOWHERE).await;
    seed_things(&fixture);
    ready_with(&mut fixture, &program).await;
    let texts = program.texts().len();

    // Again the same: nothing to prepare.
    ready_with(&mut fixture, &program).await;
    assert!(
        program.texts()[texts..]
            .iter()
            .all(|text| !text.contains("About"))
    );

    let other = switch_on(&program, OTHER_MODEL);
    let answer = ok(&mut fixture.client, "memory.meaning.set", other).await;
    assert_eq!(answer["model"], OTHER_MODEL);
    wait_for_state(&mut fixture.client, "ready").await;
    assert!(program.has_text_with("About the car\nnote"));

    let texts = program.texts().len();
    program.change(|behavior| behavior.digest = Some("second"));
    search(&fixture, "automobile").await;
    let since = Instant::now();
    while program.texts()[texts..]
        .iter()
        .filter(|text| text.contains("About"))
        .count()
        < THINGS.len()
    {
        assert!(since.elapsed() < READY_LIMIT, "not prepared again");
        sleep(SOON).await;
    }
    wait_for_state(&mut fixture.client, "ready").await;

    let texts = program.texts().len();
    program.change(|behavior| behavior.offers_models = false);
    search(&fixture, "automobile").await;
    let gone = wait_for_state(&mut fixture.client, "unavailable").await;
    assert_eq!(gone["reason"], "model_unknown");
    assert_eq!(program.texts().len(), texts);

    let off = json!({"enabled": false});
    let answer = ok(&mut fixture.client, "memory.meaning.set", off).await;
    assert_eq!(answer["state"], "off");
    assert_eq!(answer["address"], program.address);
    assert_eq!(answer["model"], OTHER_MODEL);
    assert_eq!(fixture.count("memory_vectors"), 0);
    let requests = program.requests();
    search(&fixture, "automobile").await;
    assert_eq!(program.requests(), requests);
    let recorded: Vec<(String, String)> = fixture
        .database()
        .prepare("SELECT action, detail FROM audit_actions WHERE action LIKE 'memory_meaning_%' ORDER BY id")
        .expect("query")
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .expect("rows")
        .collect::<Result<_, _>>()
        .expect("actions");
    let at = |model: &str| format!("{model} at {}", program.address);
    assert_eq!(
        recorded,
        [
            ("memory_meaning_on".to_owned(), at(MODEL)),
            ("memory_meaning_change".to_owned(), at(OTHER_MODEL)),
            ("memory_meaning_off".to_owned(), at(OTHER_MODEL)),
        ]
    );
    fixture.office.serving.stop().await;
}

/// SC-006.
#[tokio::test]
async fn two_thousand_entries_are_ready_within_a_minute_and_nobody_waits() {
    let program = FakeModelProgram::open().await;
    program.change(|behavior| behavior.delay = Duration::from_millis(10));
    let mut fixture = open_quiet().await;
    let text = "a word ".repeat(200);
    for batch in 0..10 {
        let titles: Vec<String> = (0..200)
            .map(|number| format!("Note {batch} {number}"))
            .collect();
        seed(&fixture.database(), ("team", &fixture.ops), &titles, &text);
    }
    let since = Instant::now();
    ok(
        &mut fixture.client,
        "memory.meaning.set",
        switch_on(&program, MODEL),
    )
    .await;
    for number in 0..20 {
        let fields = json!({"title": format!("Mine {number}"), "text": "x", "kind": "fact"});
        let asked = Instant::now();
        let kept = call(&fixture.max.caller, "memory.add", &fields).await;
        assert_eq!(kept["ok"], true, "{kept}");
        assert!(asked.elapsed() < SEARCH_BOUND, "{:?}", asked.elapsed());
        let asked = Instant::now();
        search(&fixture, "automobile").await;
        assert!(asked.elapsed() < SEARCH_BOUND, "{:?}", asked.elapsed());
    }
    let ready = wait_for_state(&mut fixture.client, "ready").await;
    assert!(since.elapsed() < READY_LIMIT, "{:?}", since.elapsed());
    assert_eq!(ready["prepared"], 2_020);
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn one_entry_that_the_model_cannot_read_leaves_the_others() {
    let program = FakeModelProgram::open().await;
    let mut fixture = open_quiet().await;
    seed_things(&fixture);
    let bad = [format!("An {UNREADABLE} one")];
    seed(&fixture.database(), ("team", &fixture.web), &bad, "x");
    let ready = ready_with(&mut fixture, &program).await;
    assert_eq!(
        (&ready["prepared"], &ready["failed"]),
        (&json!(10), &json!(1))
    );
    let found = search(&fixture, UNREADABLE).await;
    assert_eq!(titles(&found)[0], bad[0], "the words find it: {found}");
    fixture.office.serving.stop().await;
}

/// The refusals of the contract; each leaves the setting as it was.
#[tokio::test]
async fn a_switch_on_that_cannot_work_is_refused_with_its_field() {
    let program = FakeModelProgram::open().await;
    let mut fixture = open_quiet().await;
    let long = format!("http://{}", "a".repeat(200));
    for (address, model, field, rule) in [
        ("http://8.8.8.8", MODEL, "address", "address_public"),
        (
            "http://[::ffff:8.8.8.8]",
            MODEL,
            "address",
            "address_public",
        ),
        ("http://0.0.0.0:11434", MODEL, "address", "address_public"),
        (
            "https://192.168.1.20",
            MODEL,
            "address",
            "https_not_supported",
        ),
        (
            "http://user:pass@192.168.1.20",
            MODEL,
            "address",
            "address_invalid",
        ),
        (&long, MODEL, "address", "address_invalid"),
        (NOWHERE[0], MODEL, "address", "program_unreachable"),
        (&program.address, "chat", "model", "model_unknown"),
    ] {
        let fields = json!({"enabled": true, "address": address, "model": model,
                            "confirmed_reach": "this_computer"});
        let refused = fixture.client.ask("memory.meaning.set", fields).await;
        assert_eq!(refused["error"]["code"], "invalid", "{refused}");
        let broken = &refused["error"]["fields"][0];
        assert_eq!(
            (&broken["field"], &broken["rule"]),
            (&json!(field), &json!(rule))
        );
    }
    let mut wider = switch_on(&program, MODEL);
    wider["confirmed_reach"] = json!("private_network");
    let refused = fixture.client.ask("memory.meaning.set", wider).await;
    let broken = &refused["error"]["fields"][0];
    assert_eq!(broken["rule"], "confirm_needed", "{refused}");
    assert_eq!(broken["reach"], "this_computer");
    let mut unknown = switch_on(&program, MODEL);
    unknown["key"] = json!("x");
    let refused = fixture.client.ask("memory.meaning.set", unknown).await;
    assert_eq!(refused["error"]["code"], "invalid", "{refused}");
    let now = standing(&mut fixture.client).await;
    assert_eq!(
        (&now["state"], &now["address"]),
        (&json!("off"), &Value::Null)
    );
    assert_eq!(program.texts().len(), 0);

    ready_with(&mut fixture, &program).await;
    let away = json!({"enabled": true, "address": NOWHERE[0], "model": MODEL,
                      "confirmed_reach": "this_computer"});
    fixture.client.ask("memory.meaning.set", away).await;
    let now = standing(&mut fixture.client).await;
    assert_eq!(
        (&now["state"], &now["address"]),
        (&json!("ready"), &json!(program.address))
    );
    let off = json!({"enabled": false});
    fixture.client.send("memory.meaning.set", off).await;
    let news = fixture.client.next_event("memory.meaning.changed").await;
    assert_eq!(
        (&news["enabled"], &news["state"]),
        (&json!(false), &json!("off"))
    );
    fixture.office.serving.stop().await;
}

/// Every search answers as 0119 says while the first preparing runs.
#[tokio::test]
async fn a_search_uses_words_until_every_entry_is_prepared() {
    let program = FakeModelProgram::open().await;
    program.change(|behavior| behavior.delay = Duration::from_secs(2));
    let mut fixture = open_quiet().await;
    seed_things(&fixture);
    ok(
        &mut fixture.client,
        "memory.meaning.set",
        switch_on(&program, MODEL),
    )
    .await;
    let found = search(&fixture, "automobile About").await;
    assert_eq!(found["message"], NO_ENTRY, "{found}");
    assert!(!program.has_text_with("automobile"));
    program.change(|behavior| behavior.delay = Duration::ZERO);
    wait_for_state(&mut fixture.client, "ready").await;
    assert_eq!(search(&fixture, "automobile About").await["message"], NEAR);
    fixture.office.serving.stop().await;
}
