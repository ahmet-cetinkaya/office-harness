// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The CEO guide requests (0073/FR-005 to FR-008) through a real server and
//! the real helper: the person reads, saves, and resets the guide and each
//! change is recorded with no target agent, and a CEO, a team lead, and a
//! member are each refused every `ceo_guide.*` request, with the reason and a
//! record, so the stored guide never changes.

mod support;

use hierarchy_domain::Role;
use serde_json::{Value, json};
use support::archive_office::running_placed;
use support::office_client::{Client, Office, error_text};
use support::secret_agents::{Caller, actions_of, call, kind_entries};

const PERSON_ONLY_REASON: &str = "only the person does this";
const GUIDE_REQUESTS: [&str; 3] = ["ceo_guide.get", "ceo_guide.save", "ceo_guide.reset"];
const CUSTOM_GUIDE: &str = "The custom guide of the person.";

struct Fixture {
    office: Office,
    client: Client,
    callers: [(&'static str, String, Caller); 3],
}

async fn fixture() -> Fixture {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (ceo_id, ceo) = running_placed(&office, &mut client, "ceo", (Role::Ceo, None), "").await;
    let (lead_id, lead) = running_placed(
        &office,
        &mut client,
        "lead",
        (Role::Lead, Some(&ceo_id)),
        "",
    )
    .await;
    let (member_id, member) = running_placed(
        &office,
        &mut client,
        "member",
        (Role::Member, Some(&lead_id)),
        "",
    )
    .await;
    Fixture {
        office,
        client,
        callers: [
            ("ceo", ceo_id, ceo),
            ("lead", lead_id, lead),
            ("member", member_id, member),
        ],
    }
}

fn result_of(answer: &Value) -> &Value {
    assert_eq!(answer["ok"], true, "{answer}");
    &answer["result"]
}

async fn guide_of(client: &mut Client) -> Value {
    let answer = client.ask("ceo_guide.get", json!({})).await;
    result_of(&answer).clone()
}

/// The `guide_change` entries of the action record, oldest first, as
/// `(actor, target agent, detail)`.
fn guide_entries(office: &Office) -> Vec<(String, Option<String>, String)> {
    let connection =
        rusqlite::Connection::open(office.serving.office.config.database_path()).expect("database");
    let mut statement = connection
        .prepare(
            "SELECT actor, target_agent_id, detail FROM audit_actions \
             WHERE action = 'guide_change' ORDER BY id",
        )
        .expect("statement");
    statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("rows")
}

#[tokio::test]
async fn the_person_reads_saves_and_resets_the_guide_and_each_change_is_recorded() {
    let mut fixture = fixture().await;

    let default = guide_of(&mut fixture.client).await;
    assert_eq!(default["source"], "default");
    assert_eq!(default["has_newer_default"], false);

    let saved = fixture
        .client
        .ask("ceo_guide.save", json!({"text": CUSTOM_GUIDE}))
        .await;
    assert_eq!(result_of(&saved)["source"], "custom");
    assert_eq!(result_of(&saved)["text"], CUSTOM_GUIDE);
    assert_eq!(guide_of(&mut fixture.client).await["text"], CUSTOM_GUIDE);

    let reset = fixture.client.ask("ceo_guide.reset", json!({})).await;
    assert_eq!(result_of(&reset)["source"], "default");
    assert_eq!(result_of(&reset)["text"], default["text"]);

    let entries = guide_entries(&fixture.office);
    assert_eq!(entries.len(), 2, "{entries:?}");
    for (actor, target, _) in &entries {
        assert_eq!(actor, "user");
        assert_eq!(target, &None);
    }
    assert!(entries[0].2.ends_with(&format!("to \"{CUSTOM_GUIDE}\"")));
    assert!(
        entries[1]
            .2
            .starts_with(&format!("from \"{CUSTOM_GUIDE}\""))
    );
}

#[tokio::test]
async fn a_refused_save_of_the_person_keeps_the_guide_and_records_nothing() {
    let mut fixture = fixture().await;
    fixture
        .client
        .ask("ceo_guide.save", json!({"text": CUSTOM_GUIDE}))
        .await;

    for text in ["   ", "bell\u{7}", &"a".repeat(4_001)] {
        let answer = fixture
            .client
            .ask("ceo_guide.save", json!({"text": text}))
            .await;

        assert_eq!(error_text(&answer).0, "invalid", "{answer}");
    }

    assert_eq!(guide_of(&mut fixture.client).await["text"], CUSTOM_GUIDE);
    assert_eq!(guide_entries(&fixture.office).len(), 1);
}

/// SC-006: 3 requests from each of a CEO, a team lead, and a member are
/// refused as the person's own and recorded (9 of 9), and the guide that the
/// person saved never changes.
#[tokio::test]
async fn an_agent_is_refused_every_guide_request_and_the_refusal_is_recorded() {
    let mut fixture = fixture().await;
    fixture
        .client
        .ask("ceo_guide.save", json!({"text": CUSTOM_GUIDE}))
        .await;
    let entries_before = guide_entries(&fixture.office).len();
    let mut refused = 0;

    for (role, agent_id, caller) in &fixture.callers {
        for kind in GUIDE_REQUESTS {
            let before =
                kind_entries(&actions_of(&mut fixture.client, agent_id).await, "refused").len();

            let answer = call(caller, kind, &json!({"text": "Taken over."})).await;

            let (code, message) = error_text(&answer);
            assert_eq!(
                (code, message),
                ("refused", PERSON_ONLY_REASON),
                "{role} {kind}"
            );
            let after =
                kind_entries(&actions_of(&mut fixture.client, agent_id).await, "refused").len();
            assert_eq!(after, before + 1, "{role} {kind}");
            assert_eq!(guide_of(&mut fixture.client).await["text"], CUSTOM_GUIDE);
            refused += 1;
        }
    }

    assert_eq!(refused, 9);
    assert_eq!(guide_entries(&fixture.office).len(), entries_before);
}
