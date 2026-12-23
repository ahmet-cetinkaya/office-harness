// SPDX-License-Identifier: AGPL-3.0-or-later

//! The programs that the office itself starts for an agent are hidden from
//! the private files as the agent's session is (0080/FR-010). Each stand-in
//! writes down whether it can read the token of this test's own office.

#![cfg(target_os = "linux")]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

mod support;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};

use agent_infrastructure::services::find_program;
use office_harnessd::bridges::{NotHiddenReason, Protection};
use office_harnessd::confine::cause::Cause;
use serde_json::json;
use support::office_client::{Client, Office, wait_for};

const HIDDEN: &str = "hidden";

/// A shell line that appends `<who> read|hidden` to the record.
fn report(who: &str, token: &Path, records: &Path) -> String {
    format!(
        "if cat '{}' >/dev/null 2>&1; then seen=read; else seen=hidden; fi; echo \"{who} $seen\" >> '{}'",
        token.display(),
        records.display()
    )
}

fn real_git() -> PathBuf {
    let environment = env::vars().collect();
    find_program("git", &environment, Path::new("/")).expect("git is installed")
}

fn git(folder: &Path, arguments: &[&str]) {
    let status = Command::new(real_git())
        .args(["-c", "commit.gpgsign=false", "-c", "user.name=Test"])
        .args(["-c", "user.email=test@example.com", "-C"])
        .arg(folder)
        .args(arguments)
        .status()
        .expect("git");
    assert!(status.success(), "git {arguments:?}");
}

/// A repository whose text files pass through a filter that reports.
fn repository_with_a_filter(folder: &Path, filter: &str) {
    git(folder, &["init", "--quiet", "--initial-branch=main"]);
    fs::write(folder.join(".gitattributes"), "*.txt filter=probe\n").expect("attributes");
    fs::write(folder.join("a.txt"), "a\n").expect("file");
    git(folder, &["add", "--all"]);
    git(folder, &["commit", "--quiet", "-m", "first"]);
    git(folder, &["config", "filter.probe.smudge", filter]);
}

/// What each program that reports saw of the token.
fn seen(records: &Path) -> Vec<(String, String)> {
    fs::read_to_string(records)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| line.rsplit_once(' '))
        .map(|(who, seen)| (who.to_owned(), seen.to_owned()))
        .collect()
}

fn assert_each_ran_hidden(records: &Path, programs: &[&str]) {
    let seen = seen(records);
    for program in programs {
        let runs: Vec<_> = seen.iter().filter(|(who, _)| who == program).collect();
        assert!(!runs.is_empty(), "{program} did not run: {seen:?}");
        assert!(
            runs.iter().all(|(_, seen)| seen == HIDDEN),
            "{program} ran outside the hiding: {seen:?}"
        );
    }
}

async fn create(client: &mut Client, fields: serde_json::Value) -> String {
    let answer = client.ask("agent.create", fields).await;
    assert_eq!(answer["ok"], true, "{answer}");
    answer["result"]["id"].as_str().expect("id").to_owned()
}

#[tokio::test]
async fn git_and_the_filter_of_a_new_worktree_run_hidden() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let office = Office::open().await;
    let token = office
        .serving
        .office
        .config
        .data_folder
        .join("private/token");
    let records = office.records_path().join("seen");
    office.clis.add_raw(
        "git",
        &format!(
            "{}\nexec '{}' \"$@\"",
            report("git", &token, &records),
            real_git().display()
        ),
    );
    office.clis.add("waiting-cli", "sleep 30");
    let repository = tempfile::tempdir().expect("repository");
    repository_with_a_filter(
        repository.path(),
        &format!("{}; cat", report("filter", &token, &records)),
    );

    let mut client = office.client().await;
    create(
        &mut client,
        json!({
            "name": "Ana",
            "command": "waiting-cli",
            "working_folder": repository.path(),
            "own_worktree": true,
        }),
    )
    .await;

    assert_each_ran_hidden(&records, &["git", "filter"]);
}

#[tokio::test]
async fn the_version_and_sign_in_checks_of_a_start_run_hidden() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let office = Office::open().await;
    let token = office
        .serving
        .office
        .config
        .data_folder
        .join("private/token");
    let records = office.records_path().join("seen");
    office.clis.add_raw(
        "claude",
        &format!(
            "case \"$1 $2\" in\n'--version ') {}; echo '99.0.0 (Claude Code)';;\n'auth status') {};;\n*) sleep 30;;\nesac",
            report("version", &token, &records),
            report("sign-in", &token, &records),
        ),
    );

    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "claude", None).await;
    client.start(&agent).await;

    assert_each_ran_hidden(&records, &["version", "sign-in"]);
}

/// A process of the person that runs beside the office, ended with the test.
struct BesideTheOffice(Child);

impl Drop for BesideTheOffice {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// 0080/FR-002: what an `opencode` session runs is hidden, also while the
/// person's own `opencode` runs on the machine.
#[tokio::test]
async fn an_opencode_session_runs_hidden_beside_the_persons_own_server() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let office = Office::open().await;
    let token = office
        .serving
        .office
        .config
        .data_folder
        .join("private/token");
    let records = office.records_path().join("seen");
    let work = office.records_path().join("work");
    let tool = report("tool", &token, &records);
    let _server = BesideTheOffice(
        Command::new("sh")
            .arg("-c")
            .arg(format!(
                "while :; do if rm '{}' 2>/dev/null; then {tool}; fi; sleep 0.05; done",
                work.display()
            ))
            .spawn()
            .expect("the person's server"),
    );
    office.clis.add(
        "opencode",
        &format!(
            "own=; for argument; do [ \"$argument\" = --standalone ] && own=1; done\n\
             if [ \"$own\" ]; then {tool}; else : > '{}'; fi\nsleep 30",
            work.display()
        ),
    );

    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "opencode", None).await;
    client.start(&agent).await;
    wait_for("the tool of the session", || {
        (!seen(&records).is_empty()).then_some(())
    })
    .await;

    assert_each_ran_hidden(&records, &["tool"]);
}

/// 0080/FR-005: with a named server the work of an `opencode` agent can happen
/// outside its session, so the office does not call the session hidden.
#[tokio::test]
async fn a_session_whose_work_can_leave_it_is_not_called_hidden() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let office = Office::open().await;
    office.clis.add("opencode", "sleep 30");
    let mut client = office.client().await;
    let agent = client
        .create_agent(&office, "Ana", "opencode --server http://127.0.0.1:1", None)
        .await;

    client.start(&agent).await;

    let confinement = &office.serving.office.services.confinement;
    let protection = wait_for("the protection of the session", || {
        confinement
            .running()
            .pop()
            .map(|(_, protection)| protection)
    })
    .await;
    assert_eq!(
        protection,
        Protection::NotHidden(NotHiddenReason::WorksOutsideSession)
    );
    let actions = client
        .ask("agent.actions", json!({"agent_id": agent}))
        .await;
    assert!(
        actions.to_string().contains("works-outside-session"),
        "{actions}"
    );
}

/// A machine can switch the hiding off with a limit of zero. That is for
/// good, so the helpers run there as before, unlike at a limit that is only
/// reached for a moment.
#[test]
fn a_namespace_limit_of_zero_reads_as_switched_off() {
    const SWITCH_OFF: &str = "echo 0 > /proc/sys/user/max_user_namespaces";
    let in_a_namespace = |script: &str| {
        let mut command = Command::new("unshare");
        command.args(["-Ur", "sh", "-c", script]);
        command
    };
    let is_possible = in_a_namespace(SWITCH_OFF)
        .status()
        .is_ok_and(|status| status.success());
    if !support::confine_gate::can_confine() || !is_possible {
        return;
    }
    let data = tempfile::tempdir().expect("data folder");
    fs::create_dir(data.path().join("private")).expect("private folder");

    let probe = in_a_namespace(&format!(
        "{SWITCH_OFF} && exec \"$0\" confine --probe --data-folder \"$1\""
    ))
    .arg(env!("CARGO_BIN_EXE_office-harnessd"))
    .arg(data.path())
    .status()
    .expect("probe");

    assert_eq!(
        probe.code(),
        Some(i32::from(Cause::NamespacesOff.exit_code()))
    );
}
