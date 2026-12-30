// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The memory of the whole office for the window (0119) through a real
//! server: every entry with its links, the search, and the links of one entry.

mod support;

use std::collections::BTreeSet;
use std::time::Duration;

use hierarchy_domain::Role;
use serde_json::{Value, json};
use support::archive_office::{ok, running_placed};
use support::memory_office::{
    Agent, Fixture, archive_agent, entry_fields, id_of, pin, replace_fields, seed,
};
use support::office_client::{Client, error_text};
use support::secret_agents::{call, save};
use tokio::time::timeout;

/// FR-003 of 0119.
const NEWS_LIMIT: Duration = Duration::from_secs(2);
const PERSON_ONLY: &str = "only the person does this";
/// The office of SC-009.
const MEMORIES: usize = 10;
const ENTRIES_PER_MEMORY: usize = 200;
const LINKS_PER_ENTRY: usize = 2;

/// Every entry of the office, over all pages of one moment.
async fn office_entries(client: &mut Client) -> Vec<Value> {
    let mut entries = Vec::new();
    let mut fields = json!({});
    let mut revision = None;
    loop {
        let page = ok(client, "memory.graph", fields).await;
        assert_eq!(
            revision.get_or_insert(page["revision"].clone()),
            &page["revision"]
        );
        entries.extend(page["entries"].as_array().expect("entries").iter().cloned());
        if page["next"].is_null() {
            return entries;
        }
        fields = json!({"after": page["next"]});
    }
}

async fn revision(client: &mut Client) -> Value {
    ok(client, "memory.graph", json!({})).await["revision"].clone()
}

fn entry_of<'list>(entries: &'list [Value], id: &str) -> &'list Value {
    entries
        .iter()
        .find(|entry| entry["entry_id"] == id)
        .unwrap_or_else(|| panic!("no entry {id} in {entries:?}"))
}

async fn links_of(client: &mut Client, id: &str) -> Value {
    entry_of(&office_entries(client).await, id)["links"].clone()
}

async fn opened(client: &mut Client, id: &str) -> Value {
    ok(client, "memory.entry", json!({"entry_id": id})).await
}

async fn found(client: &mut Client, query: &str) -> BTreeSet<String> {
    ok(client, "memory.graph.search", json!({"query": query})).await["entry_ids"]
        .as_array()
        .expect("ids")
        .iter()
        .map(|id| id.as_str().expect("id").to_owned())
        .collect()
}

fn ids<const COUNT: usize>(ids: [&String; COUNT]) -> BTreeSet<String> {
    ids.into_iter().cloned().collect()
}

/// An entry that the agent adds with this text.
async fn written(agent: &Agent, title: &str, scope: &str, text: &str) -> String {
    let mut fields = entry_fields(title, &json!(scope));
    fields["text"] = json!(text);
    let answer = call(&agent.caller, "memory.add", &fields).await;
    assert_eq!(answer["ok"], true, "{answer}");
    id_of(&answer["result"])
}

/// The person gives an entry another title.
async fn renamed(client: &mut Client, id: &str, title: &str) {
    let entry = opened(client, id).await;
    let fields = json!({"entry_id": id, "version": entry["version"], "title": title,
                        "text": entry["text"], "kind": entry["kind"], "source": entry["source"]});
    ok(client, "memory.save", fields).await;
}

/// US1 and US2/S1: the window gets every entry without its text, with the
/// targets of its links, and learns of a new one in time.
#[tokio::test]
async fn the_window_reads_every_entry_of_the_office_with_its_links() {
    let mut fixture = Fixture::open().await;
    let project = json!({"kind": "project", "id": fixture.project});
    let database = fixture.database();
    let wide = seed(
        &database,
        ("project", &fixture.project),
        &["Wide rule".to_owned()],
        "x",
    )
    .remove(0);
    pin(&database, &wide, 5);
    let alone = seed(
        &database,
        ("team", &fixture.ops),
        &["Alone".to_owned()],
        "See [[Wide rule]]",
    )
    .remove(0);
    let before = revision(&mut fixture.client).await;
    let text = "See [[ wide RULE ]], [[Wide rule]], [[Port]], and [[no such title]].";
    let port = written(&fixture.lea, "Port", "team", text).await;
    timeout(NEWS_LIMIT, fixture.client.next_event("memory.changed"))
        .await
        .expect("an event in time");
    let waiting = written(&fixture.max, "Waits", "project", "See [[Port]]").await;

    let entries = office_entries(&mut fixture.client).await;

    let shown: Vec<&str> = entries
        .iter()
        .map(|entry| entry["entry_id"].as_str().expect("id"))
        .collect();
    assert_eq!(shown.len(), 4);
    assert!(shown.is_sorted());
    let changed_at = entry_of(&entries, &port)["changed_at"].clone();
    assert_eq!(
        entry_of(&entries, &port),
        &json!({"entry_id": port, "scope": {"kind": "team", "id": fixture.web}, "title": "Port",
                "kind": "fact", "state": "active", "changed_at": changed_at, "marks": ["new"],
                "author": {"kind": "agent", "id": fixture.lea.id, "name": "lea"},
                "links": [wide]})
    );
    let wide_entry = entry_of(&entries, &wide);
    assert_eq!(
        (&wide_entry["scope"], &wide_entry["marks"]),
        (&project, &json!(["pinned"]))
    );
    let waits = entry_of(&entries, &waiting);
    assert_eq!(
        (&waits["state"], &waits["marks"]),
        (&json!("proposed"), &json!(["waiting"]))
    );
    assert_eq!(waits["links"], json!([]), "a proposed entry has no links");
    assert_eq!(
        entry_of(&entries, &alone)["links"],
        json!([]),
        "a team of no project"
    );
    assert_ne!(revision(&mut fixture.client).await, before);

    // A proposal that waits marks its active entry.
    call(
        &fixture.max.caller,
        "memory.replace",
        &replace_fields(&wide, 1, "y"),
    )
    .await;
    let entries = office_entries(&mut fixture.client).await;
    assert_eq!(
        entry_of(&entries, &wide)["marks"],
        json!(["pinned", "waiting"])
    );
    fixture.office.serving.stop().await;
}

/// US2/S1 and S3: an entry names its links and what links to it.
#[tokio::test]
async fn an_open_entry_names_its_links_and_what_links_to_it() {
    let mut fixture = Fixture::open().await;
    let web = json!({"kind": "team", "id": fixture.web});
    let wide = seed(
        &fixture.database(),
        ("project", &fixture.project),
        &["Wide rule".to_owned()],
        "See [[Port]]",
    )
    .remove(0);
    let text = "[[wide rule]] [[ Wide rule]] [[Port]] [[gone]]";
    let port = written(&fixture.lea, "Port", "team", text).await;
    let later = written(&fixture.lea, "Later", "team", "[[Port]] and [[port]]").await;

    let entry = opened(&mut fixture.client, &port).await;

    let target = json!({"entry_id": wide, "title": "Wide rule",
                        "scope": {"kind": "project", "id": fixture.project}});
    assert_eq!(
        entry["links"],
        json!([
            {"written": "wide rule", "is_self": false, "target": target},
            {"written": " Wide rule", "is_self": false, "target": target},
            {"written": "Port", "is_self": true, "target": null},
            {"written": "gone", "is_self": false, "target": null},
        ])
    );
    // A project reaches no team, so the entry of the project is not named.
    assert_eq!(
        entry["linked_from"],
        json!([{"entry_id": later, "title": "Later", "scope": web}])
    );
    assert_eq!(entry["linked_from_more"], 0);
    let wide_entry = opened(&mut fixture.client, &wide).await;
    assert_eq!(wide_entry["linked_from"][0]["entry_id"], port);

    let version = json!({"entry_id": port, "version": 1});
    ok(&mut fixture.client, "memory.archive", version).await;
    let archived = opened(&mut fixture.client, &port).await;
    assert_eq!(
        (
            &archived["links"],
            &archived["linked_from"],
            &archived["linked_from_more"]
        ),
        (&json!([]), &json!([]), &json!(0))
    );
    assert_eq!(links_of(&mut fixture.client, &later).await, json!([]));
    fixture.office.serving.stop().await;
}

/// The cap of FR-004: the newest 100 and the number of the others.
#[tokio::test]
async fn an_entry_names_at_most_100_that_link_to_it() {
    let mut fixture = Fixture::open().await;
    let titles: Vec<String> = (0..103).map(|number| format!("Note {number}")).collect();
    let database = fixture.database();
    let sources = seed(&database, ("team", &fixture.web), &titles, "See [[Port]]");
    for (place, id) in (1_i64..).zip(&sources) {
        database
            .execute(
                "UPDATE memory_entries SET changed_at = ?2 WHERE id = ?1",
                rusqlite::params![id, place],
            )
            .expect("time");
    }
    let port = written(&fixture.lea, "Port", "team", "x").await;

    let entry = opened(&mut fixture.client, &port).await;

    let linked = entry["linked_from"].as_array().expect("linked_from");
    assert_eq!(linked.len(), 100);
    assert_eq!(linked[0]["entry_id"], sources[102]);
    assert_eq!(entry["linked_from_more"], 3);
    fixture.office.serving.stop().await;
}

/// US2/S2: a link follows its target to another title, until another entry
/// takes the old one.
#[tokio::test]
async fn a_link_follows_a_renamed_entry_until_another_takes_the_title() {
    let mut fixture = Fixture::open().await;
    let port = written(&fixture.lea, "Port", "team", "x").await;
    let source = written(&fixture.lea, "Source", "team", "See [[port]]").await;
    let client = &mut fixture.client;
    assert_eq!(links_of(client, &source).await, json!([port]));

    renamed(client, &port, "PORT of the server").await;
    renamed(client, &port, "Socket").await;
    assert_eq!(links_of(client, &source).await, json!([port]));
    let shown = &opened(client, &source).await["links"][0];
    assert_eq!(
        (&shown["written"], &shown["target"]["title"]),
        (&json!("port"), &json!("Socket"))
    );

    let other = seed(
        &fixture.database(),
        ("team", &fixture.web),
        &["Port".to_owned()],
        "x",
    )
    .remove(0);
    let client = &mut fixture.client;
    assert_eq!(links_of(client, &source).await, json!([other]));
    renamed(client, &other, "Plug").await;
    // Both had the title; the second one gave it up last.
    assert_eq!(links_of(client, &source).await, json!([other]));
    ok(
        client,
        "memory.archive",
        json!({"entry_id": other, "version": 2}),
    )
    .await;
    assert_eq!(links_of(client, &source).await, json!([port]));
    fixture.office.serving.stop().await;
}

/// A team takes its links to its new project, and an archived one leaves.
#[tokio::test]
async fn a_moved_team_links_into_its_new_project_and_an_archived_one_leaves() {
    let mut fixture = Fixture::open().await;
    let wide = seed(
        &fixture.database(),
        ("project", &fixture.project),
        &["Wide rule".to_owned()],
        "x",
    )
    .remove(0);
    let source = written(&fixture.lea, "Source", "team", "See [[Wide rule]]").await;
    let client = &mut fixture.client;
    let in_project = revision(client).await;
    let away = json!({"team_id": fixture.web, "project_id": null,
                      "expected_project_id": fixture.project});
    ok(client, "team.move", away).await;
    assert_eq!(links_of(client, &source).await, json!([]));
    assert_ne!(revision(client).await, in_project);
    let back = json!({"team_id": fixture.web, "project_id": fixture.project,
                      "expected_project_id": null});
    ok(client, "team.move", back).await;
    assert_eq!(
        opened(client, &wide).await["linked_from"][0]["entry_id"],
        source
    );

    archive_agent(client, &fixture.lea.id).await;

    let entries = office_entries(client).await;
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(found(client, "").await, ids([&wide]));
    assert_eq!(opened(client, &wide).await["linked_from"], json!([]));
    fixture.office.serving.stop().await;
}

/// FR-004: the search reads the texts and the changes that wait.
#[tokio::test]
async fn the_search_reads_texts_and_changes_that_wait() {
    let mut fixture = Fixture::open().await;
    let port = written(&fixture.lea, "Port", "team", "The server uses 4100").await;
    let wide = written(&fixture.max, "Wide", "project", "For every server").await;
    pin(&fixture.database(), &port, 5);
    call(
        &fixture.max.caller,
        "memory.replace",
        &replace_fields(&port, 1, "The proxy uses 4200"),
    )
    .await;
    let client = &mut fixture.client;
    assert_eq!(found(client, "SERVER").await, ids([&port, &wide]));
    assert_eq!(found(client, "server 4100").await, ids([&port]));
    assert_eq!(found(client, "proxy").await, ids([&port]));
    // Each version is looked at alone.
    assert_eq!(found(client, "proxy 4100").await, ids([]));
    assert_eq!(found(client, " ").await, ids([&port, &wide]));
    let answer = ok(client, "memory.graph.search", json!({"query": "x"})).await;
    assert_eq!(answer["revision"], revision(client).await);
    for (kind, fields) in [
        ("memory.graph", json!({"scope": "team"})),
        ("memory.graph", json!({"after": 5})),
        ("memory.graph.search", json!({})),
        ("memory.graph.search", json!({"query": "x".repeat(201)})),
    ] {
        let answer = client.ask(kind, fields).await;
        assert_eq!(error_text(&answer).0, "invalid", "{answer}");
    }
    fixture.office.serving.stop().await;
}

/// SC-002: reading marks nothing as seen, and no agent gets any of it.
#[tokio::test]
async fn reading_changes_nothing_and_an_agent_gets_none_of_it() {
    let mut fixture = Fixture::open().await;
    let port = written(&fixture.lea, "Port", "team", "See [[Later]]").await;
    written(&fixture.lea, "Later", "team", "See [[Port]]").await;
    let web = json!({"scope": {"kind": "team", "id": fixture.web}});
    let news = ok(&mut fixture.client, "memory.scopes", json!({})).await;
    let list = ok(&mut fixture.client, "memory.list", web.clone()).await;
    office_entries(&mut fixture.client).await;
    found(&mut fixture.client, "port").await;
    opened(&mut fixture.client, &port).await;
    assert_eq!(
        ok(&mut fixture.client, "memory.scopes", json!({})).await,
        news
    );
    assert_eq!(
        ok(&mut fixture.client, "memory.list", web.clone()).await,
        list
    );

    let before = revision(&mut fixture.client).await;
    let seen = json!({"scope": web["scope"], "newest_change": list["newest_change"]});
    ok(&mut fixture.client, "memory.seen", seen).await;
    assert_ne!(
        revision(&mut fixture.client).await,
        before,
        "the marks changed"
    );

    let (ceo_id, ceo) = running_placed(
        &fixture.office,
        &mut fixture.client,
        "ceo",
        (Role::Ceo, None),
        "",
    )
    .await;
    let requests = [
        ("memory.graph", json!({})),
        ("memory.graph.search", json!({"query": "port"})),
        ("memory.entry", json!({"entry_id": port})),
    ];
    for caller in [&ceo, &fixture.lea.caller] {
        for (kind, fields) in &requests {
            let answer = call(caller, kind, fields).await;
            assert_eq!(error_text(&answer), ("refused", PERSON_ONLY), "{kind}");
            assert!(!answer.to_string().contains("Port"), "{answer}");
        }
    }
    let lea = fixture.lea.id.clone();
    for agent in [&ceo_id, &lea] {
        assert_eq!(fixture.refusals_of(agent).await.len(), requests.len());
    }
    fixture.office.serving.stop().await;
}

/// A replaced secret value stands in the title and in the link, so the link
/// still leads there, and no answer holds the value.
#[tokio::test]
async fn a_link_to_a_title_with_a_replaced_secret_still_leads_there() {
    const VALUE: &str = "Marker-Value-0119";
    let mut fixture = Fixture::open().await;
    let key = written(&fixture.lea, &format!("Key {VALUE}"), "team", "x").await;
    let text = format!("Use [[Key {VALUE}]]");
    let source = written(&fixture.lea, "Source", "team", &text).await;
    let client = &mut fixture.client;
    assert_eq!(links_of(client, &source).await, json!([key]));
    let before = revision(client).await;

    assert_eq!(save(client, "API_KEY", VALUE).await["ok"], true);

    assert_ne!(revision(client).await, before);
    assert_eq!(links_of(client, &source).await, json!([key]));
    let entry = opened(client, &source).await;
    assert_eq!(entry["links"][0]["written"], "Key [secret API_KEY]");
    assert_eq!(found(client, VALUE).await, ids([]));
    let answers = json!([office_entries(client).await, entry]).to_string();
    assert!(!answers.contains(VALUE), "{answers}");
    fixture.office.serving.stop().await;
}

/// The office of SC-009: every entry over the pages, with its links.
#[tokio::test]
async fn a_large_office_comes_whole_with_its_links() {
    let mut fixture = Fixture::open().await;
    let database = fixture.database();
    let mut scopes = vec![("team", fixture.web.clone()), ("team", fixture.ops.clone())];
    while scopes.len() < MEMORIES {
        let fields = json!({"name": format!("Project {}", scopes.len()),
                            "folder": fixture.office.work_path()});
        let made = ok(&mut fixture.client, "project.create", fields).await;
        scopes.push(("project", id_of(&made)));
    }
    let titles: Vec<String> = (0..ENTRIES_PER_MEMORY)
        .map(|number| format!("Entry {number}"))
        .collect();
    for (kind, id) in &scopes {
        for (number, entry) in seed(&database, (kind, id), &titles, "x").iter().enumerate() {
            let links: Vec<String> = (1..=LINKS_PER_ENTRY)
                .map(|step| format!("[[Entry {}]]", (number + step) % ENTRIES_PER_MEMORY))
                .collect();
            let text = format!("{} {}", links.join(" "), "word ".repeat(300));
            database
                .execute(
                    "UPDATE memory_entries SET text = ?2 WHERE id = ?1",
                    [entry, &text],
                )
                .expect("text");
        }
    }

    let entries = office_entries(&mut fixture.client).await;

    assert_eq!(entries.len(), MEMORIES * ENTRIES_PER_MEMORY);
    let links: usize = entries
        .iter()
        .map(|entry| entry["links"].as_array().expect("links").len())
        .sum();
    assert_eq!(links, MEMORIES * ENTRIES_PER_MEMORY * LINKS_PER_ENTRY);
    assert_eq!(
        found(&mut fixture.client, "word 199").await.len(),
        3 * MEMORIES
    );
    let first = entries[0]["entry_id"].as_str().expect("id").to_owned();
    let entry = opened(&mut fixture.client, &first).await;
    assert_eq!(
        entry["linked_from"].as_array().expect("linked").len(),
        LINKS_PER_ENTRY
    );
    fixture.office.serving.stop().await;
}
