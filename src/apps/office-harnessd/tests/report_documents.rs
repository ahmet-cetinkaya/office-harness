// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! `report.send` with a document and choices, through the real helper (0107):
//! the office keeps one copy, tells each refusal, and removes what no item
//! names.

mod support;

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};

use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use support::office_client::{Client, Leave, Office, error_text};
use support::secret_agents::{
    Caller, actions_of, call, contains, data_folder_bytes, kind_entries, running_agent, save,
};

const REPORT: &str = "report.send";
const PLAN: &str = "# Plan\n\nKeep the old table.\n";
const VALUE: &str = "marker-value-0107";
/// The reports of one agent in 60 seconds (0015/FR-006).
const REPORT_LIMIT: usize = 5;
/// The refused documents of one agent in 60 seconds (0107/FR-002).
const REFUSAL_LIMIT: usize = 10;

struct Fixture {
    office: Office,
    client: Client,
    agent_id: String,
    sender: Caller,
}

impl Fixture {
    async fn open() -> Self {
        let office = Office::open().await;
        let mut client = office.client().await;
        let (agent_id, sender) = running_agent(&office, &mut client, "ana").await;
        Self {
            office,
            client,
            agent_id,
            sender,
        }
    }

    fn write(&self, name: &str, content: impl AsRef<[u8]>) {
        fs::write(self.path(name), content).expect("file of the agent");
    }

    fn path(&self, name: &str) -> PathBuf {
        Path::new(self.office.work_path()).join(name)
    }

    async fn sends(&self, fields: Value) -> Value {
        let mut report = json!({"kind": "question", "text": "keep it?"});
        report
            .as_object_mut()
            .expect("fields")
            .extend(fields.as_object().expect("fields").clone());
        call(&self.sender, REPORT, &report).await
    }

    async fn report(&mut self) -> Value {
        report_of(&mut self.client, &self.agent_id).await
    }
}

async fn report_of(client: &mut Client, agent_id: &str) -> Value {
    let answer = client.ask("needs_you.list", json!({})).await;
    answer["result"]["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|item| item["agent_id"] == agent_id)
        .expect("the item of the agent")["report"]
        .clone()
}

fn copies(office: &Office) -> Vec<PathBuf> {
    fs::read_dir(office.serving.office.config.documents_folder_path())
        .expect("documents folder")
        .map(|entry| entry.expect("entry").path())
        .collect()
}

fn only_copy(office: &Office) -> PathBuf {
    let copies = copies(office);
    assert_eq!(copies.len(), 1, "{copies:?}");
    copies[0].clone()
}

#[tokio::test]
async fn a_report_keeps_one_copy_and_a_later_change_of_the_file_changes_nothing() {
    let mut office = Fixture::open().await;
    office.write("Plan.MD", PLAN);

    let answer = office
        .sends(json!({"document": "Plan.MD", "choices": ["Keep\u{1b}", "Remove"]}))
        .await;
    office.write("Plan.MD", "changed");

    assert_eq!(answer["ok"], true, "{answer}");
    let told = &answer["result"]["document"];
    assert_eq!(told["name"], "Plan.MD");
    let report = office.report().await;
    let document = &report["document"];
    assert_eq!(document["name"], "Plan.MD");
    assert_eq!(document["format"], "markdown");
    assert_eq!(document["size"], PLAN.len());
    assert_eq!(document["copied_at"], told["copied_at"]);
    assert_eq!(report["choices"], json!(["Keep\u{241b}", "Remove"]));
    let copy = only_copy(&office.office);
    assert_eq!(fs::read_to_string(&copy).expect("copy"), PLAN);
    let mode = fs::metadata(&copy).expect("copy").permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);

    let entries = actions_of(&mut office.client, &office.agent_id).await;
    let entry = kind_entries(&entries, "report")[0];
    let detail = entry["detail"].as_str().expect("detail");
    assert!(
        detail.starts_with(&format!("[document Plan.MD, {} bytes, ", PLAN.len())),
        "{detail}"
    );
    assert!(
        detail.ends_with("[2 choices] question: keep it? | choices: Keep\u{241b}; Remove"),
        "{detail}"
    );
    assert!(!detail.contains("old table"), "{detail}");
    office.office.serving.stop().await;
}

#[tokio::test]
async fn a_newer_report_and_a_dismiss_remove_the_copy() {
    let mut office = Fixture::open().await;
    office.write("plan.md", PLAN);
    office.write("page.html", "<p>two</p>");
    office.sends(json!({"document": "plan.md"})).await;
    let first = only_copy(&office.office);

    let second = office.sends(json!({"document": "page.html"})).await;
    assert_eq!(second["ok"], true, "{second}");
    let second_copy = only_copy(&office.office);
    assert_ne!(first, second_copy);
    assert_eq!(office.report().await["document"]["format"], "html");

    let plain = office.sends(json!({})).await;
    assert_eq!(
        plain["result"],
        json!({"receiver": "person", "delivery": "needs_you"})
    );
    assert_eq!(copies(&office.office), Vec::<PathBuf>::new());

    office.sends(json!({"document": "plan.md"})).await;
    only_copy(&office.office);
    office.client.dismiss_needs_you(&office.agent_id).await;
    assert_eq!(copies(&office.office), Vec::<PathBuf>::new());
    office.office.serving.stop().await;
}

#[tokio::test]
async fn each_broken_rule_refuses_the_report_and_leaves_the_earlier_one() {
    let mut office = Fixture::open().await;
    office.write("plan.md", PLAN);
    office.sends(json!({"document": "plan.md"})).await;
    let earlier = office.report().await;
    let copy = only_copy(&office.office);
    office.write("empty.md", "");
    office.write("large.md", vec![b'a'; 1_048_577]);
    office.write("binary.md", b"a\0b");
    office.write("latin.md", b"caf\xe9");
    fs::create_dir(office.path("folder.md")).expect("folder");
    let outside = tempfile::tempdir().expect("outside");
    fs::write(outside.path().join("other.md"), PLAN).expect("other");
    symlink(outside.path().join("other.md"), office.path("link.md")).expect("link");
    let token = office.office.serving.office.config.token_path();
    symlink(token, office.path("token.md")).expect("link");
    let not_in_folder = "the document is not a file in your folder";
    let absolute = outside.path().join("other.md");

    let cases = [
        ("missing.md", not_in_folder),
        (absolute.to_str().expect("utf-8"), not_in_folder),
        ("link.md", not_in_folder),
        ("token.md", not_in_folder),
        ("folder.md", not_in_folder),
        ("empty.md", "the document is empty"),
        ("large.md", "the document is larger than 1 MiB"),
        ("binary.md", "the document is not a UTF-8 text file"),
        ("latin.md", "the document is not a UTF-8 text file"),
    ];
    assert!(cases.len() > REPORT_LIMIT, "a refusal must use no slot");
    for (path, reason) in cases {
        let answer = office.sends(json!({"document": path})).await;
        assert_eq!(error_text(&answer), ("refused", reason), "{path}");
    }

    assert_eq!(office.report().await, earlier);
    assert_eq!(only_copy(&office.office), copy);
    let entries = actions_of(&mut office.client, &office.agent_id).await;
    assert_eq!(
        kind_entries(&entries, "report").len(),
        cases.len() + 1,
        "each refusal and the accepted report have an entry"
    );

    // One more refusal closes the way for a minute, also for a good file, and
    // a report without a document still goes.
    assert_eq!(cases.len() + 1, REFUSAL_LIMIT);
    office.sends(json!({"document": "empty.md"})).await;
    let closed = office.sends(json!({"document": "plan.md"})).await;
    assert_eq!(
        error_text(&closed),
        (
            "refused",
            "too many documents of yours were refused; try again in a minute"
        )
    );
    assert_eq!(office.sends(json!({})).await["ok"], true);
    office.office.serving.stop().await;
}

#[tokio::test]
async fn a_shape_that_is_no_document_or_no_choice_is_invalid() {
    let office = Fixture::open().await;
    office.write("plan.txt", PLAN);
    let one_file = "document is the path of one .md or .html file";
    let choices = "choices are at most 4 different texts of 1 to 80 characters";

    for (fields, reason) in [
        (json!({"document": "plan.txt"}), one_file),
        (json!({"document": ["a.md", "b.md"]}), one_file),
        (json!({"choices": ["a", "a"]}), choices),
        (json!({"choices": ["1", "2", "3", "4", "5"]}), choices),
        (json!({"choices": ["x".repeat(81)]}), choices),
    ] {
        let answer = office.sends(fields.clone()).await;
        assert_eq!(error_text(&answer), ("invalid", reason), "{fields}");
    }
    assert_eq!(copies(&office.office), Vec::<PathBuf>::new());
    office.office.serving.stop().await;
}

#[tokio::test]
async fn a_secret_value_is_replaced_when_it_is_kept_and_when_it_is_saved_later() {
    let mut office = Fixture::open().await;
    assert_eq!(save(&mut office.client, "KEY", VALUE).await["ok"], true);
    let later = "later-value-0107";
    let name = format!("{VALUE}.md");
    office.write(&name, format!("use {VALUE} and {later}"));

    let answer = office
        .sends(
            json!({"document": name, "choices": [format!("Send {VALUE}"), format!("Not {later}")]}),
        )
        .await;
    assert_eq!(
        answer["result"]["document"]["name"], "[secret KEY].md",
        "{answer}"
    );
    let saved = save(&mut office.client, "LATER", later).await;
    assert_eq!(saved["ok"], true, "{saved}");

    let report = office.report().await;
    let text = "use [secret KEY] and [secret LATER]";
    assert_eq!(
        fs::read_to_string(only_copy(&office.office)).expect("copy"),
        text
    );
    assert_eq!(report["document"]["size"], text.len());
    assert_eq!(
        report["choices"],
        json!(["Send [secret KEY]", "Not [secret LATER]"])
    );
    let written = data_folder_bytes(&office.office.serving.office.config.data_folder);
    assert!(!contains(&written, VALUE));
    office.office.serving.stop().await;
}

#[tokio::test]
async fn a_damaged_copy_stops_no_change_of_a_secret_and_its_item_stays() {
    let mut office = Fixture::open().await;
    office.write("plan.md", PLAN);

    for change in ["save", "replace", "delete"] {
        office.sends(json!({"document": "plan.md"})).await;
        let copy = only_copy(&office.office);
        fs::write(&copy, b"\xff damaged").expect("damage");

        let answer = match change {
            "save" => save(&mut office.client, "KEY", VALUE).await,
            "replace" => save(&mut office.client, "KEY", "other-value-0107").await,
            _ => {
                office
                    .client
                    .ask("secret.delete", json!({"name": "KEY"}))
                    .await
            }
        };

        assert_eq!(answer["ok"], true, "{change}: {answer}");
        assert_eq!(copies(&office.office), Vec::<PathBuf>::new(), "{change}");
        let document = office.report().await["document"].clone();
        assert_eq!(document["name"], "plan.md", "{change}");
        let shown = office
            .client
            .ask(
                "needs_you.document.read",
                json!({"document_id": document["id"], "offset": 0}),
            )
            .await;
        assert_eq!(
            error_text(&shown),
            ("not_found", "the document is missing"),
            "{change}"
        );
    }
    office.office.serving.stop().await;
}

/// Each value of 8 bytes becomes a longer placeholder.
#[tokio::test]
async fn a_document_that_a_placeholder_makes_too_large_is_refused_at_the_report() {
    let mut office = Fixture::open().await;
    let value = "val-0107";
    assert_eq!(
        save(&mut office.client, "LONG_NAME", value).await["ok"],
        true
    );
    office.write("plan.md", value.repeat(100_000));

    let answer = office.sends(json!({"document": "plan.md"})).await;

    assert_eq!(
        error_text(&answer),
        ("refused", "the document is larger than 1 MiB")
    );
    assert_eq!(copies(&office.office), Vec::<PathBuf>::new());
    office.office.serving.stop().await;
}

#[tokio::test]
async fn a_restart_keeps_the_copy_of_an_item_and_removes_the_others() {
    let office = Fixture::open().await;
    office.write("plan.md", PLAN);
    office.sends(json!({"document": "plan.md"})).await;
    let copy = only_copy(&office.office);
    let folder = office.office.serving.office.config.documents_folder_path();
    let Fixture {
        office,
        client,
        agent_id,
        ..
    } = office;
    drop(client);

    let office =
        Box::pin(
            office.restart_editing(Leave::Normally, ServerOptions::default(), |_| {
                let left = "00000000-0000-4000-8000-000000000001";
                fs::write(folder.join(left), "left").expect("left copy");
                fs::write(folder.join(format!("{left}.new")), "part").expect("part");
            }),
        )
        .await;

    assert_eq!(only_copy(&office), copy);
    assert_eq!(fs::read_to_string(&copy).expect("copy"), PLAN);
    let mut client = office.client().await;
    let report = report_of(&mut client, &agent_id).await;
    assert_eq!(report["document"]["name"], "plan.md");
    office.serving.stop().await;
}

#[tokio::test]
async fn an_answer_records_the_copy_that_the_person_saw() {
    let mut office = Fixture::open().await;
    office.write("plan.md", PLAN);
    office.sends(json!({"document": "plan.md"})).await;
    let report = office.report().await;
    let items = office.client.ask("needs_you.list", json!({})).await;
    let read = office
        .client
        .ask(
            "needs_you.document.read",
            json!({"document_id": report["document"]["id"], "offset": 0}),
        )
        .await;

    let answer = office
        .client
        .ask(
            "needs_you.answer",
            json!({"agent_id": office.agent_id, "text": "keep it",
                "report_id": report["id"], "event_id": items["result"]["items"][0]["event_id"]}),
        )
        .await;

    assert_eq!(answer["ok"], true, "{answer}");
    let fingerprint = read["result"]["fingerprint"].as_str().expect("fingerprint");
    let entries = actions_of(&mut office.client, &office.agent_id).await;
    let detail = kind_entries(&entries, "answer")[0]["detail"]
        .as_str()
        .expect("detail")
        .to_owned();
    assert!(
        detail.starts_with(&format!("[document {fingerprint}] answer accepted")),
        "{detail}"
    );
    office.office.serving.stop().await;
}
