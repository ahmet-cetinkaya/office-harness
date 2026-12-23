// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

#[cfg(unix)]
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
#[cfg(unix)]
use std::path::PathBuf;

use tempfile::TempDir;

use super::*;

const SESSION_ID: &str = "ses_0123456789abcdef";
const TITLE: &str = "Fix the login";
const START_RETRIES: usize = 20;
const RETRY_PAUSE: Duration = Duration::from_millis(50);
const TEXT_FILE_BUSY: &str = "Text file busy";
#[cfg(unix)]
const SHORT_LIMIT: Duration = Duration::from_millis(1200);

/// The fake lists the session once its `listed` marker file exists and shows
/// the title once `titled` exists. `api` creates `titled` unless the test's
/// `api_body` says otherwise. Each call is appended to `calls` with its
/// folder and environment.
#[cfg(unix)]
fn fake_opencode(root: &Path, list_body: &str, api_body: &str) -> PathBuf {
    let program = root.join("opencode");
    let script = format!(
        r#"#!/bin/sh
{{ echo "call $*"; echo "folder $(pwd)"; echo "env $(env | sort | tr '\n' ' ')"; }} >> '{root}/calls'
case "$1" in
  session) {list_body} ;;
  api) {api_body} ;;
esac
"#,
        root = root.display()
    );
    fs::write(&program, script).expect("script");
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("executable");
    program
}

#[cfg(unix)]
fn listing(root: &Path, title: &str) -> String {
    format!(
        "if [ -f '{root}/titled' ]; then echo '[{{\"id\":\"{SESSION_ID}\",\"title\":\"{title}\"}}]'; \
         else echo '[{{\"id\":\"{SESSION_ID}\",\"title\":\"New session\"}}]'; fi",
        root = root.display()
    )
}

#[cfg(unix)]
fn api_that_titles(root: &Path) -> String {
    format!("touch '{}/titled'", root.display())
}

fn set_title(
    program: &Path,
    title: &str,
    arguments: &[&str],
    folder: &Path,
    environment: &[(String, String)],
    limit: Duration,
) -> Result<(), String> {
    let arguments: Vec<String> = arguments.iter().map(|value| (*value).to_owned()).collect();
    let titler = CliSessionTitler::with_time_limit(limit, HelperLaunch::unhidden_for_tests());
    let query = TitleQuery {
        program: &program.to_string_lossy(),
        fixed_arguments: &arguments,
        flags: &[],
        cli_session_id: SESSION_ID,
        title,
        working_folder: folder,
        environment,
    };
    // A parallel test that forks while this script was being written still
    // holds it open for writing, so the first start can fail with ETXTBSY.
    for _ in 0..START_RETRIES {
        let outcome = titler.set_title(&query);
        if !outcome
            .as_ref()
            .is_err_and(|reason| reason.contains(TEXT_FILE_BUSY))
        {
            return outcome;
        }
        thread::sleep(RETRY_PAUSE);
    }
    titler.set_title(&query)
}

fn path_environment() -> Vec<(String, String)> {
    vec![("PATH".to_owned(), std::env::var("PATH").unwrap_or_default())]
}

#[cfg(unix)]
fn calls(root: &Path) -> Vec<String> {
    fs::read_to_string(root.join("calls"))
        .unwrap_or_default()
        .lines()
        .filter_map(|line| line.strip_prefix("call ").map(str::to_owned))
        .collect()
}

fn root() -> TempDir {
    tempfile::tempdir().expect("root")
}

#[cfg(unix)]
#[test]
fn the_title_is_set_and_shown() {
    let root = root();
    let program = fake_opencode(
        root.path(),
        &listing(root.path(), TITLE),
        &api_that_titles(root.path()),
    );

    let outcome = set_title(
        &program,
        TITLE,
        &[],
        root.path(),
        &path_environment(),
        DEFAULT_TIME_LIMIT,
    );

    assert_eq!(outcome, Ok(()));
    let recorded = calls(root.path());
    assert_eq!(
        recorded.first().map(String::as_str),
        Some("session list --format json")
    );
    assert!(
        recorded
            .iter()
            .any(|call| call.starts_with("api PATCH /api/session/ses_0123456789abcdef -d "))
    );
}

#[cfg(unix)]
#[test]
fn a_session_that_is_never_listed_times_out() {
    let root = root();
    let program = fake_opencode(root.path(), "echo '[]'", "exit 0");

    let outcome = set_title(
        &program,
        TITLE,
        &[],
        root.path(),
        &path_environment(),
        SHORT_LIMIT,
    );

    assert_eq!(outcome, Err("no title after 1.2 seconds".to_owned()));
    assert_eq!(
        calls(root.path())
            .into_iter()
            .filter(|call| call.starts_with("api"))
            .collect::<Vec<_>>(),
        Vec::<String>::new()
    );
}

#[cfg(unix)]
#[test]
fn a_failing_api_command_gives_its_first_stderr_line() {
    let root = root();
    let program = fake_opencode(
        root.path(),
        &listing(root.path(), TITLE),
        "echo 'boom' >&2; echo 'more' >&2; exit 1",
    );

    let outcome = set_title(
        &program,
        TITLE,
        &[],
        root.path(),
        &path_environment(),
        DEFAULT_TIME_LIMIT,
    );

    assert_eq!(outcome, Err("boom".to_owned()));
}

#[cfg(unix)]
#[test]
fn a_title_that_never_shows_times_out() {
    let root = root();
    let program = fake_opencode(root.path(), &listing(root.path(), TITLE), "exit 0");

    let outcome = set_title(
        &program,
        TITLE,
        &[],
        root.path(),
        &path_environment(),
        SHORT_LIMIT,
    );

    assert_eq!(outcome, Err("no title after 1.2 seconds".to_owned()));
}

#[cfg(unix)]
#[test]
fn a_standalone_command_runs_nothing() {
    let root = root();
    let program = fake_opencode(root.path(), "echo '[]'", "exit 0");

    let outcome = set_title(
        &program,
        TITLE,
        &["--standalone"],
        root.path(),
        &path_environment(),
        DEFAULT_TIME_LIMIT,
    );

    assert!(outcome.expect_err("refused").contains("its own server"));
    assert_eq!(calls(root.path()), Vec::<String>::new());
}

/// The office gives a run with a model a server of its own (0103/FR-009).
#[cfg(unix)]
#[test]
fn a_command_with_a_model_runs_nothing() {
    let root = root();
    let program = fake_opencode(root.path(), "echo '[]'", "exit 0");

    let outcome = set_title(
        &program,
        TITLE,
        &["--model", "p/m"],
        root.path(),
        &path_environment(),
        DEFAULT_TIME_LIMIT,
    );

    assert!(outcome.expect_err("refused").contains("its own server"));
    assert_eq!(calls(root.path()), Vec::<String>::new());
}

#[cfg(unix)]
#[test]
fn the_server_option_reaches_every_process() {
    let root = root();
    let program = fake_opencode(
        root.path(),
        &listing(root.path(), TITLE),
        &api_that_titles(root.path()),
    );

    let outcome = set_title(
        &program,
        TITLE,
        &["--auto", "--server", "http://localhost:4096"],
        root.path(),
        &path_environment(),
        DEFAULT_TIME_LIMIT,
    );

    assert_eq!(outcome, Ok(()));
    let recorded = calls(root.path());
    assert!(recorded.len() >= 3);
    for call in &recorded {
        assert!(call.ends_with("--server http://localhost:4096"), "{call}");
    }
}

#[cfg(unix)]
#[test]
fn the_title_is_escaped_as_json() {
    let root = root();
    let title = "Say \"hi\" \u{00e7}\u{0131}\u{011f}";
    let program = fake_opencode(
        root.path(),
        &listing(root.path(), "unused"),
        &format!(
            "printf '%s' \"$5\" > '{0}/body'; touch '{0}/titled'",
            root.path().display()
        ),
    );

    let _ = set_title(
        &program,
        title,
        &[],
        root.path(),
        &path_environment(),
        SHORT_LIMIT,
    );

    let body = fs::read_to_string(root.path().join("body")).expect("body");
    let parsed: Value = serde_json::from_str(&body).expect("json");
    assert_eq!(parsed, json!({ "title": title }));
}

#[test]
fn a_program_other_than_opencode_is_refused() {
    let root = root();
    let program = root.path().join("claude");

    let outcome = set_title(
        &program,
        TITLE,
        &[],
        root.path(),
        &path_environment(),
        DEFAULT_TIME_LIMIT,
    );

    assert_eq!(outcome, Err("the CLI has no title command".to_owned()));
}

#[test]
fn a_program_that_cannot_start_is_named() {
    let root = root();
    let program = root.path().join("opencode");

    let outcome = set_title(
        &program,
        TITLE,
        &[],
        root.path(),
        &path_environment(),
        DEFAULT_TIME_LIMIT,
    );

    assert!(
        outcome
            .expect_err("not started")
            .contains(&*program.to_string_lossy())
    );
}

#[cfg(unix)]
#[test]
fn the_process_gets_exactly_the_given_environment_and_folder() {
    let root = root();
    let folder = root.path().join("work");
    fs::create_dir(&folder).expect("folder");
    let program = fake_opencode(
        root.path(),
        &listing(root.path(), TITLE),
        &api_that_titles(root.path()),
    );
    let mut environment = path_environment();
    environment.push(("TITLER_MARK".to_owned(), "given".to_owned()));
    let _ = set_title(
        &program,
        TITLE,
        &[],
        &folder,
        &environment,
        DEFAULT_TIME_LIMIT,
    );

    let record = fs::read_to_string(root.path().join("calls")).expect("calls");
    let folder_line = record
        .lines()
        .find(|line| line.starts_with("folder "))
        .expect("folder line");
    let environment_line = record
        .lines()
        .find(|line| line.starts_with("env "))
        .expect("env line");
    assert!(folder_line.ends_with("/work"));
    assert!(environment_line.contains("TITLER_MARK=given"));
    assert!(!environment_line.contains("HOME="));
}

#[test]
fn a_title_is_given_ten_seconds() {
    assert_eq!(DEFAULT_TIME_LIMIT, Duration::from_secs(10));
    assert_eq!(
        CliSessionTitler::new(HelperLaunch::unhidden_for_tests()).time_limit,
        DEFAULT_TIME_LIMIT
    );
}

#[test]
fn a_cli_that_cannot_run_hidden_gets_no_title_command() {
    let helpers = HelperLaunch::new(|_| Err("a test reason".to_owned()));
    let titler = CliSessionTitler::new(helpers);

    let outcome = titler.set_title(&TitleQuery {
        program: "opencode",
        fixed_arguments: &[],
        flags: &[],
        cli_session_id: "ses_1",
        title: "a title",
        working_folder: Path::new("."),
        environment: &[],
    });

    assert!(
        outcome.is_err_and(|reason| reason.contains("a test reason")),
        "the reason reaches the caller"
    );
}
