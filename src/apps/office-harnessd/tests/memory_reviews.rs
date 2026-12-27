// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! A review of a memory by an agent (0101/FR-009) through a real server: who
//! can review, what its writes become, and each way in which it ends.

mod support;

use std::time::Duration;

use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use support::archive_office::{ok, restore};
use support::fake_cli::FakeClis;
use support::memory_office::{
    Fixture, busy, entry_fields, id_of, member, new_agent, open_review, ready, replace_fields,
    seed, temp_of, waiting,
};
use support::office_client::{Client, Office, error_text};
use support::secret_agents::{actions_of, call};
use support::set_clock::SetClock;
use tokio::time::{sleep, timeout};

const LIMIT: Duration = Duration::from_secs(20);
const POLL: Duration = Duration::from_millis(50);
const WRITES: usize = 5;
const RACES: usize = 20;

fn web(fixture: &Fixture) -> Value {
    json!({"kind": "team", "id": fixture.web})
}

async fn start_review(client: &mut Client, scope: &Value, agent: &str) -> String {
    let fields = json!({"scope": scope, "agent_id": agent});
    let started = ok(client, "memory.review.start", fields).await;
    started["review_id"].as_str().expect("id").to_owned()
}

/// The review of the scope ends without a request of the person.
async fn ends(client: &mut Client, scope: &Value) {
    timeout(LIMIT, async {
        while !open_review(client, scope).await.is_null() {
            sleep(POLL).await;
        }
    })
    .await
    .expect("an end in time");
}

/// Why the reviews of the agent ended, the oldest first.
async fn ends_in_record(client: &mut Client, agent: &str) -> Vec<String> {
    let actions = json!(actions_of(client, agent).await);
    let details = actions.as_array().expect("actions").iter();
    details
        .filter_map(|action| action["detail"].as_str())
        .filter_map(|detail| detail.strip_prefix("review of the memory of team Web ended: "))
        .map(str::to_owned)
        .collect()
}

/// SC-008: the writes of the reviewer wait until its report.
#[tokio::test]
async fn the_writes_of_the_reviewer_wait_until_it_reports() {
    let mut fixture = Fixture::open().await;
    let scope = web(&fixture);
    let rex = member(&mut fixture, "rex", ready).await;
    let own = call(
        &rex.caller,
        "memory.add",
        &entry_fields("Port", &json!("team")),
    )
    .await;
    assert_eq!(own["result"]["status"], "active");
    let own = id_of(&own["result"]);

    let id = start_review(&mut fixture.client, &scope, &rex.id).await;
    let open = open_review(&mut fixture.client, &scope).await;
    assert_eq!(
        (&open["review_id"], &open["agent_id"], &open["agent_name"]),
        (&json!(id), &json!(rex.id), &json!("rex"))
    );
    let lea = fixture.lea.id.clone();
    let second = json!({"scope": scope, "agent_id": lea});
    let second = fixture.client.ask("memory.review.start", second).await;
    assert_eq!(error_text(&second).0, "conflict");

    let change = replace_fields(&own, 1, "4100");
    let mut answers = vec![call(&rex.caller, "memory.replace", &change).await];
    for number in 1..WRITES {
        let fields = entry_fields(&format!("Found {number}"), &json!("team"));
        answers.push(call(&rex.caller, "memory.add", &fields).await);
    }
    for answer in &answers {
        assert_eq!(answer["result"]["status"], "waits_for_person", "{answer}");
    }
    let fields = entry_fields("Of another agent", &json!("team"));
    let other = call(&fixture.lea.caller, "memory.add", &fields).await;
    assert_eq!(other["result"]["status"], "active");

    timeout(LIMIT, async {
        while !waiting(&mut fixture.client, &rex.id).await.is_empty() {
            sleep(POLL).await;
        }
    })
    .await
    .expect("the request is typed");
    let done = json!({"kind": "done", "text": "reviewed"});
    assert_eq!(call(&rex.caller, "report.send", &done).await["ok"], true);
    let fields = entry_fields("After the review", &json!("team"));
    let after = call(&rex.caller, "memory.add", &fields).await;
    assert_eq!(after["result"]["status"], "active", "{after}");
    assert!(open_review(&mut fixture.client, &scope).await.is_null());
    assert_eq!(
        ends_in_record(&mut fixture.client, &rex.id).await,
        ["the agent reported that it is done"]
    );
    fixture.office.serving.stop().await;
}

/// A report before the request ends nothing, and the end of the person takes
/// the request back.
#[tokio::test]
async fn the_person_ends_a_review_and_takes_the_request_back() {
    let mut fixture = Fixture::open().await;
    let scope = web(&fixture);
    let bea = member(&mut fixture, "bea", busy).await;
    let id = start_review(&mut fixture.client, &scope, &bea.id).await;
    let entries = waiting(&mut fixture.client, &bea.id).await;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["kind"], "memory_review");
    assert_eq!(entries[0]["editable"], false);
    let done = json!({"kind": "done", "text": "something else"});
    assert_eq!(call(&bea.caller, "report.send", &done).await["ok"], true);
    assert_eq!(
        open_review(&mut fixture.client, &scope).await["review_id"],
        id
    );

    for _ in 0..2 {
        let ended = ok(
            &mut fixture.client,
            "memory.review.end",
            json!({"review_id": id}),
        )
        .await;
        assert_eq!(ended, json!({}));
    }
    assert!(open_review(&mut fixture.client, &scope).await.is_null());
    let left = waiting(&mut fixture.client, &bea.id).await;
    assert_eq!(left, Vec::<Value>::new());

    // The person can take the request itself out of the queue too.
    start_review(&mut fixture.client, &scope, &bea.id).await;
    let entry = waiting(&mut fixture.client, &bea.id).await.remove(0);
    let withdraw = json!({"agent_id": bea.id, "entry_id": entry["entry_id"],
                          "version": entry["version"]});
    ok(&mut fixture.client, "directive.waiting.withdraw", withdraw).await;
    assert!(open_review(&mut fixture.client, &scope).await.is_null());
    assert_eq!(
        ends_in_record(&mut fixture.client, &bea.id).await,
        ["the person ended it", "the agent did not get the request"]
    );
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_review_ends_when_its_agent_cannot_go_on() {
    let clock = SetClock::leak();
    let options = ServerOptions {
        schedule_time: Some(clock),
        ..ServerOptions::default()
    };
    let office = Box::pin(Office::open_with_options(FakeClis::new(), options)).await;
    let mut fixture = Box::pin(Fixture::in_office(office)).await;
    let scope = web(&fixture);
    let max = fixture.max.id.clone();
    let client = &mut fixture.client;

    start_review(client, &scope, &max).await;
    clock.pass_days(1);
    ends(client, &scope).await;

    start_review(client, &scope, &max).await;
    ok(client, "agent.stop", json!({"agent_id": max})).await;
    client.start(&max).await;
    ends(client, &scope).await;

    start_review(client, &scope, &max).await;
    let moved = json!({"agent_id": max, "team_id": fixture.ops,
                       "expected_team_id": fixture.web, "expected_role": "member"});
    ok(client, "agent.move", moved).await;
    ends(client, &scope).await;
    assert_eq!(
        ends_in_record(client, &max).await,
        [
            "24 hours passed",
            "the agent stopped",
            "the agent can no longer read this memory"
        ]
    );
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn only_a_lasting_agent_that_reads_the_memory_can_review_it() {
    let mut fixture = Fixture::open().await;
    let scope = web(&fixture);
    let temp = temp_of(&fixture.office, &fixture.lea, "tim").await;
    let place = json!({"role": {"kind": "member", "team_id": fixture.ops}});
    let outside = new_agent(&fixture.office, &mut fixture.client, "ola", place).await;
    let agents = ok(
        &mut fixture.client,
        "memory.review.agents",
        json!({"scope": scope}),
    )
    .await;
    let mut names: Vec<&str> = agents["agents"]
        .as_array()
        .expect("agents")
        .iter()
        .map(|agent| agent["name"].as_str().expect("name"))
        .collect();
    names.sort_unstable();
    assert_eq!(names, ["lea", "max"]);

    for agent in [temp.id.as_str(), outside.id.as_str(), "nobody"] {
        let fields = json!({"scope": scope, "agent_id": agent});
        let refused = fixture.client.ask("memory.review.start", fields).await;
        assert_eq!(refused["error"]["code"], "invalid", "{refused}");
        assert_eq!(refused["error"]["fields"][0]["field"], "agent_id");
    }
    let gone = json!({"scope": {"kind": "team", "id": "gone"}});
    let refused = fixture.client.ask("memory.review.agents", gone).await;
    assert_eq!(error_text(&refused).0, "not_found");
    for (kind, fields) in [
        ("memory.review.agents", json!({"scope": scope})),
        (
            "memory.review.start",
            json!({"scope": scope, "agent_id": outside.id}),
        ),
        ("memory.review.end", json!({"review_id": "x"})),
    ] {
        let refused = call(&fixture.max.caller, kind, &fields).await;
        assert_eq!(error_text(&refused).0, "refused", "{kind}");
    }
    fixture.office.serving.stop().await;
}

/// A start and an archive of the agent at the same moment block nothing and
/// leave no open review.
#[tokio::test]
async fn a_start_and_an_archive_at_the_same_moment_leave_no_review() {
    let mut fixture = Fixture::open().await;
    let scope = web(&fixture);
    let max = fixture.max.id.clone();
    let mut second = fixture.office.client().await;
    for _ in 0..RACES {
        let start = json!({"scope": scope, "agent_id": max});
        let archive = json!({"agent_id": max, "expected_temp_ids": [], "expected_agent_ids": [max], "expected_team_ids": []});
        let both = async {
            tokio::join!(
                fixture.client.ask("memory.review.start", start),
                second.ask("agent.archive", archive),
            )
        };
        let (_, archived) = timeout(LIMIT, both).await.expect("nothing blocks");
        assert_eq!(archived["ok"], true, "{archived}");
        ends(&mut fixture.client, &scope).await;
        let restored = restore(&mut fixture.client, &max).await;
        assert_eq!(restored["ok"], true, "{restored}");
        fixture.client.start(&max).await;
    }
    fixture.office.serving.stop().await;
}

/// The search in the text of the request, sent as the text says, reaches every
/// entry of the scope.
#[tokio::test]
async fn the_request_of_a_review_leads_to_every_entry() {
    const ENTRIES: usize = 12;
    let mut fixture = Fixture::open().await;
    let bea = member(&mut fixture, "bea", busy).await;
    let project = json!({"kind": "project", "id": fixture.project});
    for scope in [web(&fixture), project] {
        let word = |name: &str| scope[name].as_str().expect("a word").to_owned();
        let titles: Vec<String> = (0..ENTRIES).map(|number| format!("e {number}")).collect();
        let place = (word("kind"), word("id"));
        let place = (place.0.as_str(), place.1.as_str());
        let mut seeded = seed(&fixture.database(), place, &titles, "words");
        start_review(&mut fixture.client, &scope, &bea.id).await;
        let request = waiting(&mut fixture.client, &bea.id).await.remove(0);
        let text = request["text"].as_str().expect("text");
        let mut search = first_object_in(text);

        let mut found = Vec::new();
        loop {
            let answer = call(&bea.caller, "memory.search", &search).await;
            assert_eq!(answer["ok"], true, "{answer}");
            let entries = answer["result"]["entries"].as_array().expect("entries");
            let Some(last) = entries.last() else {
                break;
            };
            search["after"] = last["id"].clone();
            found.extend(entries.iter().map(id_of));
        }
        seeded.sort();
        assert_eq!(found, seeded, "{scope}");
        let (_, of_an_add) = text.split_once("memory.add").expect("the add");
        let missing = entry_fields("Missing", &first_object_in(of_an_add));
        let added = call(&bea.caller, "memory.add", &missing).await;
        assert_eq!(added["result"]["status"], "waits_for_person", "{added}");
        let list = ok(&mut fixture.client, "memory.list", json!({"scope": scope})).await;
        let items = list["items"].as_array().expect("items");
        assert!(
            items.iter().any(|item| item["title"] == "Missing"),
            "{list}"
        );
        let review = open_review(&mut fixture.client, &scope).await["review_id"].clone();
        let end = json!({"review_id": review});
        ok(&mut fixture.client, "memory.review.end", end).await;
    }
    let unknown = json!({"query": "", "after": "the last one"});
    let answer = call(&bea.caller, "memory.search", &unknown).await;
    assert_eq!(error_text(&answer).0, "refused", "{answer}");
    fixture.office.serving.stop().await;
}

fn first_object_in(text: &str) -> Value {
    let start = text.find('{').expect("an object");
    let mut objects = serde_json::Deserializer::from_str(&text[start..]).into_iter();
    objects.next().expect("an object").expect("JSON")
}

/// An asleep agent wakes for its review, which goes on also when the wake
/// starts a new session. An archive ends it, and only an archived agent can be
/// deleted.
#[tokio::test]
async fn a_review_wakes_its_agent_and_goes_with_it() {
    let options = ServerOptions {
        resume_check_period: Duration::from_millis(500),
        ..ServerOptions::default()
    };
    let office = Box::pin(Office::open_with_options(FakeClis::new(), options)).await;
    let mut fixture = Box::pin(Fixture::in_office(office)).await;
    let scope = web(&fixture);
    let rex = member(&mut fixture, "rex", ready).await;
    let client = &mut fixture.client;
    client.wait_for_status(&rex.id, "waiting_for_input").await;
    let to_sleep = json!({"agent_id": rex.id});
    let answer = call(&fixture.lea.caller, "agent.sleep", &to_sleep).await;
    assert_eq!(answer["ok"], true, "{answer}");
    client.wait_for_status(&rex.id, "asleep").await;

    let id = start_review(client, &scope, &rex.id).await;
    timeout(LIMIT, async {
        while !waiting(client, &rex.id).await.is_empty() {
            sleep(POLL).await;
        }
    })
    .await
    .expect("the request is typed after the wake");
    assert_eq!(open_review(client, &scope).await["review_id"], id);

    let archive = json!({"agent_id": rex.id, "expected_agent_ids": [rex.id],
                         "expected_temp_ids": [], "expected_team_ids": []});
    ok(client, "agent.archive", archive).await;
    ends(client, &scope).await;
    fixture.office.serving.stop().await;
}
