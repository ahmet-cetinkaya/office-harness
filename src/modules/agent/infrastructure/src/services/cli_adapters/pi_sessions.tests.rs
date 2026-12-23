// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use crate::services::helper_launch::HelperLaunch;
use std::collections::BTreeMap;
use std::time::{Duration, SystemTime};

use tempfile::TempDir;

use super::*;

const SESSION_ID: &str = "aaaaaaaa-0000-4000-8000-000000000001";
const OTHER_ID: &str = "bbbbbbbb-0000-4000-8000-000000000002";
const SECOND: Duration = Duration::from_secs(1);

/// A scratch home folder with a working folder inside it.
struct Scratch {
    root: TempDir,
}

impl Scratch {
    fn new() -> Self {
        Self {
            root: tempfile::tempdir().expect("root"),
        }
    }

    fn home(&self) -> PathBuf {
        let home = self.root.path().join("home");
        fs::create_dir_all(&home).expect("home");
        physical_folder(&home).expect("home path")
    }

    fn working_folder(&self) -> PathBuf {
        let folder = self.root.path().join("work space");
        fs::create_dir_all(&folder).expect("working folder");
        physical_folder(&folder).expect("working path")
    }

    fn environment(&self, extra: &[(&str, &str)]) -> Vec<(String, String)> {
        let mut pairs = vec![("HOME".to_owned(), self.home().display().to_string())];
        pairs.extend(
            extra
                .iter()
                .map(|(name, value)| ((*name).to_owned(), (*value).to_owned())),
        );
        pairs
    }

    /// The default session folder of `working_folder` under `agent`.
    fn default_folder(agent: &Path, working_folder: &Path) -> PathBuf {
        agent
            .join("sessions")
            .join(default_folder_name(working_folder))
    }

    fn default_agent(&self) -> PathBuf {
        self.home().join(".pi").join("agent")
    }
}

fn arguments(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_owned()).collect()
}

fn header_line(id: &str, cwd: &Path) -> String {
    serde_json::json!({
        "type": "session", "version": 3, "id": id,
        "timestamp": "2026-12-13T13:40:44.906Z", "cwd": cwd,
    })
    .to_string()
}

fn store(folder: &Path, id: &str, cwd: &Path) -> PathBuf {
    fs::create_dir_all(folder).expect("folder");
    let file = folder.join(format!("2026-12-13T13-40-44-906Z_{id}.jsonl"));
    fs::write(
        &file,
        format!("{}\n{{\"type\":\"message\"}}\n", header_line(id, cwd)),
    )
    .expect("session file");
    file
}

fn write_settings(file: &Path, text: &str) {
    fs::create_dir_all(file.parent().expect("parent")).expect("folder");
    fs::write(file, text).expect("settings");
}

struct Run<'a> {
    working_folder: &'a Path,
    fixed_arguments: Vec<String>,
    flags: Vec<String>,
    environment: Vec<(String, String)>,
}

impl Run<'_> {
    fn check(&self) -> Presence {
        self.check_with(SESSION_ID, Instant::now() + 10 * SECOND, &Instant::now)
    }

    fn check_with(&self, id: &str, deadline: Instant, now: Now<'_>) -> Presence {
        check(
            &PresenceQuery {
                program: "pi",
                fixed_arguments: &self.fixed_arguments,
                flags: &self.flags,
                cli_session_id: id,
                working_folder: self.working_folder,
                environment: &self.environment,
            },
            deadline,
            now,
        )
    }
}

fn run<'a>(
    scratch: &Scratch,
    working_folder: &'a Path,
    words: &[&str],
    extra: &[(&str, &str)],
) -> Run<'a> {
    Run {
        working_folder,
        fixed_arguments: arguments(words),
        flags: Vec::new(),
        environment: scratch.environment(extra),
    }
}

fn assert_unchecked(presence: &Presence) {
    assert!(
        matches!(presence, Presence::Unchecked(_)),
        "expected Unchecked, got {presence:?}"
    );
}

fn assert_missing(presence: &Presence) {
    assert!(
        matches!(presence, Presence::Missing(_)),
        "expected Missing, got {presence:?}"
    );
}

#[test]
fn the_default_folder_holds_the_session() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    store(
        &Scratch::default_folder(&scratch.default_agent(), &work),
        SESSION_ID,
        &work,
    );

    assert_eq!(run(&scratch, &work, &[], &[]).check(), Presence::Present);
}

#[test]
fn a_missing_session_folder_is_missing() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();

    let presence = run(&scratch, &work, &[], &[]).check();

    assert_eq!(
        presence,
        Presence::Missing("pi stores no session for this folder".to_owned())
    );
}

#[test]
fn a_folder_without_the_id_is_missing_with_the_id_in_the_reason() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    store(
        &Scratch::default_folder(&scratch.default_agent(), &work),
        OTHER_ID,
        &work,
    );

    let presence = run(&scratch, &work, &[], &[]).check();

    assert_eq!(
        presence,
        Presence::Missing(format!(
            "pi no longer stores session {SESSION_ID} for this folder"
        ))
    );
}

#[cfg(unix)]
#[test]
fn a_working_folder_reached_through_a_link_finds_the_physical_session() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    let link = scratch.root.path().join("link");
    std::os::unix::fs::symlink(&work, &link).expect("link");
    store(
        &Scratch::default_folder(&scratch.default_agent(), &work),
        SESSION_ID,
        &work,
    );

    assert_eq!(run(&scratch, &link, &[], &[]).check(), Presence::Present);
}

#[test]
fn a_working_folder_that_cannot_be_resolved_is_unchecked() {
    let scratch = Scratch::new();
    let gone = scratch.root.path().join("gone");

    assert_unchecked(&run(&scratch, &gone, &[], &[]).check());
}

#[test]
fn the_folder_name_encodes_slashes_and_the_drive() {
    assert_eq!(
        default_folder_name(Path::new("/home/a/b c")),
        "--home-a-b c--"
    );
    assert_eq!(
        default_folder_name(Path::new(r"C:\Users\a\b")),
        "--C--Users-a-b--"
    );
}

/// One table for every source of a folder (`--agent-dir`, `--session-dir`,
/// the two variables, and `sessionDir`).
#[cfg(unix)]
#[test]
fn a_value_is_normalized_the_same_way_for_every_source() {
    let home = Path::new("/h");
    let work = Path::new("/w");
    let rows = [
        ("~", Some("/h")),
        ("~/x", Some("/h/x")),
        ("~x", Some("/w/~x")),
        ("/abs/x", Some("/abs/x")),
        ("/c/x", Some("/c/x")),
        ("rel/x", Some("/w/rel/x")),
        ("./x", Some("/w/./x")),
        ("file:///a/b", None),
        ("file://host/a", None),
    ];

    for (value, expected) in rows {
        assert_eq!(
            normalize_path(value, Some(home), work).ok(),
            expected.map(PathBuf::from),
            "{value}"
        );
    }
    assert!(normalize_path("~/x", None, work).is_err());
    assert_eq!(
        normalize_path("/abs", None, work),
        Ok(PathBuf::from("/abs"))
    );
}

#[test]
fn a_drive_path_of_a_unix_shell_is_found_by_its_form() {
    for value in ["/c/x", "/C", "/mnt/c/x", "/cygdrive/d/x/y", "/mnt/c"] {
        assert!(is_windows_shell_drive_path(value), "{value}");
    }
    for value in [
        "/cc/x", "//c/x", "c/x", "/mnt/cc", r"/c/x\y", "/home/x", "~",
    ] {
        assert!(!is_windows_shell_drive_path(value), "{value}");
    }
}

#[cfg(unix)]
#[test]
fn a_backslash_after_the_home_mark_is_not_a_home_folder_on_unix() {
    assert_eq!(
        normalize_path(r"~\x", Some(Path::new("/h")), Path::new("/w")),
        Ok(PathBuf::from(r"/w/~\x"))
    );
}

#[test]
fn the_session_dir_option_names_the_folder() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    let custom = scratch.root.path().join("custom");
    store(&custom, SESSION_ID, &work);
    let custom_text = custom.display().to_string();

    let presence = run(&scratch, &work, &["--session-dir", &custom_text], &[]).check();

    assert_eq!(presence, Presence::Present);
}

#[test]
fn the_equals_form_of_the_session_dir_option_is_not_read() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    let custom = scratch.root.path().join("custom");
    store(&custom, SESSION_ID, &work);
    let equals_form = format!("--session-dir={}", custom.display());

    let presence = run(&scratch, &work, &[&equals_form], &[]).check();

    assert_missing(&presence);
}

#[test]
fn the_last_occurrence_of_an_option_wins() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    let wrong = scratch.root.path().join("wrong");
    let right = scratch.root.path().join("right");
    store(&right, SESSION_ID, &work);
    let (wrong_text, right_text) = (wrong.display().to_string(), right.display().to_string());

    let presence = run(
        &scratch,
        &work,
        &["--session-dir", &wrong_text, "--session-dir", &right_text],
        &[],
    )
    .check();

    assert_eq!(presence, Presence::Present);
}

#[test]
fn an_option_in_the_additions_flags_is_read_too() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    let custom = scratch.root.path().join("custom");
    store(&custom, SESSION_ID, &work);
    let mut flagged = run(&scratch, &work, &["--verbose"], &[]);
    flagged.flags = arguments(&["--session-dir", &custom.display().to_string()]);

    assert_eq!(flagged.check(), Presence::Present);
}

#[test]
fn an_option_after_the_end_of_options_is_not_read() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    let custom = scratch.root.path().join("custom");
    store(&custom, SESSION_ID, &work);
    let custom_text = custom.display().to_string();

    let presence = run(&scratch, &work, &["--", "--session-dir", &custom_text], &[]).check();

    assert_missing(&presence);
}

#[test]
fn the_session_dir_option_expands_the_home_mark() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    store(&scratch.home().join("x"), SESSION_ID, &work);

    let presence = run(&scratch, &work, &["--session-dir", "~/x"], &[]).check();

    assert_eq!(presence, Presence::Present);
}

#[test]
fn the_session_dir_variable_expands_the_home_mark() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    store(&scratch.home().join("x"), SESSION_ID, &work);

    let presence = run(
        &scratch,
        &work,
        &[],
        &[("PI_CODING_AGENT_SESSION_DIR", "~/x")],
    )
    .check();

    assert_eq!(presence, Presence::Present);
}

#[test]
fn the_option_beats_the_variable_and_the_variable_beats_the_settings() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    let option_folder = scratch.root.path().join("option");
    let variable_folder = scratch.root.path().join("variable");
    store(&option_folder, SESSION_ID, &work);
    write_settings(
        &work.join(".pi/settings.json"),
        r#"{"sessionDir": "from-project"}"#,
    );
    let (option_text, variable_text) = (
        option_folder.display().to_string(),
        variable_folder.display().to_string(),
    );

    let presence = run(
        &scratch,
        &work,
        &["--session-dir", &option_text],
        &[("PI_CODING_AGENT_SESSION_DIR", &variable_text)],
    )
    .check();
    let variable_alone = run(
        &scratch,
        &work,
        &[],
        &[("PI_CODING_AGENT_SESSION_DIR", &variable_text)],
    )
    .check();

    assert_eq!(presence, Presence::Present);
    assert_missing(&variable_alone);
}

#[test]
fn the_project_session_dir_expands_the_home_mark() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    store(&scratch.home().join("x"), SESSION_ID, &work);
    write_settings(&work.join(".pi/settings.json"), r#"{"sessionDir": "~/x"}"#);

    assert_eq!(run(&scratch, &work, &[], &[]).check(), Presence::Present);
}

#[test]
fn the_global_session_dir_expands_the_home_mark() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    store(&scratch.home().join("x"), SESSION_ID, &work);
    write_settings(
        &scratch.default_agent().join("settings.json"),
        r#"{"sessionDir": "~/x"}"#,
    );

    assert_eq!(run(&scratch, &work, &[], &[]).check(), Presence::Present);
}

#[test]
fn the_project_session_dir_beats_the_global_one() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    store(&scratch.home().join("project"), SESSION_ID, &work);
    write_settings(
        &work.join(".pi/settings.json"),
        r#"{"sessionDir": "~/project"}"#,
    );
    write_settings(
        &scratch.default_agent().join("settings.json"),
        r#"{"sessionDir": "~/global"}"#,
    );

    assert_eq!(run(&scratch, &work, &[], &[]).check(), Presence::Present);
}

#[test]
fn a_relative_session_dir_starts_at_the_working_folder() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    store(&work.join("relative"), SESSION_ID, &work);
    write_settings(
        &work.join(".pi/settings.json"),
        r#"{"sessionDir": "relative"}"#,
    );

    assert_eq!(run(&scratch, &work, &[], &[]).check(), Presence::Present);
}

#[test]
fn the_agent_dir_option_moves_the_global_settings_and_the_default_folder() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    let agent = scratch.home().join("x");
    store(&Scratch::default_folder(&agent, &work), SESSION_ID, &work);

    let presence = run(&scratch, &work, &["--agent-dir", "~/x"], &[]).check();

    assert_eq!(presence, Presence::Present);
}

#[test]
fn the_agent_dir_variable_moves_the_default_folder() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    let agent = scratch.root.path().join("elsewhere");
    store(&Scratch::default_folder(&agent, &work), SESSION_ID, &work);
    let agent_text = agent.display().to_string();

    let presence = run(
        &scratch,
        &work,
        &[],
        &[("PI_CODING_AGENT_DIR", &agent_text)],
    )
    .check();

    assert_eq!(presence, Presence::Present);
}

#[test]
fn the_agent_dir_variable_expands_the_home_mark_and_holds_the_global_settings() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    let agent = scratch.home().join("agent2");
    write_settings(&agent.join("settings.json"), r#"{"sessionDir": "~/sd"}"#);
    store(&scratch.home().join("sd"), SESSION_ID, &work);

    let presence = run(&scratch, &work, &[], &[("PI_CODING_AGENT_DIR", "~/agent2")]).check();

    assert_eq!(presence, Presence::Present);
}

#[test]
fn another_folder_needs_the_same_working_folder_in_the_header() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    let custom = scratch.root.path().join("custom");
    let custom_text = custom.display().to_string();
    let words = ["--session-dir", custom_text.as_str()];

    store(&custom, SESSION_ID, &scratch.root.path().join("elsewhere"));
    let other_cwd = run(&scratch, &work, &words, &[]).check();
    store(&custom, SESSION_ID, &work);
    let same_cwd = run(&scratch, &work, &words, &[]).check();

    assert_missing(&other_cwd);
    assert_eq!(same_cwd, Presence::Present);
}

#[test]
fn the_default_folder_needs_no_working_folder_in_the_header() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    store(
        &Scratch::default_folder(&scratch.default_agent(), &work),
        SESSION_ID,
        Path::new("/somewhere/else"),
    );

    assert_eq!(run(&scratch, &work, &[], &[]).check(), Presence::Present);
}

#[test]
fn folders_compare_with_case_folded_on_request_only() {
    let work = Path::new("/Users/Ann/Work");

    assert!(same_folder("/Users/Ann/Work", work, false));
    assert!(same_folder("/Users/Ann/Work/", work, false));
    assert!(!same_folder("/users/ann/work", work, false));
    assert!(same_folder("/users/ann/work", work, true));
}

#[cfg(windows)]
#[test]
fn a_windows_header_with_other_letter_case_counts() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    let custom = scratch.root.path().join("custom");
    let shouting = PathBuf::from(work.display().to_string().to_uppercase());
    store(&custom, SESSION_ID, &shouting);
    let custom_text = custom.display().to_string();

    let presence = run(&scratch, &work, &["--session-dir", &custom_text], &[]).check();

    assert_eq!(presence, Presence::Present);
}

#[test]
fn a_file_named_for_another_id_with_the_matching_header_counts() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    let folder = Scratch::default_folder(&scratch.default_agent(), &work);
    fs::create_dir_all(&folder).expect("folder");
    fs::write(
        folder.join(format!("2026_{OTHER_ID}.jsonl")),
        format!("{}\n", header_line(SESSION_ID, &work)),
    )
    .expect("file");

    assert_eq!(run(&scratch, &work, &[], &[]).check(), Presence::Present);
}

#[test]
fn a_second_line_that_is_not_json_still_counts() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    let folder = Scratch::default_folder(&scratch.default_agent(), &work);
    fs::create_dir_all(&folder).expect("folder");
    fs::write(
        folder.join(format!("2026_{SESSION_ID}.jsonl")),
        format!("{}\nthis is {{ not json\n", header_line(SESSION_ID, &work)),
    )
    .expect("file");

    assert_eq!(run(&scratch, &work, &[], &[]).check(), Presence::Present);
}

#[test]
fn a_file_that_is_not_a_session_header_is_not_a_session() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    let folder = Scratch::default_folder(&scratch.default_agent(), &work);
    fs::create_dir_all(&folder).expect("folder");
    fs::write(
        folder.join(format!("2026_{SESSION_ID}.jsonl")),
        format!("{{\"type\":\"message\",\"id\":\"{SESSION_ID}\"}}\n"),
    )
    .expect("file");
    fs::write(folder.join("notes.txt"), SESSION_ID).expect("file");

    assert_missing(&run(&scratch, &work, &[], &[]).check());
}

#[test]
fn a_settings_file_that_cannot_be_parsed_is_unchecked() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    write_settings(&work.join(".pi/settings.json"), "{ not json");

    assert_unchecked(&run(&scratch, &work, &[], &[]).check());
}

#[test]
fn a_settings_file_that_cannot_be_read_is_unchecked() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    fs::create_dir_all(work.join(".pi/settings.json")).expect("a folder, not a file");

    assert_unchecked(&run(&scratch, &work, &[], &[]).check());
}

#[test]
fn a_session_folder_that_cannot_be_listed_is_unchecked() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    let not_a_folder = scratch.root.path().join("file");
    fs::write(&not_a_folder, "x").expect("file");
    let text = not_a_folder.display().to_string();

    let presence = run(&scratch, &work, &["--session-dir", &text], &[]).check();

    assert_unchecked(&presence);
}

#[cfg(unix)]
#[test]
fn a_first_line_that_cannot_be_read_is_unchecked_unless_another_file_matches() {
    use std::os::unix::fs::PermissionsExt;

    let scratch = Scratch::new();
    let work = scratch.working_folder();
    let folder = Scratch::default_folder(&scratch.default_agent(), &work);
    let locked = store(&folder, OTHER_ID, &work);
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).expect("lock");
    if fs::File::open(&locked).is_ok() {
        return; // a superuser reads it anyway
    }

    let unreadable = run(&scratch, &work, &[], &[]).check();
    store(&folder, SESSION_ID, &work);
    let found_elsewhere = run(&scratch, &work, &[], &[]).check();

    assert_unchecked(&unreadable);
    assert_eq!(found_elsewhere, Presence::Present);
}

#[test]
fn a_first_line_over_the_limit_is_unchecked() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    let folder = Scratch::default_folder(&scratch.default_agent(), &work);
    fs::create_dir_all(&folder).expect("folder");
    let endless = vec![b'x'; usize::try_from(MAX_FIRST_LINE_BYTES).expect("limit") + 10];
    fs::write(folder.join("2026_long.jsonl"), endless).expect("file");

    assert_unchecked(&run(&scratch, &work, &[], &[]).check());
}

#[test]
fn the_check_gives_up_at_the_deadline_with_the_injected_clock() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    store(
        &Scratch::default_folder(&scratch.default_agent(), &work),
        SESSION_ID,
        &work,
    );
    let start = Instant::now();
    let deadline = start + 10 * SECOND;
    let ticks = std::cell::Cell::new(0_u32);
    // Each reading of the clock is 6 s later than the one before.
    let clock = || {
        ticks.set(ticks.get() + 1);
        start + 6 * SECOND * ticks.get()
    };

    let slow = run(&scratch, &work, &[], &[]).check_with(SESSION_ID, deadline, &clock);
    let quick = run(&scratch, &work, &[], &[]).check_with(SESSION_ID, deadline, &|| start);

    assert_eq!(slow, Presence::Unchecked("the check timed out".to_owned()));
    assert_eq!(quick, Presence::Present);
}

#[test]
fn within_gives_the_answer_of_a_quick_job_and_none_for_a_slow_one() {
    let quick = within(Instant::now() + 5 * SECOND, || 7);
    let started = Instant::now();
    let slow = within(Instant::now() + Duration::from_millis(100), || {
        std::thread::sleep(2 * SECOND);
        8
    });

    assert_eq!(quick, Some(7));
    assert_eq!(slow, None);
    assert!(started.elapsed() < SECOND);
}

#[cfg(unix)]
fn make_fifo(path: &Path) {
    nix::unistd::mkfifo(path, nix::sys::stat::Mode::S_IRWXU).expect("fifo");
}

#[cfg(unix)]
fn check_quickly(scratch: &Scratch, work: &Path) -> Presence {
    let started = Instant::now();
    let query_run = run(scratch, work, &[], &[]);
    let presence = check_within(
        &PresenceQuery {
            program: "pi",
            fixed_arguments: &query_run.fixed_arguments,
            flags: &query_run.flags,
            cli_session_id: SESSION_ID,
            working_folder: work,
            environment: &query_run.environment,
        },
        Instant::now() + 5 * SECOND,
    );
    assert!(started.elapsed() < 3 * SECOND, "the check blocked");
    presence
}

#[cfg(unix)]
#[test]
fn a_settings_file_that_is_a_named_pipe_is_unchecked_without_blocking() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    fs::create_dir_all(work.join(".pi")).expect("folder");
    make_fifo(&work.join(".pi/settings.json"));

    assert_unchecked(&check_quickly(&scratch, &work));
}

#[cfg(unix)]
#[test]
fn a_settings_file_that_is_a_link_to_a_named_pipe_is_unchecked_without_blocking() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    let pipe = scratch.root.path().join("pipe");
    make_fifo(&pipe);
    fs::create_dir_all(work.join(".pi")).expect("folder");
    std::os::unix::fs::symlink(&pipe, work.join(".pi/settings.json")).expect("link");

    assert_unchecked(&check_quickly(&scratch, &work));
}

#[cfg(unix)]
#[test]
fn a_named_pipe_with_the_name_of_the_session_is_skipped_without_blocking() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    let folder = Scratch::default_folder(&scratch.default_agent(), &work);
    fs::create_dir_all(&folder).expect("folder");
    make_fifo(&folder.join(format!("x_{SESSION_ID}.jsonl")));

    assert_missing(&check_quickly(&scratch, &work));
}

#[test]
fn a_project_setting_of_null_or_empty_text_means_the_default_folder() {
    for override_text in [r#"{"sessionDir": null}"#, r#"{"sessionDir": ""}"#] {
        let scratch = Scratch::new();
        let work = scratch.working_folder();
        store(
            &Scratch::default_folder(&scratch.default_agent(), &work),
            SESSION_ID,
            &work,
        );
        write_settings(
            &scratch.default_agent().join("settings.json"),
            r#"{"sessionDir": "~/global"}"#,
        );
        write_settings(&work.join(".pi/settings.json"), override_text);

        assert_eq!(
            run(&scratch, &work, &[], &[]).check(),
            Presence::Present,
            "{override_text}"
        );
    }
}

#[test]
fn a_settings_file_with_a_byte_order_mark_is_read_and_an_empty_one_sets_nothing() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    store(&scratch.home().join("x"), SESSION_ID, &work);
    write_settings(
        &scratch.default_agent().join("settings.json"),
        "\u{feff}{\"sessionDir\": \"~/x\"}",
    );
    write_settings(&work.join(".pi/settings.json"), "");

    assert_eq!(run(&scratch, &work, &[], &[]).check(), Presence::Present);
}

#[test]
fn a_session_dir_that_is_not_text_is_unchecked() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    write_settings(&work.join(".pi/settings.json"), r#"{"sessionDir": 5}"#);

    assert_unchecked(&run(&scratch, &work, &[], &[]).check());
}

#[test]
fn a_file_url_value_is_unchecked() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();

    let presence = run(&scratch, &work, &["--session-dir", "file:///tmp/x"], &[]).check();

    assert_unchecked(&presence);
}

#[cfg(unix)]
#[test]
fn an_absolute_session_dir_needs_no_home_folder() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    let custom = scratch.root.path().join("custom");
    store(&custom, SESSION_ID, &work);
    let mut no_home = run(
        &scratch,
        &work,
        &["--session-dir", &custom.display().to_string()],
        &[],
    );
    no_home.environment.clear();

    assert_eq!(no_home.check(), Presence::Present);
}

#[test]
fn the_check_through_the_registry_port_reads_pi_sessions() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    store(
        &Scratch::default_folder(&scratch.default_agent(), &work),
        SESSION_ID,
        &work,
    );
    let environment = scratch.environment(&[]);
    let query = PresenceQuery {
        program: "/usr/bin/pi",
        fixed_arguments: &[],
        flags: &[],
        cli_session_id: SESSION_ID,
        working_folder: &work,
        environment: &environment,
    };

    let presence = agent_application::common::interfaces::SessionPresence::check(
        &crate::services::CliSessionPresence::new(HelperLaunch::unhidden_for_tests()),
        &query,
    );

    assert_eq!(presence, Presence::Present);
}

/// Name, size, and modification time (not access time, which a read
/// changes) of every entry under `root`.
fn list_tree(root: &Path) -> BTreeMap<PathBuf, (u64, Option<SystemTime>)> {
    let mut listing = BTreeMap::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(folder) = pending.pop() {
        for entry in fs::read_dir(&folder).expect("folder") {
            let entry = entry.expect("entry");
            // `DirEntry::metadata` on Windows reads the copy in the parent
            // folder's listing, which the file system updates late.
            let metadata = fs::metadata(entry.path()).expect("metadata");
            if metadata.is_dir() {
                pending.push(entry.path());
            }
            listing.insert(entry.path(), (metadata.len(), metadata.modified().ok()));
        }
    }
    listing
}

#[test]
fn a_hundred_checks_change_nothing_in_the_pi_tree() {
    let scratch = Scratch::new();
    let work = scratch.working_folder();
    let agent = scratch.default_agent();
    store(&Scratch::default_folder(&agent, &work), SESSION_ID, &work);
    store(&Scratch::default_folder(&agent, &work), OTHER_ID, &work);
    store(&scratch.home().join("custom"), OTHER_ID, &work);
    write_settings(
        &agent.join("settings.json"),
        r#"{"sessionDir": "~/custom"}"#,
    );
    write_settings(&work.join(".pi/settings.json"), r#"{"theme": "dark"}"#);
    write_settings(&agent.join("trust.json"), "{}");
    let before = list_tree(scratch.root.path());

    for _ in 0..100 {
        run(&scratch, &work, &[], &[]).check();
        run(&scratch, &work, &["--session-dir", "~/missing"], &[]).check();
        run(&scratch, &work, &["--agent-dir", "~/none"], &[]).check();
    }

    assert_eq!(list_tree(scratch.root.path()), before);
}
