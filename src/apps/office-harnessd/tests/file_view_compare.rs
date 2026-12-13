// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The comparison of an agent's branch with its base (0062) through a real
//! server, a user client, and real git repositories: the header, the list,
//! the diffs, the states, the agent connection, the action record, the
//! secret rule, the programs git must not start, and the timings.

mod support;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use agent_infrastructure::services::find_program;
use serde_json::{Value, json};
use support::fake_cli::FakeClis;
use support::git_repo::{commit_all, decoded, git};
use support::office_client::{Client, Office, error_text, wait_for};
use tempfile::TempDir;

/// The real server binary that the fake CLI runs as the helper.
const HELPER: &str = env!("CARGO_BIN_EXE_office-harnessd");
const BASE: &str = "main";
const SUBFOLDER: &str = "sub";
const TRIALS: usize = 20;
const REFERENCE_TRIALS: usize = 10;
const SECRET_FILES: usize = 10;
const SECRET_MARKER: &str = "SECRETVALUE";
const CHANGED_FOLDER_REFUSAL: &str =
    "this file has the name of a changed folder, so its diff is not shown alone";
const NOT_THE_WORKTREE: &str = "the folder is not the worktree that the office made for this agent";
const MAX_LISTED_FILES: usize = 1_000;
const COUNT_CAP: u64 = 10_000;
const FILES_IN_REPOSITORY: usize = 50_000;
const FILES_PER_FOLDER: usize = 1_000;
const COMPARE_LIMIT: Duration = Duration::from_secs(5);

/// An office whose login `PATH` finds the real git, a repository with
/// `a.txt` and `sub/b.txt` on `main`, and an agent with its own worktree
/// of it, started in `working_folder` below the repository.
struct Fixture {
    office: Office,
    client: Client,
    agent: String,
    worktree: PathBuf,
    folders: TempDir,
}

impl Fixture {
    async fn open() -> Self {
        Self::open_in("").await
    }

    /// The agent starts in `subfolder` of its worktree, so that is the root.
    async fn open_in(subfolder: &str) -> Self {
        Self::open_prepared(subfolder, |_| {}).await
    }

    /// Like `open_in`, with `prepare` run on the repository before the
    /// agent and its worktree are made.
    async fn open_prepared(subfolder: &str, prepare: impl FnOnce(&Path)) -> Self {
        let clis = FakeClis::new();
        let environment = std::env::vars().collect();
        let git_program =
            find_program("git", &environment, Path::new("/")).expect("git is installed");
        clis.add("git", &format!("exec '{}' \"$@\"", git_program.display()));
        clis.add("claude", "sleep 60");
        let office = Office::open_with(clis).await;
        let mut client = office.client().await;
        let folders = tempfile::tempdir().expect("folders");
        let repository = folders.path().join("repo");
        fs::create_dir_all(repository.join(SUBFOLDER)).expect("repository");
        git(&repository, &["init", "--quiet", "--initial-branch=main"]);
        fs::write(repository.join("a.txt"), "one\n").expect("file");
        fs::write(repository.join("sub/b.txt"), "b\n").expect("file");
        commit_all(&repository, "first");
        prepare(&repository);
        let created = client
            .ask(
                "agent.create",
                json!({
                    "name": "Ana",
                    "command": "claude",
                    "working_folder": repository.join(subfolder),
                    "own_worktree": true,
                }),
            )
            .await;
        assert_eq!(created["ok"], true, "{created}");
        let result = &created["result"];
        let agent = result["id"].as_str().expect("id").to_owned();
        let worktree = PathBuf::from(result["worktree"]["folder"].as_str().expect("worktree"));
        Self {
            office,
            client,
            agent,
            worktree,
            folders,
        }
    }

    fn repository(&self) -> PathBuf {
        self.folders.path().join("repo")
    }

    /// Writes `files` in `folder` and commits all changes there.
    fn commit_in(folder: &Path, files: &[(&str, &str)], message: &str) {
        for (path, content) in files {
            let file = folder.join(path);
            fs::create_dir_all(file.parent().expect("parent")).expect("folders");
            fs::write(file, content).expect("file");
        }
        git(folder, &["add", "--all"]);
        git(
            folder,
            &["commit", "--quiet", "--allow-empty", "-m", message],
        );
    }

    fn agent_commit(&self, files: &[(&str, &str)], message: &str) {
        Self::commit_in(&self.worktree, files, message);
    }

    fn base_commit(&self, files: &[(&str, &str)], message: &str) {
        Self::commit_in(&self.repository(), files, message);
    }

    async fn ask(&mut self, kind: &str, fields: Value) -> Value {
        let mut body = fields;
        body["agent_id"] = json!(self.agent);
        self.client.ask(&format!("agent.files.{kind}"), body).await
    }

    async fn compare(&mut self) -> Value {
        let answer = self.ask("compare", json!({})).await;
        assert_eq!(answer["ok"], true, "{answer}");
        answer["result"].clone()
    }

    async fn diff(&mut self, path: &str, reveal: bool) -> Value {
        self.ask("compare_diff", json!({"path": path, "reveal": reveal}))
            .await
    }

    async fn diff_result(&mut self, path: &str, reveal: bool) -> Value {
        let answer = self.diff(path, reveal).await;
        assert_eq!(answer["ok"], true, "{answer}");
        answer["result"].clone()
    }

    /// The reason of a failed comparison.
    async fn compare_failure(&mut self) -> String {
        let answer = self.ask("compare", json!({})).await;
        assert_eq!(answer["ok"], false, "{answer}");
        assert_eq!(error_text(&answer).0, "internal", "{answer}");
        error_text(&answer).1.to_owned()
    }
}

fn paths(result: &Value) -> Vec<String> {
    result["files"]
        .as_array()
        .expect("files")
        .iter()
        .map(|file| file["path"].as_str().expect("path").to_owned())
        .collect()
}

fn counts(result: &Value) -> (u64, u64) {
    (
        result["ahead"].as_u64().expect("ahead"),
        result["behind"].as_u64().expect("behind"),
    )
}

fn text_of(result: &Value) -> String {
    String::from_utf8(decoded(&result["content_base64"])).expect("utf-8")
}

#[tokio::test]
async fn a_branch_ahead_and_behind_lists_its_files_inside_the_root_with_their_diffs() {
    let mut fixture = Fixture::open_in(SUBFOLDER).await;
    fixture.agent_commit(&[("sub/c.txt", "c\n"), ("sub/d.txt", "d\n")], "one");
    fixture.agent_commit(&[("sub/e.txt", "e\n"), ("outside.txt", "o\n")], "two");
    fixture.agent_commit(&[("sub/b.txt", "b\nmore\n")], "three");
    fixture.base_commit(&[("sub/main-1.txt", "m\n")], "main one");
    fixture.base_commit(&[("sub/main-2.txt", "m\n")], "main two");
    fs::write(fixture.worktree.join("sub/uncommitted.txt"), "u\n").expect("file");

    let result = fixture.compare().await;

    assert_eq!(result["state"], "compared");
    assert_eq!(paths(&result), ["b.txt", "c.txt", "d.txt", "e.txt"]);
    assert_eq!(counts(&result), (3, 2));
    assert_eq!(result["base"], BASE);
    assert_eq!(result["tip_is_agent_branch"], true);
    assert_eq!(result["merge_base_ambiguous"], false);
    for path in ["c.txt", "d.txt", "e.txt"] {
        let diff = fixture.diff_result(path, false).await;
        assert_eq!(diff["state"], "diff", "{path}");
    }
    let changed = fixture.diff_result("b.txt", false).await;
    assert_eq!(text_of(&changed), "@@ -1 +1,2 @@\n b\n+more\n");
}

#[tokio::test]
async fn a_tip_at_the_base_has_nothing_until_the_agent_commits() {
    let mut fixture = Fixture::open().await;

    for _ in 0..TRIALS {
        let result = fixture.compare().await;
        assert_eq!(paths(&result), Vec::<String>::new());
        assert_eq!(counts(&result), (0, 0));
    }
    fixture.agent_commit(&[("new.txt", "n\n")], "new");

    let result = fixture.compare().await;
    assert_eq!(paths(&result), ["new.txt"]);
    assert_eq!(counts(&result), (1, 0));
}

#[tokio::test]
async fn each_cause_of_no_comparison_is_named() {
    let mut fixture = Fixture::open().await;
    let repository = fixture.repository();
    git(&repository, &["branch", "-m", BASE, "trunk"]);
    assert_eq!(fixture.compare().await["state"], "base_missing");

    git(&repository, &["checkout", "--quiet", "--detach"]);
    git(&repository, &["branch", "--quiet", "-D", "trunk"]);
    let missing = fixture.compare().await;
    assert_eq!(
        missing,
        json!({"state": "base_missing", "base": BASE, "base_kind": "branch", "read_at": missing["read_at"]})
    );

    git(&repository, &["checkout", "--quiet", "--orphan", BASE]);
    commit_all(&repository, "unrelated");
    assert_eq!(fixture.compare().await["state"], "no_shared_history");

    git(
        &fixture.worktree,
        &["checkout", "--quiet", "--orphan", "fresh"],
    );
    let no_commit = fixture.compare().await;
    assert_eq!(
        no_commit,
        json!({"state": "no_commit", "read_at": no_commit["read_at"]})
    );
}

#[tokio::test]
async fn a_missing_base_commit_is_named() {
    let mut fixture = Fixture::open_prepared("", |repository| {
        let tree = git(repository, &["rev-parse", "HEAD^{tree}"]);
        let detached = git(
            repository,
            &["commit-tree", tree.trim(), "-p", "HEAD", "-m", "detached"],
        );
        git(
            repository,
            &["checkout", "--quiet", "--detach", detached.trim()],
        );
    })
    .await;
    let repository = fixture.repository();
    let base = git(&repository, &["rev-parse", "HEAD"]).trim().to_owned();
    git(&repository, &["checkout", "--quiet", BASE]);
    git(&fixture.worktree, &["reset", "--quiet", "--hard", BASE]);
    let (folder, file) = base.split_at(2);
    fs::remove_file(repository.join(".git/objects").join(folder).join(file))
        .expect("the base commit removed");

    let missing = fixture.compare().await;

    assert_eq!(
        missing,
        json!({"state": "base_missing", "base": base, "base_kind": "commit", "read_at": missing["read_at"]})
    );
}

#[tokio::test]
async fn a_history_cut_before_the_merge_base_has_no_shared_history() {
    let mut fixture = Fixture::open().await;
    fixture.agent_commit(&[("new.txt", "n\n")], "new");
    fixture.base_commit(&[("main.txt", "m\n")], "main");
    let tips = [
        git(&fixture.worktree, &["rev-parse", "HEAD"]),
        git(&fixture.repository(), &["rev-parse", BASE]),
    ];
    fs::write(fixture.repository().join(".git/shallow"), tips.concat()).expect("shallow");

    let result = fixture.compare().await;

    assert_eq!(result["state"], "no_shared_history", "{result}");
}

#[tokio::test]
async fn two_merge_bases_name_one_and_say_more_exist() {
    let mut fixture = Fixture::open().await;
    fixture.agent_commit(&[("agent.txt", "a\n")], "agent");
    fixture.base_commit(&[("main.txt", "m\n")], "main");
    let agent_side = git(&fixture.worktree, &["rev-parse", "HEAD"]);
    let base_side = git(&fixture.repository(), &["rev-parse", BASE]);
    git(
        &fixture.repository(),
        &["merge", "--quiet", "--no-edit", agent_side.trim()],
    );
    git(
        &fixture.worktree,
        &["merge", "--quiet", "--no-edit", base_side.trim()],
    );

    let result = fixture.compare().await;

    assert_eq!(result["state"], "compared", "{result}");
    assert_eq!(result["merge_base_ambiguous"], true);
    let merge_base = result["merge_base"].as_str().expect("merge base");
    assert!([agent_side.trim(), base_side.trim()].contains(&merge_base));
}

#[tokio::test]
async fn a_base_branch_named_like_an_option_runs_and_writes_no_file() {
    const OPTION_LIKE_BASE: &str = "--output=x";
    let mut fixture = Fixture::open_prepared("", |repository| {
        let branch = format!("refs/heads/{OPTION_LIKE_BASE}");
        git(repository, &["update-ref", &branch, "HEAD"]);
        git(repository, &["symbolic-ref", "HEAD", &branch]);
    })
    .await;
    fixture.agent_commit(&[("new.txt", "n\n")], "new");

    let result = fixture.compare().await;
    fixture.diff_result("new.txt", false).await;

    assert_eq!(result["base"], OPTION_LIKE_BASE, "{result}");
    assert_eq!(paths(&result), ["new.txt"]);
    for folder in [fixture.worktree.clone(), fixture.repository()] {
        assert!(!folder.join("x").exists(), "{}", folder.display());
    }
}

#[tokio::test]
async fn a_checkout_that_is_not_the_recorded_worktree_is_refused() {
    let mut fixture = Fixture::open_in(SUBFOLDER).await;
    let nested = fixture.worktree.join(SUBFOLDER);
    git(&nested, &["init", "--quiet"]);
    assert_eq!(fixture.compare_failure().await, NOT_THE_WORKTREE);
    fs::remove_dir_all(nested.join(".git")).expect("nested repository removed");

    let other = fixture.folders.path().join("other");
    fs::create_dir_all(&other).expect("other");
    git(&other, &["init", "--quiet"]);
    let link = format!("gitdir: {}\n", other.join(".git").display());
    fs::write(fixture.worktree.join(".git"), link).expect("link");
    assert_eq!(fixture.compare_failure().await, NOT_THE_WORKTREE);
}

#[tokio::test]
async fn a_tag_or_a_remote_branch_with_the_base_name_loses_to_the_local_branch() {
    let mut fixture = Fixture::open().await;
    fixture.agent_commit(&[("new.txt", "n\n")], "new");
    let agent_tip = git(&fixture.worktree, &["rev-parse", "HEAD"]);
    let repository = fixture.repository();
    git(&repository, &["tag", BASE, agent_tip.trim()]);
    git(
        &repository,
        &["update-ref", "refs/remotes/origin/main", agent_tip.trim()],
    );

    for _ in 0..REFERENCE_TRIALS {
        assert_eq!(counts(&fixture.compare().await), (1, 0));
    }
}

#[tokio::test]
async fn the_agent_connection_refuses_both_requests() {
    let office_folder = TempDir::new().expect("folder");
    let records = office_folder.path().display().to_string();
    let clis = FakeClis::new();
    clis.add(
        "claude",
        &format!(
            "for kind in compare compare_diff; do\n\
             {HELPER} agent-call agent.files.$kind '{{}}' > {records}/$kind.part 2>&1\n\
             mv {records}/$kind.part {records}/$kind\ndone\nsleep 30\n"
        ),
    );
    let office = Office::open_with(clis).await;
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "claude", None).await;
    client.start(&agent).await;

    for kind in ["compare", "compare_diff"] {
        let out = wait_for("the helper's answer", || {
            fs::read_to_string(office_folder.path().join(kind))
                .ok()
                .filter(|text| !text.is_empty())
        })
        .await;
        let answer: Value = serde_json::from_str(out.trim()).expect("json");
        assert_eq!(answer["error"]["code"], "refused", "{kind}: {answer}");
    }
}

/// The messages that reach `client` before the answer of one more request.
async fn events_before_an_answer(client: &mut Client) -> Vec<Value> {
    let id = client.send("agent.list", json!({})).await;
    let mut events = Vec::new();
    loop {
        let message = client.wire.receive_json().await;
        if message["id"] == id {
            return events;
        }
        events.push(message);
    }
}

#[tokio::test]
async fn comparing_changes_no_status_publishes_no_event_and_records_no_action() {
    let mut fixture = Fixture::open().await;
    fixture.agent_commit(&[("new.txt", "n\n"), (".env", "TOKEN=1\n")], "new");
    let mut observer = fixture.office.client().await;
    let actions = json!({"agent_id": fixture.agent});
    let before = fixture.client.ask("agent.actions", actions.clone()).await;
    let listed_before = fixture.client.ask("agent.list", json!({})).await;
    let agent = fixture.agent.clone();
    let sessions_before = fixture.client.sessions(&agent).await;

    fixture.compare().await;
    fixture.diff_result("new.txt", false).await;
    fixture.diff_result(".env", true).await;
    fixture.diff("../x", false).await;

    let after = fixture.client.ask("agent.actions", actions).await;
    let listed_after = fixture.client.ask("agent.list", json!({})).await;
    let sessions_after = fixture.client.sessions(&agent).await;
    let events = events_before_an_answer(&mut observer).await;
    assert_eq!(after["result"], before["result"]);
    assert_eq!(listed_after["result"], listed_before["result"]);
    assert_eq!(sessions_after, sessions_before);
    assert!(events.is_empty(), "{events:?}");
}

fn secret_content(index: usize) -> String {
    format!("TOKEN={SECRET_MARKER}-{index}\nSECOND=2\nTHIRD=3\n")
}

#[tokio::test]
async fn secret_looking_files_send_nothing_until_a_reveal() {
    let mut fixture = Fixture::open().await;
    let renamed: Vec<(String, String)> = (0..SECRET_FILES / 2)
        .map(|index| (format!("conf/{index}/.env"), secret_content(index)))
        .collect();
    let plain_renames: Vec<(&str, &str)> = renamed
        .iter()
        .map(|(path, content)| (path.as_str(), content.as_str()))
        .collect();
    fixture.base_commit(&plain_renames, "secrets");
    git(&fixture.worktree, &["merge", "--quiet", "--ff-only", BASE]);
    for (index, (path, _)) in renamed.iter().enumerate() {
        git(
            &fixture.worktree,
            &["mv", path, &format!("notes-{index}.txt")],
        );
    }
    let added: Vec<(String, String)> = (SECRET_FILES / 2..SECRET_FILES)
        .map(|index| (format!("keys/id_rsa_{index}"), secret_content(index)))
        .collect();
    let added_files: Vec<(&str, &str)> = added
        .iter()
        .map(|(path, content)| (path.as_str(), content.as_str()))
        .collect();
    fixture.agent_commit(&added_files, "rename and add");

    let result = fixture.compare().await;
    let secrets: Vec<String> = result["files"]
        .as_array()
        .expect("files")
        .iter()
        .filter(|file| file["secret"] == true)
        .map(|file| file["path"].as_str().expect("path").to_owned())
        .collect();
    assert_eq!(secrets.len(), SECRET_FILES, "{result}");
    for path in &secrets {
        let hidden = fixture.diff_result(path, false).await;
        assert_eq!(hidden["state"], "secret", "{path}");
        assert_eq!(hidden["content_base64"], Value::Null);
        assert!(!hidden.to_string().contains(SECRET_MARKER));
    }
    let added_secret = &added[0].0;
    let shown = fixture.diff_result(added_secret, true).await;
    assert!(text_of(&shown).contains(SECRET_MARKER));
}

#[tokio::test]
async fn a_file_with_the_name_of_a_changed_folder_is_refused_for_any_reveal() {
    let mut fixture = Fixture::open().await;
    fixture.base_commit(
        &[("foo", "file\n"), ("cfg/.env", "TOKEN=SECRETVALUE\n")],
        "names",
    );
    git(&fixture.worktree, &["merge", "--quiet", "--ff-only", BASE]);
    git(&fixture.worktree, &["rm", "--quiet", "foo", "cfg/.env"]);
    git(&fixture.worktree, &["mv", "a.txt", "cfg"]);
    fixture.agent_commit(&[("foo/.env", "TOKEN=SECRETVALUE\n")], "swap");

    for path in ["foo", "cfg"] {
        for reveal in [false, true] {
            let answer = fixture.diff(path, reveal).await;
            assert_eq!(
                error_text(&answer),
                ("internal", CHANGED_FOLDER_REFUSAL),
                "{path} {reveal}"
            );
            assert!(!answer.to_string().contains(SECRET_MARKER));
        }
    }
}

/// Every path below `folder` with its bytes and modification time.
fn snapshot(folder: &Path) -> BTreeMap<PathBuf, (Option<Vec<u8>>, SystemTime)> {
    let mut entries = BTreeMap::new();
    let mut pending = vec![folder.to_path_buf()];
    while let Some(current) = pending.pop() {
        for entry in fs::read_dir(&current).expect("folder") {
            let path = entry.expect("entry").path();
            let metadata = fs::symlink_metadata(&path).expect("metadata");
            let bytes = metadata.is_file().then(|| fs::read(&path).expect("bytes"));
            if metadata.is_dir() {
                pending.push(path.clone());
            }
            entries.insert(path, (bytes, metadata.modified().expect("time")));
        }
    }
    entries
}

/// A program that writes a marker file named `name` into `markers`.
fn marker_program(folder: &Path, markers: &Path, name: &str, body: &str) -> String {
    let program = folder.join(name);
    fs::write(
        &program,
        format!("#!/bin/sh\ntouch '{}/{name}'\n{body}\n", markers.display()),
    )
    .expect("program");
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("runnable");
    program.display().to_string()
}

fn found_markers(markers: &Path) -> Vec<String> {
    let mut found: Vec<String> = fs::read_dir(markers)
        .expect("markers")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    found.sort();
    found
}

#[tokio::test]
async fn a_whole_session_runs_no_program_connects_nowhere_and_writes_nothing() {
    let mut fixture = Fixture::open().await;
    let scripts = fixture.folders.path().join("scripts");
    let markers = fixture.folders.path().join("markers");
    fs::create_dir_all(&scripts).expect("scripts");
    fs::create_dir_all(&markers).expect("markers");
    let module = fixture.worktree.join("module");
    fs::create_dir_all(&module).expect("module");
    git(&module, &["init", "--quiet", "--initial-branch=main"]);
    git(
        &module,
        &["commit", "--quiet", "--allow-empty", "-m", "one"],
    );
    fixture.agent_commit(
        &[
            (".gitattributes", "*.dat diff=conv\n*.cfg filter=mark\n"),
            ("conv.dat", "data\n"),
            ("filtered.cfg", "setting\n"),
            ("a.txt", "two\n"),
        ],
        "files",
    );
    git(
        &module,
        &["commit", "--quiet", "--allow-empty", "-m", "two"],
    );
    git(&fixture.worktree, &["add", "module"]);
    git(&fixture.worktree, &["commit", "--quiet", "-m", "module"]);
    let repository = fixture.repository();
    // Only the external diff, textconv, diff driver and submodule markers
    // can fire from a command the comparison runs today. The fsmonitor,
    // hook, signature, filter and upload-pack markers are guards: they keep
    // the session honest if a later change adds a command that reads the
    // work tree, writes a ref, checks a signature or contacts a remote.
    let program = |name: &str, body: &str| marker_program(&scripts, &markers, name, body);
    let configure = |key: &str, value: &str| {
        git(&repository, &["config", key, value]);
    };
    configure("diff.external", &program("external", "exit 0"));
    configure("diff.conv.textconv", &program("textconv", "cat \"$1\""));
    configure("diff.conv.command", &program("driver", "exit 0"));
    configure("filter.mark.clean", &program("clean", "cat"));
    configure("filter.mark.smudge", &program("smudge", "cat"));
    configure("filter.mark.required", "true");
    configure("core.fsmonitor", &program("fsmonitor", "exit 0"));
    configure("gpg.program", &program("signature", "exit 1"));
    configure("log.showSignature", "true");
    configure("diff.submodule", "diff");
    configure("remote.origin.url", "file:///nowhere");
    configure("remote.origin.uploadpack", &program("upload", "exit 1"));
    git(
        &module,
        &[
            "config",
            "diff.external",
            &program("module-external", "exit 0"),
        ],
    );
    let hooks = fixture.folders.path().join("hooks");
    fs::create_dir_all(&hooks).expect("hooks");
    for hook in [
        "post-index-change",
        "reference-transaction",
        "post-checkout",
        "pre-auto-gc",
    ] {
        let hook_program = program(&format!("hook-{hook}"), "exit 0");
        fs::copy(&hook_program, hooks.join(hook)).expect("hook");
    }
    configure("core.hooksPath", &hooks.display().to_string());
    let before_worktree = snapshot(&fixture.worktree);
    let before_repository = snapshot(&repository);

    let result = fixture.compare().await;
    for path in paths(&result) {
        let diff = fixture.diff_result(&path, true).await;
        assert_ne!(diff["state"], "none", "{path}");
    }
    fixture.compare().await;

    assert_eq!(
        found_markers(&markers),
        Vec::<String>::new(),
        "a program ran"
    );
    assert!(
        snapshot(&fixture.worktree) == before_worktree,
        "the worktree changed"
    );
    assert!(
        snapshot(&repository) == before_repository,
        "the git data changed"
    );
}

#[tokio::test]
async fn a_partial_copy_that_lacks_an_object_answers_the_error_and_fetches_nothing() {
    let mut fixture = Fixture::open().await;
    let source = fixture.folders.path().join("source");
    fs::create_dir_all(&source).expect("source");
    git(&source, &["init", "--quiet", "--initial-branch=main"]);
    git(&source, &["config", "uploadpack.allowFilter", "true"]);
    git(
        &source,
        &["config", "receive.denyCurrentBranch", "updateInstead"],
    );
    let repository = fixture.repository();
    git(
        &repository,
        &[
            "remote",
            "add",
            "origin",
            &format!("file://{}", source.display()),
        ],
    );
    git(
        &repository,
        &[
            "-c",
            "protocol.file.allow=always",
            "push",
            "--quiet",
            "origin",
            "main",
        ],
    );
    Fixture::commit_in(&source, &[("late.txt", "late content\n")], "late");
    git(
        &repository,
        &[
            "-c",
            "protocol.file.allow=always",
            "fetch",
            "--quiet",
            "--filter=blob:none",
            "origin",
        ],
    );
    let late = git(&repository, &["rev-parse", "origin/main"]);
    git(
        &fixture.worktree,
        &["reset", "--quiet", "--soft", late.trim()],
    );
    let blob = git(&repository, &["rev-parse", "origin/main:late.txt"]);
    let markers = fixture.folders.path().join("markers");
    fs::create_dir_all(&markers).expect("markers");
    let upload = marker_program(fixture.folders.path(), &markers, "upload", "exit 1");
    git(
        &repository,
        &["config", "remote.origin.uploadpack", &upload],
    );
    git(&repository, &["config", "remote.origin.promisor", "true"]);

    let listed = fixture.compare().await;
    assert_eq!(paths(&listed), ["late.txt"]);
    let answer = fixture.diff("late.txt", false).await;

    assert_eq!(error_text(&answer).0, "internal", "{answer}");
    let reason = error_text(&answer).1;
    assert!(reason.contains(blob.trim()), "{reason}");
    assert!(
        std::process::Command::new("git")
            .args([
                "-C",
                &repository.display().to_string(),
                "cat-file",
                "-e",
                blob.trim()
            ])
            .env_clear()
            .env("PATH", std::env::var_os("PATH").expect("a PATH"))
            .env("GIT_NO_LAZY_FETCH", "1")
            .status()
            .is_ok_and(|status| !status.success()),
        "the object was fetched"
    );
    assert_eq!(found_markers(&markers), Vec::<String>::new(), "a fetch ran");
}

#[tokio::test]
async fn more_than_a_thousand_files_are_cut_and_counted() {
    let mut fixture = Fixture::open().await;
    let files: Vec<(String, &str)> = (0..=MAX_LISTED_FILES)
        .map(|index| (format!("many/{index:04}.txt"), "x\n"))
        .collect();
    let borrowed: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, content)| (path.as_str(), *content))
        .collect();
    fixture.agent_commit(&borrowed, "many");

    let result = fixture.compare().await;

    assert_eq!(paths(&result).len(), MAX_LISTED_FILES);
    assert_eq!(result["more"], 1);
}

/// Adds `count` empty commits to `branch` of `folder`, after its tip.
fn empty_commits(folder: &Path, branch: &str, count: usize) {
    let tip = git(folder, &["rev-parse", branch]);
    let time: usize = git(folder, &["show", "-s", "--format=%ct", branch])
        .trim()
        .parse()
        .expect("a commit time");
    let mut script = String::new();
    for index in 0..count {
        let parent = if index == 0 {
            format!("from {}\n", tip.trim())
        } else {
            String::new()
        };
        write!(
            script,
            "commit refs/heads/{branch}\ncommitter T <t@e.com> {} +0000\ndata 1\nx\n{parent}\n",
            time + 1 + index,
        )
        .expect("a string takes text");
    }
    let input = folder.join("..").join("fast-import.txt");
    fs::write(&input, script).expect("script");
    let mut child = std::process::Command::new("git")
        .args([
            "-C",
            &folder.display().to_string(),
            "fast-import",
            "--quiet",
        ])
        .env_clear()
        .env("PATH", std::env::var_os("PATH").expect("a PATH"))
        .stdin(fs::File::open(&input).expect("input"))
        .spawn()
        .expect("fast-import");
    assert!(child.wait().expect("fast-import ends").success());
}

#[tokio::test]
async fn a_large_repository_far_behind_answers_in_time() {
    let mut fixture = Fixture::open().await;
    let repository = fixture.repository();
    let worktree = fixture.worktree.clone();
    for folder in 0..FILES_IN_REPOSITORY / FILES_PER_FOLDER {
        let path = repository.join(format!("d{folder:02}"));
        fs::create_dir_all(&path).expect("folder");
        for file in 0..FILES_PER_FOLDER {
            fs::write(
                path.join(format!("f{file:04}.txt")),
                format!("{folder} {file}\n"),
            )
            .expect("file");
        }
    }
    commit_all(&repository, "many files");
    git(&worktree, &["merge", "--quiet", "--ff-only", BASE]);
    for file in 0..FILES_PER_FOLDER {
        fs::write(worktree.join(format!("d00/f{file:04}.txt")), "changed\n").expect("file");
    }
    commit_all(&worktree, "changes");
    empty_commits(
        &repository,
        BASE,
        usize::try_from(COUNT_CAP).expect("count") + 1,
    );

    let started = Instant::now();
    let result = fixture.compare().await;
    let compare_time = started.elapsed();

    assert_eq!(result["state"], "compared");
    assert_eq!(result["behind"], COUNT_CAP);
    assert_eq!(result["behind_more"], true);
    assert_eq!(paths(&result).len(), MAX_LISTED_FILES);
    assert!(
        compare_time < COMPARE_LIMIT,
        "compare took {compare_time:?}"
    );
}
