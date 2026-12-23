// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! Attachments of agents on a card (0090/FR-012, D13) through a real server,
//! real agent sessions, and the real helper: an agent lists the attachments,
//! adds a file of its working folder, and copies an attachment into the copy
//! folder of its working folder. An agent without a working folder of its own
//! uses the folder of its project, as it runs there (0105). A path outside the folder, a link, a named
//! pipe, an overwrite, a link in the copy path, a member that does not hold
//! the card, an archived agent, and the 21st change in a minute are refused
//! and recorded; a granted secret value in a file name is kept as a
//! placeholder everywhere. The swaps between a check and an open are tested
//! in `bridges/agent_attachment_files.tests.rs`, where a hook can sit between
//! the two steps.

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use hierarchy_domain::Role;
use serde_json::{Value, json};
use support::git_repo::git;
use support::git_repository::{Repository, clis_with_git};
use support::lead::place;
use support::office_client::{Client, Office, error_text};
use support::secret_agents::{
    Caller, FIRST_VALUE, actions_of, call, caller_of, contains, data_folder_bytes, grant, helper,
    save,
};
use tokio::time::timeout;

const PIPE_ANSWER_LIMIT: Duration = Duration::from_secs(2);
const CHANGES_PER_MINUTE: usize = 20;
const PLACEHOLDER: &str = "[secret API_KEY]";
const COPY_FOLDER: &str = ".office-attachments";

/// A board agent `Boss` (the CEO), the card assignee `Worker`, and `Other`, a
/// member that holds no card. Each session hands its environment over and records
/// every byte that its terminal receives.
struct Fixture {
    office: Office,
    client: Client,
    boss: Caller,
    worker_id: String,
    worker: Caller,
    other_id: String,
    other: Caller,
}

fn session_body(records: &Path, name: &str) -> String {
    let folder = records.display();
    format!(
        "env > {folder}/{name}.part\nmv {folder}/{name}.part {folder}/{name}.env\n\
         stty raw echo\ncat >> {folder}/{name}.typed\n"
    )
}

async fn started(office: &Office, client: &mut Client, name: &str) -> (String, Caller) {
    office
        .clis
        .add(name, &session_body(office.records_path(), name));
    let id = client.create_agent(office, name, name, None).await;
    client.start(&id).await;
    (id, caller_of(office.records_path(), name).await)
}

async fn fixture() -> Fixture {
    let office = Office::open().await;
    let mut client = office.client().await;
    let (boss_id, boss) = started(&office, &mut client, "Boss").await;
    place(&office, &boss_id, Role::Ceo, None);
    // A member sits under a team lead, which needs no session of its own.
    let lead_id = client.create_agent(&office, "Lead", "Lead", None).await;
    place(&office, &lead_id, Role::Lead, Some(&boss_id));
    let (worker_id, worker) = started(&office, &mut client, "Worker").await;
    place(&office, &worker_id, Role::Member, Some(&lead_id));
    let (other_id, other) = started(&office, &mut client, "Other").await;
    place(&office, &other_id, Role::Member, Some(&lead_id));
    Fixture {
        office,
        client,
        boss,
        worker_id,
        worker,
        other_id,
        other,
    }
}

impl Fixture {
    /// A card that the person made, held by `Worker`.
    async fn card_of_worker(&mut self, title: &str) -> Value {
        let created = self
            .client
            .ask(
                "board.create",
                json!({"title": title, "note": "a note", "status": "todo",
                       "request_key": title, "assignee_id": self.worker_id}),
            )
            .await;
        assert_eq!(created["ok"], true, "{created}");
        created["result"]["card"].clone()
    }

    async fn refusals_of(&mut self, agent_id: &str) -> Vec<Value> {
        actions_of(&mut self.client, agent_id)
            .await
            .into_iter()
            .filter(|entry| entry["action"] == "refused")
            .collect()
    }

    /// What the person sees of a card: the attachments and the activity.
    async fn page_of(&mut self, card_id: &Value) -> Value {
        let read = self
            .client
            .ask("board.get", json!({"card_id": card_id}))
            .await;
        assert_eq!(read["ok"], true, "{read}");
        read["result"].clone()
    }

    /// The person uploads a text file under `name` and answers its id.
    async fn person_uploads(&mut self, card: &Value, name: &str) -> String {
        let bytes = format!("bytes of {name}");
        let begun = self
            .client
            .ask(
                "board.attachment.begin",
                json!({"card_id": card["id"], "name": name, "size": bytes.len()}),
            )
            .await;
        assert_eq!(begun["ok"], true, "{begun}");
        let upload_id = begun["result"]["upload_id"].clone();
        let part = self
            .client
            .ask(
                "board.attachment.part",
                json!({"upload_id": upload_id, "index": 0,
                       "data": STANDARD.encode(bytes.as_bytes())}),
            )
            .await;
        assert_eq!(part["ok"], true, "{part}");
        let finished = self
            .client
            .ask("board.attachment.finish", json!({"upload_id": upload_id}))
            .await;
        assert_eq!(finished["ok"], true, "{finished}");
        finished["result"]["attachment"]["id"]
            .as_str()
            .expect("id")
            .to_owned()
    }

    fn work_folder(&self) -> PathBuf {
        fs::canonicalize(self.office.work_path()).expect("work folder")
    }

    fn write_work_file(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let path = self.work_folder().join(name);
        fs::write(&path, bytes).expect("work file");
        path
    }

    async fn attachments_by(&self, caller: &Caller, card: &Value) -> Vec<Value> {
        let listed = call(
            caller,
            "board.attachment.list",
            &json!({"card_id": card["id"]}),
        )
        .await;
        assert_eq!(listed["ok"], true, "{listed}");
        listed["result"]["attachments"]
            .as_array()
            .expect("attachments")
            .clone()
    }
}

fn refusal_of(answer: &Value) -> &str {
    let (code, message) = error_text(answer);
    assert_eq!(code, "refused", "{answer}");
    message
}

/// Every file under the folder with its bytes, but not the copy folder.
fn files_outside_copy_folder(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut pending = vec![folder.to_path_buf()];
    while let Some(next) = pending.pop() {
        for entry in fs::read_dir(&next).expect("folder").flatten() {
            let path = entry.path();
            if path.file_name().is_some_and(|name| name == COPY_FOLDER) {
                continue;
            }
            if path.is_dir() && !path.is_symlink() {
                pending.push(path);
            } else {
                found.insert(path.clone(), fs::read(&path).unwrap_or_default());
            }
        }
    }
    found
}

fn add_fields(card: &Value, path: &str) -> Value {
    json!({"card_id": card["id"], "path": path})
}

fn get_fields(attachment_id: &str) -> Value {
    json!({"attachment_id": attachment_id})
}

fn data_folder(office: &Office) -> PathBuf {
    office
        .serving
        .office
        .config
        .database_path()
        .parent()
        .expect("data folder")
        .to_path_buf()
}

#[tokio::test]
async fn a_file_of_the_working_folder_is_kept_and_listed_for_the_agent_and_the_person() {
    let mut fixture = fixture().await;
    let card = fixture.card_of_worker("Task").await;
    fixture.write_work_file("notes.txt", b"my notes");

    let added = call(
        &fixture.worker,
        "board.attachment.add",
        &add_fields(&card, "notes.txt"),
    )
    .await;

    assert_eq!(added["ok"], true, "{added}");
    let kept = &added["result"]["attachment"];
    assert_eq!(kept["name"], "notes.txt");
    assert_eq!(kept["kind"], "text");
    assert_eq!(kept["size"], 8);
    let listed = fixture.attachments_by(&fixture.worker, &card).await;
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0]["id"], kept["id"]);
    let page = fixture.page_of(&card["id"]).await;
    assert_eq!(page["attachments"][0]["name"], "notes.txt");
    assert_eq!(page["activity"][0]["kind"], "attachment_added");
    assert_eq!(page["activity"][0]["new_value"], "notes.txt");
    assert_eq!(
        page["activity"][0]["actor"],
        json!({"kind": "agent", "name": "Worker"})
    );
    // The board agent lists it too, and the working folder holds only the file.
    assert_eq!(fixture.attachments_by(&fixture.boss, &card).await.len(), 1);
    assert!(!fixture.work_folder().join(COPY_FOLDER).exists());
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_path_outside_the_folder_a_link_out_and_a_named_pipe_are_refused_and_recorded() {
    let mut fixture = fixture().await;
    let card = fixture.card_of_worker("Task").await;
    let outside = tempfile::tempdir().expect("outside folder");
    let outside_file = outside.path().join("outside.txt");
    fs::write(&outside_file, b"outside").expect("file");
    symlink(&outside_file, fixture.work_folder().join("link.txt")).expect("link");
    let pipe = fixture.work_folder().join("pipe.txt");
    nix::unistd::mkfifo(&pipe, nix::sys::stat::Mode::S_IRWXU).expect("pipe");
    let paths = [
        outside_file.to_str().expect("utf-8").to_owned(),
        "link.txt".to_owned(),
        "pipe.txt".to_owned(),
        "/home/user/.ssh/id_rsa".to_owned(),
        "../outside.txt".to_owned(),
    ];

    for path in &paths {
        let started = Instant::now();
        let answer = timeout(
            PIPE_ANSWER_LIMIT,
            call(
                &fixture.worker,
                "board.attachment.add",
                &add_fields(&card, path),
            ),
        )
        .await
        .expect("the answer comes within 2 seconds");
        let reason = refusal_of(&answer);
        assert!(started.elapsed() < PIPE_ANSWER_LIMIT, "{path}");
        assert!(
            !reason.contains(path.as_str()),
            "the reason names the path: {reason}"
        );
    }

    let worker_id = fixture.worker_id.clone();
    assert_eq!(fixture.refusals_of(&worker_id).await.len(), paths.len());
    assert_eq!(
        fixture.attachments_by(&fixture.worker, &card).await.len(),
        0
    );
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_copy_lands_in_the_copy_folder_with_its_path_in_the_answer_and_one_activity_entry() {
    let mut fixture = fixture().await;
    let card = fixture.card_of_worker("Task").await;
    let attachment_id = fixture.person_uploads(&card, "plan.txt").await;
    let before = files_outside_copy_folder(&fixture.work_folder());

    let copied = call(
        &fixture.worker,
        "board.attachment.get",
        &get_fields(&attachment_id),
    )
    .await;

    assert_eq!(copied["ok"], true, "{copied}");
    let expected = fixture
        .work_folder()
        .join(COPY_FOLDER)
        .join(format!("{attachment_id}-plan.txt"));
    assert_eq!(copied["result"]["path"], expected.to_str().expect("utf-8"));
    assert_eq!(fs::read(&expected).expect("copy"), b"bytes of plan.txt");
    assert_eq!(files_outside_copy_folder(&fixture.work_folder()), before);
    let page = fixture.page_of(&card["id"]).await;
    let copy_entries: Vec<&Value> = page["activity"]
        .as_array()
        .expect("activity")
        .iter()
        .filter(|entry| entry["kind"] == "attachment_copied")
        .collect();
    assert_eq!(copy_entries.len(), 1);
    assert_eq!(
        copy_entries[0]["new_value"],
        format!("{attachment_id}-plan.txt")
    );
    assert_eq!(
        page["attachments"].as_array().expect("attachments").len(),
        1
    );
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn copies_of_hostile_names_land_with_no_separator_and_no_leading_dot_and_change_nothing_outside()
 {
    let mut fixture = fixture().await;
    let card = fixture.card_of_worker("Task").await;
    let before = files_outside_copy_folder(&fixture.work_folder());
    let parent = fixture
        .work_folder()
        .parent()
        .expect("parent")
        .to_path_buf();
    let names = [
        ("../x.txt", "___x.txt"),
        (".git/hooks/pre-commit.md", "_git_hooks_pre-commit.md"),
        (".claude/settings.json", "_claude_settings.json"),
    ];

    for (name, expected) in names {
        let attachment_id = fixture.person_uploads(&card, name).await;
        let copied = call(
            &fixture.worker,
            "board.attachment.get",
            &get_fields(&attachment_id),
        )
        .await;
        assert_eq!(copied["ok"], true, "{copied}");
        let path = PathBuf::from(copied["result"]["path"].as_str().expect("path"));
        let landed = fixture
            .work_folder()
            .join(COPY_FOLDER)
            .join(format!("{attachment_id}-{expected}"));
        assert_eq!(path, landed);
        assert_eq!(
            fs::read(&landed).expect("copy"),
            format!("bytes of {name}").as_bytes()
        );
    }

    assert_eq!(files_outside_copy_folder(&fixture.work_folder()), before);
    assert!(!parent.join("x.txt").exists());
    assert!(!fixture.work_folder().join(".git").exists());
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn an_overwrite_and_a_copy_folder_that_is_a_link_are_refused_and_recorded() {
    let mut fixture = fixture().await;
    let card = fixture.card_of_worker("Task").await;
    let attachment_id = fixture.person_uploads(&card, "plan.txt").await;
    let other_id = fixture.person_uploads(&card, "other.txt").await;
    let first = call(
        &fixture.worker,
        "board.attachment.get",
        &get_fields(&attachment_id),
    )
    .await;
    assert_eq!(first["ok"], true, "{first}");
    let copy = fixture
        .work_folder()
        .join(COPY_FOLDER)
        .join(format!("{attachment_id}-plan.txt"));
    fs::write(&copy, b"edited by the agent").expect("edit");

    let again = call(
        &fixture.worker,
        "board.attachment.get",
        &get_fields(&attachment_id),
    )
    .await;

    assert!(refusal_of(&again).contains("already"), "{again}");
    assert_eq!(fs::read(&copy).expect("copy"), b"edited by the agent");

    let outside = tempfile::tempdir().expect("outside folder");
    let copy_folder = fixture.work_folder().join(COPY_FOLDER);
    fs::remove_dir_all(&copy_folder).expect("remove");
    symlink(outside.path(), &copy_folder).expect("link");

    let linked = call(
        &fixture.worker,
        "board.attachment.get",
        &get_fields(&other_id),
    )
    .await;

    refusal_of(&linked);
    assert_eq!(fs::read_dir(outside.path()).expect("outside").count(), 0);
    let worker_id = fixture.worker_id.clone();
    assert_eq!(fixture.refusals_of(&worker_id).await.len(), 2);
    let page = fixture.page_of(&card["id"]).await;
    let copied_entries = page["activity"]
        .as_array()
        .expect("activity")
        .iter()
        .filter(|entry| entry["kind"] == "attachment_copied")
        .count();
    assert_eq!(copied_entries, 1);
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn the_21st_change_of_adds_and_copies_in_a_minute_is_refused() {
    let mut fixture = fixture().await;
    let card = fixture.card_of_worker("Task").await;
    let half = CHANGES_PER_MINUTE / 2;
    let mut ids = Vec::new();
    for number in 0..half {
        fixture.write_work_file(&format!("file{number}.txt"), b"x");
        let added = call(
            &fixture.worker,
            "board.attachment.add",
            &add_fields(&card, &format!("file{number}.txt")),
        )
        .await;
        assert_eq!(added["ok"], true, "add {number}: {added}");
        ids.push(
            added["result"]["attachment"]["id"]
                .as_str()
                .expect("id")
                .to_owned(),
        );
    }
    for (number, id) in ids.iter().enumerate() {
        let copied = call(&fixture.worker, "board.attachment.get", &get_fields(id)).await;
        assert_eq!(copied["ok"], true, "copy {number}: {copied}");
    }
    fixture.write_work_file("one-too-many.txt", b"x");

    let over = call(
        &fixture.worker,
        "board.attachment.add",
        &add_fields(&card, "one-too-many.txt"),
    )
    .await;

    assert!(
        refusal_of(&over).contains("allows 20 per 60 seconds"),
        "{over}"
    );
    assert_eq!(
        fixture.attachments_by(&fixture.worker, &card).await.len(),
        half
    );
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_member_that_does_not_hold_the_card_is_refused_and_recorded() {
    let mut fixture = fixture().await;
    let card = fixture.card_of_worker("Task").await;
    fixture.write_work_file("notes.txt", b"x");
    let attachment_id = fixture.person_uploads(&card, "plan.txt").await;
    let requests = [
        ("board.attachment.list", json!({"card_id": card["id"]})),
        ("board.attachment.add", add_fields(&card, "notes.txt")),
        ("board.attachment.get", get_fields(&attachment_id)),
    ];

    for (kind, fields) in &requests {
        let answer = call(&fixture.other, kind, fields).await;
        assert!(
            refusal_of(&answer).starts_with("the board is for CEO and team lead agents"),
            "{answer}"
        );
    }

    let other_id = fixture.other_id.clone();
    assert_eq!(fixture.refusals_of(&other_id).await.len(), requests.len());
    assert!(!fixture.work_folder().join(COPY_FOLDER).exists());
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn an_archived_assignee_attaches_and_copies_no_more() {
    let mut fixture = fixture().await;
    let card = fixture.card_of_worker("Task").await;
    fixture.write_work_file("notes.txt", b"x");
    let attachment_id = fixture.person_uploads(&card, "plan.txt").await;
    let worker_id = fixture.worker_id.clone();
    let archived = fixture.client.archive(&worker_id).await;
    assert_eq!(archived["ok"], true, "{archived}");

    // The credential ends with the archived agent's session, so the helper
    // gets no answer that keeps anything.
    let added = helper(
        &fixture.worker,
        vec![
            "board.attachment.add".to_owned(),
            add_fields(&card, "notes.txt").to_string(),
        ],
    )
    .await;
    let copied = helper(
        &fixture.worker,
        vec![
            "board.attachment.get".to_owned(),
            get_fields(&attachment_id).to_string(),
        ],
    )
    .await;

    for outcome in [added, copied] {
        assert!(!String::from_utf8_lossy(&outcome.stdout).contains("\"ok\":true"));
    }
    assert_eq!(
        fixture.page_of(&card["id"]).await["attachments"]
            .as_array()
            .expect("list")
            .len(),
        1
    );
    assert!(!fixture.work_folder().join(COPY_FOLDER).exists());
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_card_deleted_after_a_copy_leaves_the_copy() {
    let mut fixture = fixture().await;
    let card = fixture.card_of_worker("Task").await;
    let attachment_id = fixture.person_uploads(&card, "plan.txt").await;
    let copied = call(
        &fixture.worker,
        "board.attachment.get",
        &get_fields(&attachment_id),
    )
    .await;
    assert_eq!(copied["ok"], true, "{copied}");
    let copy = PathBuf::from(copied["result"]["path"].as_str().expect("path"));

    let deleted = fixture
        .client
        .ask(
            "board.delete",
            json!({"card_id": card["id"], "expected_version": card["version"]}),
        )
        .await;

    assert_eq!(deleted["ok"], true, "{deleted}");
    assert_eq!(fs::read(&copy).expect("copy"), b"bytes of plan.txt");
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn a_granted_secret_value_in_a_file_name_is_kept_as_a_placeholder_in_all_five_places() {
    let mut fixture = fixture().await;
    save(&mut fixture.client, "API_KEY", FIRST_VALUE).await;
    let worker_id = fixture.worker_id.clone();
    grant(&mut fixture.client, "API_KEY", &worker_id).await;
    let card = fixture.card_of_worker("Task").await;
    let file_name = format!("key-{FIRST_VALUE}.txt");
    fixture.write_work_file(&file_name, b"the file");
    let cleaned = format!("key-{PLACEHOLDER}.txt");

    let added = call(
        &fixture.worker,
        "board.attachment.add",
        &add_fields(&card, &file_name),
    )
    .await;

    assert_eq!(added["ok"], true, "{added}");
    assert_eq!(added["result"]["attachment"]["name"], cleaned);
    let attachment_id = added["result"]["attachment"]["id"]
        .as_str()
        .expect("id")
        .to_owned();
    let listed = fixture.attachments_by(&fixture.worker, &card).await;
    assert_eq!(listed[0]["name"], cleaned);
    let copied = call(
        &fixture.worker,
        "board.attachment.get",
        &get_fields(&attachment_id),
    )
    .await;
    assert_eq!(copied["ok"], true, "{copied}");
    let copy = PathBuf::from(copied["result"]["path"].as_str().expect("path"));
    assert_eq!(
        copy.file_name().expect("name").to_str().expect("utf-8"),
        format!("{attachment_id}-{cleaned}")
    );
    assert_eq!(fs::read(&copy).expect("copy"), b"the file");
    let page = fixture.page_of(&card["id"]).await;
    assert_eq!(page["attachments"][0]["name"], cleaned);
    let value_of = |kind: &str| {
        page["activity"]
            .as_array()
            .expect("activity")
            .iter()
            .find(|entry| entry["kind"] == kind)
            .map(|entry| entry["new_value"].clone())
    };
    assert_eq!(value_of("attachment_added"), Some(json!(cleaned)));
    assert_eq!(
        value_of("attachment_copied"),
        Some(json!(format!("{attachment_id}-{cleaned}")))
    );
    let stored = data_folder_bytes(&data_folder(&fixture.office));
    assert!(!contains(&stored, FIRST_VALUE));
    let actions = actions_of(&mut fixture.client, &worker_id).await;
    assert!(!contains(
        actions
            .iter()
            .map(Value::to_string)
            .collect::<String>()
            .as_bytes(),
        FIRST_VALUE
    ));
    fixture.office.serving.stop().await;
}

/// A file that stands for one of the private files (0080/FR-001).
const STAND_IN: &str = "private/stand-in.txt";

/// A started agent `name` that works in `folder` and holds its own card.
async fn assignee_in(fixture: &mut Fixture, name: &str, folder: &Path) -> (String, Caller, Value) {
    fixture
        .office
        .clis
        .add(name, &session_body(fixture.office.records_path(), name));
    let created = fixture
        .client
        .ask(
            "agent.create",
            json!({"name": name, "command": name, "working_folder": folder}),
        )
        .await;
    assert_eq!(created["ok"], true, "{created}");
    let id = created["result"]["id"].as_str().expect("id").to_owned();
    fixture.client.start(&id).await;
    let caller = caller_of(fixture.office.records_path(), name).await;
    let card = fixture
        .client
        .ask(
            "board.create",
            json!({"title": name, "note": "a note", "status": "todo",
                   "request_key": name, "assignee_id": id}),
        )
        .await;
    assert_eq!(card["ok"], true, "{card}");
    (id, caller, card["result"]["card"].clone())
}

#[tokio::test]
async fn attachments_never_read_the_data_folder_of_the_office() {
    let mut fixture = fixture().await;
    let data = fs::canonicalize(&fixture.office.serving.office.config.data_folder).expect("data");
    let above = data.parent().expect("parent").to_path_buf();
    fs::write(data.join(STAND_IN), b"stand-in").expect("stand-in");
    symlink(data.join(STAND_IN), above.join("link.txt")).expect("link");
    symlink(data.join("private"), above.join("folder-link")).expect("link");
    let (id, caller, card) = assignee_in(&mut fixture, "Home", &above).await;
    let inside = data.strip_prefix(&above).expect("below");
    let paths = [
        inside.join(STAND_IN).display().to_string(),
        data.join(STAND_IN).display().to_string(),
        "link.txt".to_owned(),
        "folder-link/stand-in.txt".to_owned(),
        inside
            .join("private/no-such-file.txt")
            .display()
            .to_string(),
    ];

    let mut reasons = BTreeSet::new();
    for path in &paths {
        let answer = call(&caller, "board.attachment.add", &add_fields(&card, path)).await;
        reasons.insert(refusal_of(&answer).to_owned());
    }

    assert_eq!(reasons.len(), 1, "one reason for all: {reasons:?}");
    assert!(reasons.iter().all(|reason| reason.contains("data folder")));
    assert_eq!(fixture.refusals_of(&id).await.len(), paths.len());
    assert_eq!(fixture.attachments_by(&caller, &card).await.len(), 0);
    fixture.office.serving.stop().await;
}

#[tokio::test]
async fn attachments_never_write_the_data_folder_of_the_office() {
    let mut fixture = fixture().await;
    let data = fs::canonicalize(&fixture.office.serving.office.config.data_folder).expect("data");
    let (id, caller, card) = assignee_in(&mut fixture, "Inside", &data).await;
    let attachment_id = fixture.person_uploads(&card, "plan.txt").await;

    let answer = call(&caller, "board.attachment.get", &get_fields(&attachment_id)).await;

    assert!(refusal_of(&answer).contains("data folder"), "{answer}");
    assert_eq!(fixture.refusals_of(&id).await.len(), 1);
    assert!(!data.join(COPY_FOLDER).exists());
    fixture.office.serving.stop().await;
}

/// An agent `name` of the person, started, with its own card. `place` holds
/// the fields that say where it works. Answers its record too.
async fn agent_with_card(
    office: &Office,
    client: &mut Client,
    name: &str,
    place: Value,
) -> (Value, Caller, Value) {
    office
        .clis
        .add(name, &session_body(office.records_path(), name));
    let mut fields = place;
    fields["name"] = json!(name);
    fields["command"] = json!(name);
    let created = client.ask("agent.create", fields).await;
    assert_eq!(created["ok"], true, "{created}");
    let agent = created["result"].clone();
    let id = agent["id"].as_str().expect("id");
    client.start(id).await;
    let caller = caller_of(office.records_path(), name).await;
    let card = client
        .ask(
            "board.create",
            json!({"title": name, "note": "a note", "status": "todo",
                   "request_key": name, "assignee_id": id}),
        )
        .await;
    assert_eq!(card["ok"], true, "{card}");
    (agent, caller, card["result"]["card"].clone())
}

/// Adds `a.txt` of the folder and copies it back into `folder`.
async fn adds_and_copies(caller: &Caller, card: &Value, folder: &Path) {
    let added = call(caller, "board.attachment.add", &add_fields(card, "a.txt")).await;
    assert_eq!(added["ok"], true, "{added}");
    let attachment_id = added["result"]["attachment"]["id"].as_str().expect("id");
    let copied = call(caller, "board.attachment.get", &get_fields(attachment_id)).await;
    assert_eq!(copied["ok"], true, "{copied}");
    let copy = folder
        .join(COPY_FOLDER)
        .join(format!("{attachment_id}-a.txt"));
    assert!(copy.exists(), "{}", copy.display());
}

#[tokio::test]
async fn a_worktree_in_the_data_folder_still_serves_the_agents_that_work_in_it() {
    let repository = Repository::create();
    let office = Office::open_with(clis_with_git()).await;
    let mut client = office.client().await;
    let (lead, lead_caller, lead_card) = agent_with_card(
        &office,
        &mut client,
        "Own",
        json!({"working_folder": repository.path(), "own_worktree": true}),
    )
    .await;
    let worktree = PathBuf::from(lead["worktree"]["folder"].as_str().expect("folder"));
    // As a temp does that works in the worktree of its lead.
    let (_, guest_caller, guest_card) = agent_with_card(
        &office,
        &mut client,
        "Guest",
        json!({"working_folder": worktree}),
    )
    .await;

    adds_and_copies(&lead_caller, &lead_card, &worktree).await;
    adds_and_copies(&guest_caller, &guest_card, &worktree).await;
    office.serving.stop().await;
}

async fn project_in(client: &mut Client, folder: &Path) -> Value {
    let created = client
        .ask("project.create", json!({"name": "Site", "folder": folder}))
        .await;
    assert_eq!(created["ok"], true, "{created}");
    created["result"]["id"].clone()
}

async fn refusals_in_the_record(client: &mut Client, agent: &Value) -> usize {
    actions_of(client, agent["id"].as_str().expect("id"))
        .await
        .iter()
        .filter(|entry| entry["action"] == "refused")
        .count()
}

#[tokio::test]
async fn an_agent_in_its_project_folder_adds_and_copies_there_and_git_lists_nothing_new() {
    let repository = Repository::create();
    let folder = fs::canonicalize(repository.path()).expect("folder");
    let office = Office::open_with(clis_with_git()).await;
    let mut client = office.client().await;
    let project = project_in(&mut client, &folder).await;
    let (agent, caller, card) =
        agent_with_card(&office, &mut client, "Pia", json!({"project_id": project})).await;

    adds_and_copies(&caller, &card, &folder).await;

    assert_eq!(git(&folder, &["status", "--porcelain"]).trim(), "");
    let outside = tempfile::tempdir().expect("outside folder");
    fs::write(outside.path().join("o.txt"), b"outside").expect("file");
    symlink(outside.path().join("o.txt"), folder.join("link.txt")).expect("link");
    nix::unistd::mkfifo(&folder.join("pipe.txt"), nix::sys::stat::Mode::S_IRWXU).expect("pipe");
    let outside_path = outside.path().join("o.txt").display().to_string();
    for path in [outside_path.as_str(), "link.txt", "pipe.txt"] {
        let answer = call(&caller, "board.attachment.add", &add_fields(&card, path)).await;
        refusal_of(&answer);
    }
    assert_eq!(refusals_in_the_record(&mut client, &agent).await, 3);
    office.serving.stop().await;
}

#[tokio::test]
async fn a_running_agent_keeps_the_folder_of_its_session_until_its_next_start() {
    let folders = tempfile::tempdir().expect("folders");
    let root = fs::canonicalize(folders.path()).expect("root");
    let (old, new) = (root.join("old"), root.join("new"));
    for folder in [&old, &new] {
        fs::create_dir(folder).expect("folder");
        fs::write(folder.join("a.txt"), "a").expect("file");
    }
    let office = Office::open().await;
    let mut client = office.client().await;
    let project = project_in(&mut client, &old).await;
    let (agent, caller, card) =
        agent_with_card(&office, &mut client, "Pia", json!({"project_id": project})).await;
    let id = agent["id"].as_str().expect("id");
    let changed = client
        .ask(
            "project.set_folder",
            json!({"project_id": project, "folder": new, "expected_folder": old}),
        )
        .await;
    assert_eq!(changed["ok"], true, "{changed}");

    adds_and_copies(&caller, &card, &old).await;

    assert!(!new.join(COPY_FOLDER).exists());
    client.ask("agent.stop", json!({"agent_id": id})).await;
    client.wait_for_status(id, "stopped").await;
    fs::remove_file(office.records_path().join("Pia.env")).expect("old environment");
    client.start(id).await;
    let caller = caller_of(office.records_path(), "Pia").await;
    adds_and_copies(&caller, &card, &new).await;
    office.serving.stop().await;
}

#[tokio::test]
async fn a_project_folder_around_the_data_folder_opens_nothing_of_it() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let data = fs::canonicalize(&office.serving.office.config.data_folder).expect("data");
    let above = data.parent().expect("parent").to_path_buf();
    fs::write(data.join(STAND_IN), b"stand-in").expect("stand-in");
    symlink(data.join(STAND_IN), above.join("link.txt")).expect("link");
    let project = project_in(&mut client, &above).await;
    let (agent, caller, card) =
        agent_with_card(&office, &mut client, "Pia", json!({"project_id": project})).await;
    let missing = data.join("private/no-such-file.txt");
    let paths = [
        data.join(STAND_IN).display().to_string(),
        "link.txt".to_owned(),
        missing.display().to_string(),
    ];

    for path in &paths {
        let answer = call(&caller, "board.attachment.add", &add_fields(&card, path)).await;
        assert!(refusal_of(&answer).contains("data folder"), "{answer}");
    }

    let recorded = refusals_in_the_record(&mut client, &agent).await;
    assert_eq!(recorded, paths.len());
    office.serving.stop().await;
}

#[tokio::test]
async fn an_agent_with_no_folder_now_is_refused_with_the_reason() {
    let folder = tempfile::tempdir().expect("folder");
    fs::write(folder.path().join("a.txt"), "a").expect("file");
    let office = Office::open().await;
    let mut client = office.client().await;
    let project = project_in(&mut client, folder.path()).await;
    let (agent, caller, card) =
        agent_with_card(&office, &mut client, "Pia", json!({"project_id": project})).await;
    // No request leaves an agent without both, so the row is written here. The
    // store refuses such a row, so the answer names it as unreadable data.
    rusqlite::Connection::open(office.serving.office.config.database_path())
        .expect("database")
        .execute("UPDATE agent_agents SET project_id = NULL", [])
        .expect("update");

    let answer = call(&caller, "board.attachment.add", &add_fields(&card, "a.txt")).await;

    let (_, message) = error_text(&answer);
    assert!(message.contains("an agent needs a working f"), "{answer}");
    assert_eq!(refusals_in_the_record(&mut client, &agent).await, 1);
    office.serving.stop().await;
}
