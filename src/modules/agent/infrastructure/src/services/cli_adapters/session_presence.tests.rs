// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use tempfile::TempDir;

use super::*;
#[cfg(unix)]
use crate::services::executable_fixture::write_executable;

const SESSION_ID: &str = "11111111-2222-3333-4444-555555555555";
#[cfg(unix)]
const SHORT_LIMIT: Duration = Duration::from_millis(300);

fn environment(pairs: &[(&str, &Path)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(name, value)| ((*name).to_owned(), value.to_string_lossy().into_owned()))
        .collect()
}

fn check(program: &str, arguments: &[String], environment: &[(String, String)]) -> Presence {
    check_with(
        &CliSessionPresence::new(HelperLaunch::unhidden_for_tests()),
        program,
        arguments,
        environment,
    )
}

fn check_with(
    presence: &CliSessionPresence,
    program: &str,
    arguments: &[String],
    environment: &[(String, String)],
) -> Presence {
    presence.check(&PresenceQuery {
        program,
        fixed_arguments: arguments,
        flags: &[],
        cli_session_id: SESSION_ID,
        working_folder: Path::new("."),
        environment,
    })
}

fn write(path: &Path, content: &str) {
    fs::create_dir_all(path.parent().expect("parent")).expect("folders");
    fs::write(path, content).expect("write");
}

fn missing_reason(presence: Presence) -> String {
    match presence {
        Presence::Missing(reason) => reason,
        other => panic!("expected Missing, got {other:?}"),
    }
}

fn root() -> TempDir {
    tempfile::tempdir().expect("root")
}

#[test]
fn claude_finds_the_transcript_under_the_home_folder() {
    let root = root();
    write(
        &root
            .path()
            .join(".claude/projects/-work/")
            .join(format!("{SESSION_ID}.jsonl")),
        "{}\n",
    );

    let found = check("claude", &[], &environment(&[("HOME", root.path())]));

    assert_eq!(found, Presence::Present);
}

#[test]
fn claude_prefers_the_config_folder_over_the_home_folder() {
    let root = root();
    let config = root.path().join("config");
    write(
        &config
            .join("projects/-work")
            .join(format!("{SESSION_ID}.jsonl")),
        "{}\n",
    );

    let found = check(
        "/usr/bin/Claude",
        &[],
        &environment(&[("HOME", root.path()), ("CLAUDE_CONFIG_DIR", &config)]),
    );
    let in_home_only = check("claude", &[], &environment(&[("HOME", root.path())]));

    assert_eq!(found, Presence::Present);
    assert!(matches!(in_home_only, Presence::Missing(_)));
}

#[test]
fn claude_is_missing_without_the_transcript_the_folder_or_the_home() {
    let root = root();
    write(
        &root.path().join(".claude/projects/-work/other.jsonl"),
        "{}\n",
    );

    let without_transcript = check("claude", &[], &environment(&[("HOME", root.path())]));
    let without_folder = check(
        "claude",
        &[],
        &environment(&[("HOME", &root.path().join("empty"))]),
    );
    let without_home = check("claude", &[], &[]);

    assert!(missing_reason(without_transcript).contains(SESSION_ID));
    assert!(missing_reason(without_folder).contains("cannot be read"));
    assert!(missing_reason(without_home).contains("home folder"));
}

#[test]
fn codex_finds_the_rollout_in_the_sessions_folder() {
    let root = root();
    let codex_home = root.path().join("codex");
    write(
        &codex_home.join(format!(
            "sessions/2026/11/15/rollout-2026-11-15T10-00-00-{SESSION_ID}.jsonl"
        )),
        "{}\n",
    );

    let found = check("codex", &[], &environment(&[("CODEX_HOME", &codex_home)]));

    assert_eq!(found, Presence::Present);
}

#[test]
fn codex_is_missing_without_a_rollout() {
    let root = root();
    let codex_home = root.path().join("codex");
    write(
        &codex_home.join("sessions/2026/11/15/rollout-other.jsonl"),
        "{}\n",
    );

    let missing = check("codex", &[], &environment(&[("CODEX_HOME", &codex_home)]));

    assert!(missing_reason(missing).contains("no session file"));
}

#[test]
fn codex_says_archived_for_a_rollout_only_in_the_archive() {
    let root = root();
    let codex_home = root.path().join("codex");
    write(
        &codex_home.join("sessions/2026/11/15/rollout-other.jsonl"),
        "{}\n",
    );
    write(
        &codex_home.join(format!(
            "archived_sessions/rollout-2026-11-15T10-00-00-{SESSION_ID}.jsonl"
        )),
        "{}\n",
    );

    let missing = check("codex", &[], &environment(&[("CODEX_HOME", &codex_home)]));

    assert!(missing_reason(missing).contains("archived"));
}

const AGY_CONVERSATIONS: &str = ".gemini/antigravity-cli/conversations";

#[test]
fn agy_finds_the_conversation_file_in_the_data_folder() {
    let root = root();
    write(
        &root
            .path()
            .join(format!("{AGY_CONVERSATIONS}/{SESSION_ID}.db")),
        "",
    );

    let found = check("agy", &[], &environment(&[("HOME", root.path())]));

    assert_eq!(found, Presence::Present);
}

#[test]
fn agy_is_missing_without_the_conversation_file() {
    let root = root();
    write(
        &root
            .path()
            .join(format!("{AGY_CONVERSATIONS}/{SESSION_ID}.db-wal")),
        "",
    );

    let missing = check("agy", &[], &environment(&[("HOME", root.path())]));

    assert!(missing_reason(missing).contains("no conversation file"));
    assert_eq!(
        missing_reason(check("agy", &[], &[])),
        REASON_NO_HOME.to_owned()
    );
}

fn gemini_chat(root: &Path, first_line: &str) {
    write(
        &root.join(".gemini/tmp/project-hash/chats/session-2026-11-15T10-00-abc.jsonl"),
        &format!("{first_line}\n{{\"type\":\"user\"}}\n"),
    );
}

#[test]
fn gemini_finds_the_chat_file_that_names_the_session() {
    let root = root();
    gemini_chat(root.path(), &format!(r#"{{"sessionId":"{SESSION_ID}"}}"#));

    let found = check("gemini", &[], &environment(&[("HOME", root.path())]));

    assert_eq!(found, Presence::Present);
}

#[test]
fn gemini_reads_the_folder_of_gemini_cli_home() {
    let root = root();
    let gemini_home = root.path().join("alt");
    gemini_chat(&gemini_home, &format!(r#"{{"sessionId":"{SESSION_ID}"}}"#));

    let found = check(
        "gemini",
        &[],
        &environment(&[("HOME", root.path()), ("GEMINI_CLI_HOME", &gemini_home)]),
    );

    assert_eq!(found, Presence::Present);
}

#[test]
fn gemini_is_missing_for_another_id_or_a_first_line_that_is_not_json() {
    let root = root();
    gemini_chat(root.path(), r#"{"sessionId":"another"}"#);
    write(
        &root
            .path()
            .join(".gemini/tmp/project-hash/chats/session-2026-11-16.jsonl"),
        &format!("not json {SESSION_ID}\n"),
    );

    let missing = check("gemini", &[], &environment(&[("HOME", root.path())]));

    assert!(missing_reason(missing).contains("no chat file"));
}

#[cfg(unix)]
/// A fake `opencode` that records its arguments, one per line, in `arguments`.
fn fake_opencode(root: &Path, body: &str) -> PathBuf {
    let program = root.join("opencode");
    let arguments = root.join("arguments");
    let script = format!(
        "#!/bin/sh\nfor argument in \"$@\"; do echo \"$argument\" >> '{}'; done\n{body}\n",
        arguments.display()
    );
    write_executable(&program, &script);
    program
}

fn opencode_check(program: &Path, arguments: &[String], limit: Duration) -> Presence {
    let path = std::env::var("PATH").unwrap_or_default();
    let environment = vec![("PATH".to_owned(), path)];
    check_with(
        &CliSessionPresence::with_time_limit(limit, HelperLaunch::unhidden_for_tests()),
        &program.to_string_lossy(),
        arguments,
        &environment,
    )
}

#[test]
#[cfg(unix)]
fn opencode_is_present_when_the_export_exits_with_zero() {
    let root = root();
    let program = fake_opencode(root.path(), "echo '{}'\nexit 0");

    assert_eq!(
        opencode_check(&program, &[], DEFAULT_TIME_LIMIT),
        Presence::Present
    );
}

#[test]
#[cfg(unix)]
fn opencode_is_missing_with_the_first_line_of_stderr() {
    let root = root();
    let body = format!("echo 'Session not found: {SESSION_ID}' >&2\necho 'second' >&2\nexit 1");
    let program = fake_opencode(root.path(), &body);

    let missing = opencode_check(&program, &[], DEFAULT_TIME_LIMIT);

    assert_eq!(
        missing,
        Presence::Missing(format!("Session not found: {SESSION_ID}"))
    );
}

#[test]
#[cfg(unix)]
fn opencode_that_does_not_finish_in_time_is_ended_and_missing() {
    let root = root();
    let program = fake_opencode(root.path(), "sleep 30");
    let started = Instant::now();

    let missing = opencode_check(&program, &[], SHORT_LIMIT);

    assert_eq!(missing, Presence::Missing(REASON_TIMED_OUT.to_owned()));
    assert!(started.elapsed() < Duration::from_secs(10));
}

#[test]
#[cfg(unix)]
fn opencode_receives_the_server_option_as_separate_arguments() {
    let root = root();
    let program = fake_opencode(root.path(), "exit 0");
    let arguments = ["--auto", "--server", "http://localhost:4096"].map(str::to_owned);

    assert_eq!(
        opencode_check(&program, &arguments, DEFAULT_TIME_LIMIT),
        Presence::Present
    );

    let recorded = fs::read_to_string(root.path().join("arguments")).expect("arguments");
    assert_eq!(
        recorded.lines().collect::<Vec<_>>(),
        [
            "session",
            "export",
            "--server",
            "http://localhost:4096",
            SESSION_ID
        ]
    );
}

/// 0080/FR-010: without a named server the check has one of its own.
#[test]
#[cfg(unix)]
fn opencode_is_asked_on_a_server_of_its_own() {
    let root = root();
    let program = fake_opencode(root.path(), "exit 0");

    assert_eq!(
        opencode_check(&program, &[], DEFAULT_TIME_LIMIT),
        Presence::Present
    );

    let recorded = fs::read_to_string(root.path().join("arguments")).expect("arguments");
    assert_eq!(
        recorded.lines().collect::<Vec<_>>(),
        ["session", "export", "--standalone", SESSION_ID]
    );
}

#[test]
fn opencode_that_cannot_start_is_missing() {
    let root = root();

    let missing = opencode_check(&root.path().join("opencode"), &[], DEFAULT_TIME_LIMIT);

    assert!(missing_reason(missing).contains("could not start"));
}

#[test]
fn another_program_is_missing() {
    let missing = check("unlisted-cli", &[], &[]);

    assert_eq!(missing, Presence::Missing(REASON_UNSUPPORTED.to_owned()));
}

#[test]
fn a_check_is_given_ten_seconds() {
    assert_eq!(DEFAULT_TIME_LIMIT, Duration::from_secs(10));
    assert_eq!(
        CliSessionPresence::new(HelperLaunch::unhidden_for_tests()).time_limit,
        DEFAULT_TIME_LIMIT
    );
}

#[test]
fn a_walk_that_reaches_its_deadline_answers_as_a_timed_out_export() {
    let root = root();
    write(&root.path().join("a").join("file"), "x");

    let walked = files_under(root.path(), 1, Instant::now());

    assert_eq!(walked, Err(REASON_TIMED_OUT.to_owned()));
}

#[test]
fn a_walk_before_its_deadline_lists_the_files() {
    let root = root();
    write(&root.path().join("a").join("file"), "x");

    let walked = files_under(root.path(), 1, Instant::now() + DEFAULT_TIME_LIMIT);

    assert_eq!(walked.expect("files").len(), 1);
}

#[test]
fn reading_files_that_reaches_its_deadline_answers_as_a_timed_out_export() {
    let files = [PathBuf::from("chat.json")];

    let read = any_before(&files, Instant::now(), |_| true);

    assert_eq!(read, Err(REASON_TIMED_OUT.to_owned()));
}

#[test]
fn reading_files_before_the_deadline_stops_at_the_first_match() {
    let files = [PathBuf::from("first.json"), PathBuf::from("second.json")];
    let later = Instant::now() + DEFAULT_TIME_LIMIT;
    let read = std::cell::RefCell::new(Vec::new());

    let found = any_before(&files, later, |file| {
        read.borrow_mut().push(file.to_path_buf());
        true
    });

    assert_eq!(found, Ok(true));
    assert_eq!(read.into_inner(), [PathBuf::from("first.json")]);
}

#[test]
fn a_cli_that_cannot_run_hidden_is_not_asked_and_leaves_the_session_unchecked() {
    let helpers = HelperLaunch::new(|_| Err(format!("{NOT_STARTED_UNHIDDEN}: a test")));
    let presence = CliSessionPresence::new(helpers);

    let answer = presence.check(&PresenceQuery {
        program: "opencode",
        fixed_arguments: &[],
        flags: &[],
        cli_session_id: "ses_1",
        working_folder: Path::new("."),
        environment: &[],
    });

    assert!(matches!(answer, Presence::Unchecked(_)), "{answer:?}");
}
