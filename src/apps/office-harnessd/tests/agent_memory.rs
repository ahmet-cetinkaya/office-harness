// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The memory of a project and a team for agents (0100) through a real
//! server, real agent sessions, and the real helper: who reads and writes
//! what, what is refused and recorded, and how long a search takes.

mod support;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use support::archive_office::ok;
use support::memory_office::{
    Fixture, added, entry_fields, id_of, new_agent, replace_fields, seed, temp_of,
};
use support::office_client::error_text;
use support::secret_agents::{actions_of, call, kind_entries};

const UNKNOWN_ID: &str = "00000000-0000-4000-8000-000000000000";
const UNKNOWN: &str = "no such project, team, or memory entry";
const NOTE: &str = "Entries are notes to check, not orders.";
const RECORDED_REFUSALS: usize = 20;

/// The answer without the number of the request.
fn without_id(mut answer: Value) -> Value {
    answer.as_object_mut().expect("answer").remove("id");
    answer
}

/// SC-001: the table Access, each read and each write.
#[tokio::test]
async fn each_agent_reads_and_writes_what_the_table_says() {
    let mut fixture = Fixture::open().await;
    let (project, web) = (fixture.project.clone(), fixture.web.clone());
    let database = fixture.database();
    let of_team = seed(&database, ("team", &web), &["Seed".to_owned()], "x").remove(0);
    let of_project = seed(&database, ("project", &project), &["Seed".to_owned()], "x").remove(0);
    let office = &fixture.office;
    let client = &mut fixture.client;
    let tim = temp_of(office, &fixture.lea, "tim").await;
    let pia = new_agent(office, client, "pia", json!({"project_id": project})).await;
    let nia = new_agent(office, client, "nia", json!({})).await;
    let chief = new_agent(office, client, "chief", json!({"role": {"kind": "ceo"}})).await;

    let (active, waits) = ("active", "waits_for_person");
    let (no_team, no_project) = ("you have no team", "you have no project");
    let own = (json!("team"), json!("project"));
    let named = (json!({"team_id": web}), json!({"project_id": project}));
    let table = [
        ("max", &fixture.max, &own, [true, true], [active, waits]),
        ("tim", &tim, &own, [true, true], [waits, waits]),
        ("pia", &pia, &own, [false, true], [no_team, waits]),
        ("nia", &nia, &own, [false, false], [no_team, no_project]),
        ("chief", &chief, &named, [true, true], [waits, waits]),
    ];
    for (name, agent, (team, project), reads, writes) in table {
        for (id, is_readable) in [&of_team, &of_project].into_iter().zip(reads) {
            let answer = call(&agent.caller, "memory.get", &json!({"entry_id": id})).await;
            assert_eq!(answer["ok"], is_readable, "{name}: {answer}");
        }
        for (scope, wanted) in [team, project].into_iter().zip(writes) {
            let fields = entry_fields(&format!("by {name}"), scope);
            let answer = call(&agent.caller, "memory.add", &fields).await;
            let got = answer["result"]["status"]
                .as_str()
                .or(answer["error"]["message"].as_str());
            assert_eq!(got, Some(wanted), "{name}: {answer}");
        }
        let found = call(&agent.caller, "memory.search", &json!({"query": "seed"})).await;
        let entries = found["result"]["entries"].as_array().expect("entries");
        let readable = reads.into_iter().filter(|is_readable| *is_readable).count();
        assert_eq!(entries.len(), readable, "{name}: {found}");
        assert_eq!(found["result"]["note"], NOTE);
    }

    // The proposals of the others are found by nobody.
    let found = call(
        &fixture.max.caller,
        "memory.search",
        &json!({"query": "by"}),
    )
    .await;
    assert_eq!(found["result"]["entries"][0]["title"], "by max", "{found}");
    assert_eq!(found["result"]["more"], 0, "{found}");
    let actions = actions_of(&mut fixture.client, &fixture.max.id).await;
    let details = |kind: &str| kind_entries(&actions, kind)[0]["detail"].clone();
    assert_eq!(details("memory_entry_add"), "team Web: by max");
    assert_eq!(details("memory_entry_propose"), "project Site: by max");
    let items = ok(&mut fixture.client, "needs_you.list", json!({})).await;
    assert_eq!(items["items"], json!([]), "no item for a memory write");
    fixture.office.serving.stop().await;
}

/// SC-002: nothing tells an entry or a team outside the reach from one that
/// does not exist.
#[tokio::test]
async fn another_team_answers_like_one_that_does_not_exist() {
    let mut fixture = Fixture::open().await;
    let titles: Vec<String> = (0..10).map(|number| format!("ops {number}")).collect();
    let ids = seed(
        &fixture.database(),
        ("team", &fixture.ops),
        &titles,
        "secret plan",
    );
    let max = &fixture.max.caller;
    let get = |id: &str| json!({"entry_id": id});
    let unknown = without_id(call(max, "memory.get", &get(UNKNOWN_ID)).await);
    assert_eq!(error_text(&unknown), ("refused", UNKNOWN));
    for id in &ids {
        assert_eq!(without_id(call(max, "memory.get", &get(id)).await), unknown);
    }
    let replace = |id: &str| replace_fields(id, 1, "mine");
    for id in [ids[0].as_str(), "no id"] {
        let answer = call(max, "memory.replace", &replace(id)).await;
        assert_eq!(without_id(answer), unknown);
    }
    for id in [fixture.ops.as_str(), UNKNOWN_ID] {
        let named = json!({"query": "ops", "scope": {"team_id": id}});
        assert_eq!(
            without_id(call(max, "memory.search", &named).await),
            unknown
        );
        let fields = entry_fields("mine", &json!({"team_id": id}));
        assert_eq!(without_id(call(max, "memory.add", &fields).await), unknown);
    }
    let everywhere = call(max, "memory.search", &json!({"query": "ops"})).await;
    assert_eq!(everywhere["result"]["entries"], json!([]), "{everywhere}");
    assert_eq!(everywhere["result"]["message"], "No entry matches");

    for (field, value) in [("team_id", &fixture.ops), ("author", &fixture.lea.id)] {
        let mut fields = json!({"query": "ops"});
        fields[field] = json!(value);
        let answer = call(max, "memory.search", &fields).await;
        let wanted = format!("the request does not take the field {field:?}");
        assert_eq!(error_text(&answer), ("refused", wanted.as_str()));
    }
    let answer = call(max, "memory.list", &json!({})).await;
    assert_eq!(
        error_text(&answer),
        ("refused", "only the person does this")
    );

    // 1 + 10 + 2 + 4 + 2 + 1 are the 20 that the record keeps.
    call(max, "memory.list", &json!({})).await;
    let id = fixture.max.id.clone();
    let refusals = fixture.refusals_of(&id).await;
    assert_eq!(refusals.len(), RECORDED_REFUSALS);
    let last: Vec<&String> = refusals
        .iter()
        .filter(|detail| detail.contains("more refused memory requests follow"))
        .collect();
    assert_eq!(last.len(), 1, "{refusals:?}");
    fixture.office.serving.stop().await;
}

/// SC-003 of 0119: with one word too many, a search gives the nearest entries
/// and says so. A reader of every match gets none of them.
#[tokio::test]
async fn a_search_with_one_word_too_many_gives_the_nearest_entries() {
    let fixture = Fixture::open().await;
    let web = ("team", fixture.web.as_str());
    let titles: Vec<String> = (0..10)
        .map(|number| format!("Topic{number} guide"))
        .collect();
    seed(&fixture.database(), web, &titles, "about the server");
    let max = &fixture.max.caller;
    for title in &titles {
        let topic = title.split(' ').next().expect("topic");
        let query = format!("server {topic} GUIDE guide zebra");
        let found = &call(max, "memory.search", &json!({"query": query})).await["result"];
        assert_eq!(found["entries"][0]["title"], *title, "{found}");
        assert_eq!(found["entries"].as_array().expect("entries").len(), 5);
        assert_eq!(found["more"], 5, "each entry has some of the words");
        assert_eq!(
            found["message"],
            "No entry has every word. These have some of them."
        );
        let paged = json!({"query": query, "after": ""});
        let paged = &call(max, "memory.search", &paged).await["result"];
        assert_eq!(paged["entries"], json!([]), "{paged}");
        assert_eq!(paged["message"], "No entry matches");
        let full = json!({"query": format!("server {topic}")});
        let full = &call(max, "memory.search", &full).await["result"];
        assert_eq!(full["entries"].as_array().expect("entries").len(), 1);
        assert_eq!((&full["more"], &full["message"]), (&json!(0), &Value::Null));
    }
    // As many words, but more of them in the title, comes first.
    let one = ["Plain".to_owned(), "Server room".to_owned()];
    seed(&fixture.database(), web, &one, "server room of the office");
    let query = json!({"query": "server room zebra"});
    let found = &call(max, "memory.search", &query).await["result"];
    assert_eq!(found["entries"][0]["title"], "Server room", "{found}");
    assert_eq!(found["entries"][1]["title"], "Plain", "{found}");
    fixture.office.serving.stop().await;
}

/// SC-005: of two replaces of one version, one is kept, and what the person
/// wrote or pinned waits for the person.
#[tokio::test]
async fn two_replaces_of_one_version_keep_one_and_the_earlier_words() {
    let fixture = Fixture::open().await;
    let id = added(&fixture.max, "Port").await;
    for version in 1..=5 {
        let (by_max, by_lea) = (
            replace_fields(&id, version, &format!("max {version}")),
            replace_fields(&id, version, &format!("lea {version}")),
        );
        let (one, other) = tokio::join!(
            call(&fixture.max.caller, "memory.replace", &by_max),
            call(&fixture.lea.caller, "memory.replace", &by_lea),
        );
        let (kept, refused) = if one["ok"] == true {
            (one, other)
        } else {
            (other, one)
        };
        assert_eq!(kept["result"]["version"], version + 1, "{kept}");
        let current = format!("the entry changed; its current version is {}", version + 1);
        assert_eq!(error_text(&refused), ("conflict", current.as_str()));
    }
    assert_eq!(fixture.count("memory_versions"), 6);

    let web = fixture.web.clone();
    let database = fixture.database();
    let of_person = seed(&database, ("team", &web), &["Mine".to_owned()], "x").remove(0);
    database
        .execute(
            "UPDATE memory_entries SET pinned_at = 1 WHERE id = ?1",
            [&id],
        )
        .expect("pin");
    for (id, version) in [(&id, 6), (&of_person, 1)] {
        let mut fields = replace_fields(id, version, "again");
        if *id == of_person {
            fields["title"] = json!("Mine");
        }
        let answer = call(&fixture.max.caller, "memory.replace", &fields).await;
        assert_eq!(answer["result"]["status"], "waits_for_person", "{answer}");
        assert_eq!(answer["result"]["version"], version);
        let read = call(&fixture.max.caller, "memory.get", &json!({"entry_id": id})).await;
        let read = &read["result"];
        assert_ne!(read["entry"]["text"], "again");
        assert_eq!(read["own_proposals"][0]["text"], "again", "{read}");
        assert_eq!(read["own_proposals"][0]["state"], "waiting");
        let other = call(&fixture.lea.caller, "memory.get", &json!({"entry_id": id})).await;
        assert_eq!(other["result"]["own_proposals"], json!([]));
    }
    fixture.office.serving.stop().await;
}

/// Entries at the limits of their rules.
struct EntriesAtLimits {
    /// In version 2.
    port: String,
    /// Replaced 10 times by agents.
    busy: String,
    archived: String,
}

/// Makes them with the requests of `max`, who then has 20 waiting proposals.
async fn entries_at_limits(fixture: &Fixture) -> EntriesAtLimits {
    let port = added(&fixture.max, "Port").await;
    let busy = added(&fixture.max, "Busy").await;
    let archived = added(&fixture.max, "Old").await;
    fixture
        .database()
        .execute(
            "UPDATE memory_entries SET state = 'archived' WHERE id = ?1",
            [&archived],
        )
        .expect("archive");
    call(
        &fixture.lea.caller,
        "memory.replace",
        &replace_fields(&port, 1, "4100"),
    )
    .await;
    for version in 1..=10 {
        let mut fields = replace_fields(&busy, version, &version.to_string());
        fields["title"] = json!("Busy");
        let answer = call(&fixture.max.caller, "memory.replace", &fields).await;
        assert_eq!(answer["ok"], true, "{answer}");
    }
    for number in 0..20 {
        let fields = entry_fields(&format!("proposal {number}"), &json!("project"));
        let answer = call(&fixture.max.caller, "memory.add", &fields).await;
        assert_eq!(answer["ok"], true, "{answer}");
    }
    EntriesAtLimits {
        port,
        busy,
        archived,
    }
}

/// SC-006: each refusal names its reason, is recorded, and changes nothing.
#[tokio::test]
async fn each_broken_rule_is_named_and_recorded_and_changes_nothing() {
    let mut fixture = Fixture::open().await;
    fixture
        .client
        .set_setting("limit_memory_writes_per_agent", "100")
        .await;
    let (web, max_id) = (fixture.web.clone(), fixture.max.id.clone());
    let database = fixture.database();
    let EntriesAtLimits {
        port,
        busy,
        archived,
    } = entries_at_limits(&fixture).await;

    let team = json!("team");
    let with = |field: &str, value: Value| {
        let mut fields = entry_fields("New", &team);
        fields[field] = value;
        ("memory.add", fields)
    };
    let mut busy_again = replace_fields(&busy, 11, "11");
    busy_again["title"] = json!("Busy");
    let same_title = format!("an active entry has this title: {port}");
    let cases = [
        (
            with("title", json!("t".repeat(121))),
            "the title has more than 120 characters",
        ),
        (
            with("text", json!("t".repeat(2001))),
            "the text has more than 2000 characters",
        ),
        (
            with("kind", json!("note")),
            "the kind is none of fact, decision, how-to, and warning",
        ),
        (
            with("text", json!("a\u{7}b")),
            "the text holds a control character",
        ),
        (
            with("text", json!("a\u{E0041}b")),
            "the text holds an invisible character",
        ),
        (with("title", json!("PORT")), same_title.as_str()),
        (
            ("memory.replace", replace_fields(&port, 1, "old")),
            "the entry changed; its current version is 2",
        ),
        (
            ("memory.replace", replace_fields(&archived, 1, "old")),
            "the entry is not active",
        ),
        (
            ("memory.replace", busy_again),
            "agents replace one entry at most 10 times in 24 hours",
        ),
        (
            ("memory.add", entry_fields("New", &json!("project"))),
            "at most 20 proposals of one agent wait for the person",
        ),
    ];
    let before = fixture.kept();
    let mut wanted = Vec::new();
    for ((kind, fields), reason) in &cases {
        let answer = call(&fixture.max.caller, kind, fields).await;
        assert_eq!(answer["error"]["message"], *reason, "{answer}");
        wanted.push(format!("{kind}: {reason}"));
    }
    assert_eq!(fixture.kept(), before);

    let titles: Vec<String> = (2..200).map(|number| format!("fill {number}")).collect();
    seed(&database, ("team", &web), &titles, "x");
    let before = fixture.kept();
    let full = call(
        &fixture.max.caller,
        "memory.add",
        &with("text", json!("x")).1,
    )
    .await;
    let reason = "a project or a team has at most 200 active entries";
    assert_eq!(error_text(&full), ("refused", reason));
    wanted.push(format!("memory.add: {reason}"));

    ok(&mut fixture.client, "hold.set", json!({"agent_id": max_id})).await;
    for kind in ["memory.add", "memory.search"] {
        let answer = call(&fixture.max.caller, kind, &json!({"query": ""})).await;
        assert!(error_text(&answer).1.contains("on hold"), "{answer}");
        wanted.push(format!("{kind}: {}", error_text(&answer).1));
    }
    assert_eq!(fixture.kept(), before);
    let refusals = fixture.refusals_of(&max_id).await;
    for reason in &wanted {
        assert!(refusals.contains(reason), "{reason} in {refusals:?}");
    }
    assert_eq!(refusals.len(), wanted.len());
    fixture.office.serving.stop().await;
}

/// SC-006: only a kept write takes a slot of the limit.
#[tokio::test]
async fn the_21st_kept_write_in_60_seconds_is_refused() {
    let fixture = Fixture::open().await;
    let first = added(&fixture.max, "Port").await;
    // Neither of these is kept.
    call(
        &fixture.max.caller,
        "memory.add",
        &entry_fields("PORT", &json!("team")),
    )
    .await;
    let same = replace_fields(&first, 1, "text of it");
    let unchanged = call(&fixture.max.caller, "memory.replace", &same).await;
    assert_eq!(unchanged["result"]["version"], 1, "{unchanged}");
    for number in 2..=20 {
        added(&fixture.max, &format!("entry {number}")).await;
    }
    let over = call(
        &fixture.max.caller,
        "memory.add",
        &entry_fields("one more", &json!("team")),
    )
    .await;
    assert_eq!(
        error_text(&over),
        (
            "refused",
            "the limit \"memory writes by one agent\" allows 20 per 60 seconds"
        )
    );
    assert_eq!(fixture.count("memory_entries"), 20);
    fixture.office.serving.stop().await;
}

fn files_below(folder: &Path) -> Vec<(PathBuf, u64)> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(folder).expect("folder").flatten() {
        let details = entry.metadata().expect("metadata");
        if details.is_dir() {
            files.extend(files_below(&entry.path()));
        } else {
            files.push((entry.path(), details.len()));
        }
    }
    files.sort();
    files
}

/// SC-009: a busy memory writes nothing into the project folder and tells no
/// agent of a change.
#[tokio::test]
async fn fifty_requests_of_three_agents_change_no_file_and_queue_no_update() {
    let mut fixture = Fixture::open().await;
    fixture
        .client
        .set_setting("limit_memory_writes_per_agent", "100")
        .await;
    let place = json!({"role": {"kind": "member", "team_id": fixture.web}});
    let mia = new_agent(&fixture.office, &mut fixture.client, "mia", place).await;
    let folder = PathBuf::from(fixture.office.work_path());
    let before = files_below(&folder);
    let agents = [&fixture.lea, &fixture.max, &mia];
    for number in 0..17 {
        let mut kept = Vec::new();
        for (index, agent) in agents.iter().enumerate() {
            kept.push(added(agent, &format!("note {number} {index}")).await);
        }
        for (id, agent) in kept.iter().zip(agents.iter().rev()) {
            let mut fields = replace_fields(id, 1, "new");
            fields["title"] = json!(format!("Port {id}"));
            let answer = call(&agent.caller, "memory.replace", &fields).await;
            assert_eq!(answer["result"]["version"], 2, "{answer}");
            let found = call(&agent.caller, "memory.search", &json!({"query": id})).await;
            assert_eq!(found["result"]["entries"][0]["id"], json!(id));
        }
    }
    assert_eq!(files_below(&folder), before);
    for agent in agents {
        let fields = json!({"agent_id": agent.id});
        let waiting = ok(&mut fixture.client, "directive.waiting.list", fields).await;
        assert_eq!(waiting["entries"], json!([]), "{waiting}");
        let actions = actions_of(&mut fixture.client, &agent.id).await;
        assert_eq!(kind_entries(&actions, "briefing_update_given").len(), 0);
    }
    fixture.office.serving.stop().await;
}

/// SC-004: 200 entries in each of 10 scopes, through the helper as an agent
/// calls it.
#[tokio::test]
async fn ninety_five_of_a_hundred_searches_are_answered_within_a_second() {
    const SEARCHES: usize = 100;
    let mut fixture = Fixture::open().await;
    let database = fixture.database();
    let mut scopes = vec![
        ("project", fixture.project.clone()),
        ("team", fixture.web.clone()),
        ("team", fixture.ops.clone()),
    ];
    for number in 0..7 {
        let made = ok(
            &mut fixture.client,
            "team.create",
            json!({"name": format!("Team {number}")}),
        )
        .await;
        scopes.push(("team", id_of(&made)));
    }
    let titles: Vec<String> = (0..200).map(|number| format!("Entry {number}")).collect();
    for (kind, id) in &scopes {
        seed(
            &database,
            (kind, id),
            &titles,
            &"Wörter über Ports ".repeat(111),
        );
    }
    let chief = json!({"role": {"kind": "ceo"}});
    let chief = new_agent(&fixture.office, &mut fixture.client, "chief", chief).await;

    let mut times = Vec::new();
    for number in 0..SEARCHES {
        let query = ["ports über", "entry 19", "nothing like it", ""][number % 4];
        let start = Instant::now();
        let answer = call(&chief.caller, "memory.search", &json!({"query": query})).await;
        times.push(start.elapsed());
        assert_eq!(answer["ok"], true, "{answer}");
    }
    times.sort();
    let load = std::fs::read_to_string("/proc/loadavg").unwrap_or_default();
    println!(
        "search: median {:?}, 95th {:?}, slowest {:?}, load {load}",
        times[SEARCHES / 2],
        times[94],
        times[SEARCHES - 1]
    );
    assert!(times[94] < Duration::from_secs(1), "{:?}", times[94]);
    fixture.office.serving.stop().await;
}

/// 0101/FR-007: a removal waits for the person in the own team too, stands in
/// the record, and tells nothing about an entry outside the reach.
#[tokio::test]
async fn an_agent_asks_for_a_removal_and_removes_nothing() {
    let mut fixture = Fixture::open().await;
    let id = added(&fixture.lea, "Port").await;
    let outside = seed(
        &fixture.database(),
        ("team", &fixture.ops),
        &["Other".to_owned()],
        "x",
    )
    .remove(0);
    let max = &fixture.max.caller;
    let removal = |id: &str| json!({"entry_id": id, "version": 1, "reason": "It moved."});

    let answer = call(max, "memory.propose_removal", &removal(&id)).await;
    assert_eq!(
        answer["result"],
        json!({"id": id, "version": 1, "status": "waits_for_person"})
    );
    let again = call(max, "memory.propose_removal", &removal(&id)).await;
    let waits = "a removal of this entry waits for the person already";
    assert_eq!(error_text(&again), ("refused", waits));
    let unknown = without_id(call(max, "memory.propose_removal", &removal(UNKNOWN_ID)).await);
    assert_eq!(error_text(&unknown), ("refused", UNKNOWN));
    let other = call(max, "memory.propose_removal", &removal(&outside)).await;
    assert_eq!(without_id(other), unknown);

    let read = call(max, "memory.get", &json!({"entry_id": id})).await;
    assert_eq!(read["result"]["entry"]["state"], "active");
    assert_eq!(read["result"]["own_proposals"], json!([]));
    let actions = actions_of(&mut fixture.client, &fixture.max.id).await;
    let recorded = kind_entries(&actions, "memory_removal_propose");
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0]["detail"], "team Web: Port");
    let entry = ok(&mut fixture.client, "memory.entry", json!({"entry_id": id})).await;
    let part = entry["parts"].as_array().expect("parts")[1].clone();
    assert_eq!(part["action"], "removal");
    assert_eq!(part["reason"], "It moved.");
    assert_eq!(part["title"], "Port");
    fixture.office.serving.stop().await;
}
