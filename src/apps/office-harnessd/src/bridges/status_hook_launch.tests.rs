// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_infrastructure::services::HelperLaunch;
use std::sync::atomic::{AtomicBool, Ordering};

use access_infrastructure::services::MemoryHookSecretStore;
use agent_application::common::briefing_start::CLAUDE_SNAPSHOT_VERSION;
use agent_application::common::errors::PortError;
use agent_domain::value_objects::Settings;
use tempfile::TempDir;

use super::super::status_hook_files::SETTINGS_OPTION;
use super::*;

const OPTION_VALUE: &str = "hooks={}";

struct Switch(AtomicBool);

impl SettingsStore for Switch {
    fn load(&self) -> Result<Settings, PortError> {
        Ok(Settings {
            hook_status: self.0.load(Ordering::SeqCst),
            ..Settings::default()
        })
    }

    fn save(&self, _settings: &Settings) -> Result<(), PortError> {
        Ok(())
    }
}

struct Fixture {
    files: StatusHookLaunch,
    claude: StatusHookFiles,
    secrets: Arc<MemoryHookSecretStore>,
    switch: Arc<Switch>,
    folder: TempDir,
}

/// Activates a settings file session and returns its one environment pair.
fn settings_pair(files: &StatusHookLaunch, agent: AgentId, session: &str) -> (String, String) {
    let mut environment = files
        .activate(agent, session, StatusHookStyle::SettingsFile)
        .expect("activate");
    assert_eq!(environment.len(), 1);
    environment.remove(0)
}

fn agent() -> AgentId {
    AgentId::from_u128(1)
}

fn fixture() -> Fixture {
    let folder = tempfile::tempdir().expect("folder");
    let config = crate::config::Config::at(folder.path().join("office"));
    let log = crate::bootstrap::open_log(&config).expect("log");
    let secrets = Arc::new(MemoryHookSecretStore::new().expect("store"));
    let switch = Arc::new(Switch(AtomicBool::new(true)));
    let claude = StatusHookFiles::new(
        folder.path().join("hooks"),
        log.clone(),
        HelperLaunch::unhidden_for_tests(),
    );
    let files = StatusHookLaunch::new(
        claude.clone(),
        secrets.clone(),
        switch.clone(),
        log,
        StatusOptionsOffer::Value(OPTION_VALUE.to_owned()),
    );
    files.set_port(4321);
    Fixture {
        files,
        claude,
        secrets,
        switch,
        folder,
    }
}

/// A program that answers `--version` with `text`.
#[cfg(unix)]
fn program_answering(folder: &TempDir, text: &str) -> String {
    program_running(folder, &format!("echo '{text}'"))
}

/// A program that runs the shell lines `script`.
#[cfg(unix)]
fn program_running(folder: &TempDir, script: &str) -> String {
    use std::os::unix::fs::PermissionsExt;
    let path = folder.path().join("fake-cli");
    std::fs::write(&path, format!("#!/bin/sh\n{script}\n")).expect("script");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).expect("mode");
    wait_until_runnable(&path);
    path.display().to_string()
}

/// A batch file, as an npm shim is, that answers `--version` with `text`.
#[cfg(windows)]
fn program_answering(folder: &TempDir, text: &str) -> String {
    let path = folder.path().join("fake-cli.cmd");
    std::fs::write(&path, format!("@echo off\r\necho {text}\r\n")).expect("batch file");
    path.display().to_string()
}

/// A test thread that forks while the script is open for writing keeps
/// it open in the child until that child runs its own program, so the
/// first start can fail with "Text file busy" and read as no version.
#[cfg(unix)]
fn wait_until_runnable(path: &std::path::Path) {
    const TRIES: usize = 100;
    const PAUSE: std::time::Duration = std::time::Duration::from_millis(10);
    for _ in 0..TRIES {
        match std::process::Command::new(path).output() {
            Err(error) if error.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                std::thread::sleep(PAUSE);
            }
            _ => return,
        }
    }
    panic!("{} stays busy", path.display());
}

#[test]
fn a_cli_without_hooks_and_a_refused_request_get_no_file_and_say_why() {
    let fixture = fixture();
    let unsupported = fixture
        .files
        .plan(&StatusHooksRequest::Unsupported, "s1", "x", &[]);
    assert_eq!(unsupported.arguments, Vec::<String>::new());
    assert_eq!(unsupported.note, NOTE_NO_HOOKS);
    let refused = fixture.files.plan(
        &StatusHooksRequest::Refused("own option".to_owned()),
        "s1",
        "x",
        &[],
    );
    assert_eq!(refused.arguments, Vec::<String>::new());
    assert_eq!(refused.note, "own option");
}

#[test]
fn the_switch_and_a_missing_port_give_no_file() {
    let fixture = fixture();
    fixture.switch.0.store(false, Ordering::SeqCst);
    let off = fixture.files.plan(
        &StatusHooksRequest::Wanted(StatusHookStyle::SettingsFile),
        "s1",
        "x",
        &[],
    );
    assert_eq!(
        (off.arguments.len(), off.note.as_str()),
        (0, NOTE_SWITCHED_OFF)
    );
    let folder = tempfile::tempdir().expect("folder");
    let config = crate::config::Config::at(folder.path().join("office"));
    let log = crate::bootstrap::open_log(&config).expect("log");
    let unbound = StatusHookLaunch::for_tests(folder.path().join("hooks"), log);
    let plan = unbound.plan(
        &StatusHooksRequest::Wanted(StatusHookStyle::SettingsFile),
        "s1",
        "x",
        &[],
    );
    assert_eq!(
        (plan.arguments.len(), plan.note.as_str()),
        (0, NOTE_NOT_LISTENING)
    );
}

#[test]
fn a_new_enough_version_gets_the_option_and_an_old_or_silent_one_does_not() {
    let fixture = fixture();
    let new = program_answering(&fixture.folder, "2.1.322 (Claude Code)");
    let plan = fixture.files.plan(
        &StatusHooksRequest::Wanted(StatusHookStyle::SettingsFile),
        "s1",
        &new,
        &[],
    );
    assert_eq!(plan.arguments.len(), 2);
    assert_eq!(plan.arguments[0], SETTINGS_OPTION);
    assert!(plan.arguments[1].ends_with("s1.json"));
    assert_eq!(plan.note, NOTE_FIRST_REPORT);

    let other = tempfile::tempdir().expect("folder");
    let old = program_answering(&other, "2.1.100 (Claude Code)");
    let old_plan = fixture.files.plan(
        &StatusHooksRequest::Wanted(StatusHookStyle::SettingsFile),
        "s1",
        &old,
        &[],
    );
    assert_eq!(old_plan.note, NOTE_OLD_VERSION);

    let silent_folder = tempfile::tempdir().expect("folder");
    let silent = program_answering(&silent_folder, "no version");
    let silent_plan = fixture.files.plan(
        &StatusHooksRequest::Wanted(StatusHookStyle::SettingsFile),
        "s1",
        &silent,
        &[],
    );
    assert_eq!(silent_plan.note, NOTE_OLD_VERSION);
    let missing = fixture.files.plan(
        &StatusHooksRequest::Wanted(StatusHookStyle::SettingsFile),
        "s1",
        "/no/such/program",
        &[],
    );
    assert_eq!(missing.note, NOTE_OLD_VERSION);
}

#[test]
fn a_version_from_2_1_76_takes_the_name_option_and_an_older_or_silent_one_does_not() {
    let fixture = fixture();
    for (text, takes) in [
        ("2.1.76 (Claude Code)", true),
        ("2.1.100 (Claude Code)", true),
        ("2.1.75 (Claude Code)", false),
        ("no version", false),
    ] {
        let folder = tempfile::tempdir().expect("folder");
        let program = program_answering(&folder, text);
        assert_eq!(
            fixture.files.takes_name_option(&program, &[]),
            takes,
            "{text}"
        );
    }
    assert!(!fixture.files.takes_name_option("/no/such/program", &[]));
}

#[test]
fn a_claude_from_2_1_257_takes_the_snapshot_option_and_an_older_or_silent_one_does_not() {
    let fixture = fixture();
    for (text, takes) in [
        ("2.1.354 (Claude Code)", true),
        ("2.1.257 (Claude Code)", true),
        ("2.1.250 (Claude Code)", false),
        ("no version", false),
    ] {
        let folder = tempfile::tempdir().expect("folder");
        let program = program_answering(&folder, text);
        assert_eq!(
            fixture
                .files
                .version_at_least(&program, &[], CLAUDE_SNAPSHOT_VERSION),
            takes,
            "{text}"
        );
    }
}

#[cfg(unix)]
#[test]
fn a_failed_or_old_probe_is_asked_again_at_the_next_start() {
    let fixture = fixture();
    let program = program_answering(&fixture.folder, "no version");
    let silent = fixture.files.plan(
        &StatusHooksRequest::Wanted(StatusHookStyle::SettingsFile),
        "s1",
        &program,
        &[],
    );
    assert_eq!(silent.note, NOTE_OLD_VERSION);

    program_answering(&fixture.folder, "2.1.100 (Claude Code)");
    let old = fixture.files.plan(
        &StatusHooksRequest::Wanted(StatusHookStyle::SettingsFile),
        "s2",
        &program,
        &[],
    );
    assert_eq!(old.note, NOTE_OLD_VERSION);

    program_answering(&fixture.folder, "2.1.322 (Claude Code)");
    let updated = fixture.files.plan(
        &StatusHooksRequest::Wanted(StatusHookStyle::SettingsFile),
        "s3",
        &program,
        &[],
    );
    assert_eq!(updated.note, NOTE_FIRST_REPORT);
}

#[test]
fn a_program_that_does_not_answer_is_left_alone_for_a_while() {
    let fixture = fixture();
    let program = program_answering(&fixture.folder, "no version");
    fixture.claude.mark_slow(&program);
    // Now the program would answer, but it timed out a moment ago.
    program_answering(&fixture.folder, "2.1.322 (Claude Code)");

    let paused = fixture.files.plan(
        &StatusHooksRequest::Wanted(StatusHookStyle::SettingsFile),
        "s1",
        &program,
        &[],
    );

    assert_eq!(paused.note, NOTE_OLD_VERSION);
    fixture.claude.forget_slow();
    let asked = fixture.files.plan(
        &StatusHooksRequest::Wanted(StatusHookStyle::SettingsFile),
        "s2",
        &program,
        &[],
    );
    assert_eq!(asked.note, NOTE_FIRST_REPORT);
}

#[test]
fn a_file_and_its_secret_live_until_the_session_ends() {
    let fixture = fixture();
    let (name, secret) = settings_pair(&fixture.files, agent(), "s1");
    assert_eq!(name, HOOK_SECRET_VARIABLE);
    let path = fixture.folder.path().join("hooks/s1.json");
    let text = std::fs::read_to_string(&path).expect("file");
    assert!(!text.contains(&secret), "the file holds no secret");
    assert_eq!(fixture.secrets.authorize("s1", &secret), Some(agent()));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&path)
            .expect("metadata")
            .permissions()
            .mode();
        assert_eq!(mode & 0o077, 0, "owner only");
    }

    fixture.files.end(agent());
    assert!(!path.exists());
    assert_eq!(fixture.secrets.authorize("s1", &secret), None);
}

#[test]
fn a_new_session_replaces_the_file_and_secret_of_the_earlier_one() {
    let fixture = fixture();
    let (_, first) = settings_pair(&fixture.files, agent(), "s1");
    let (_, second) = settings_pair(&fixture.files, agent(), "s2");
    assert!(!fixture.folder.path().join("hooks/s1.json").exists());
    assert!(fixture.folder.path().join("hooks/s2.json").exists());
    assert_eq!(fixture.secrets.authorize("s1", &first), None);
    assert_eq!(fixture.secrets.authorize("s2", &second), Some(agent()));
}

#[test]
fn a_file_that_cannot_be_written_leaves_no_secret() {
    let fixture = fixture();
    // The folder's place holds a file, so the folder cannot be made.
    std::fs::write(fixture.folder.path().join("hooks"), b"in the way").expect("block");
    let reason = fixture
        .files
        .activate(agent(), "s1", StatusHookStyle::SettingsFile)
        .expect_err("no file");
    assert_eq!(reason, NOTE_FILE_FAILED);
    assert_eq!(fixture.secrets.authorize("s1", "anything"), None);
}

#[test]
fn the_sweep_deletes_every_settings_file_and_leaves_other_files() {
    let fixture = fixture();
    settings_pair(&fixture.files, agent(), "s1");
    settings_pair(&fixture.files, AgentId::from_u128(2), "s2");
    let other = fixture.folder.path().join("hooks/notes.txt");
    std::fs::write(&other, b"x").expect("other");
    fixture.files.sweep_stale();
    assert!(!fixture.folder.path().join("hooks/s1.json").exists());
    assert!(!fixture.folder.path().join("hooks/s2.json").exists());
    assert!(other.exists());
}

#[cfg(unix)]
#[test]
fn a_program_that_leaves_a_helper_with_its_output_open_still_answers_in_time() {
    const HELPER_LIFE_SECONDS: u32 = 60;
    let fixture = fixture();
    let program = program_running(
        &fixture.folder,
        &format!("if [ \"$1\" = --version ]; then sleep {HELPER_LIFE_SECONDS} & fi\necho 2.1.322"),
    );
    let (sender, receiver) = std::sync::mpsc::channel();

    std::thread::spawn(move || sender.send(fixture.claude.supports_hooks(&program, &[])));

    let answer = receiver.recv_timeout(std::time::Duration::from_secs(10));
    assert_eq!(answer, Ok(true));
}

#[cfg(unix)]
#[test]
fn a_program_that_fails_has_no_version_even_when_its_error_names_one() {
    let fixture = fixture();
    let program = program_running(&fixture.folder, "echo 'Node.js v20.11.0' >&2\nexit 1");

    assert!(!fixture.claude.supports_hooks(&program, &[]));
}

mod run_options {
    use super::*;

    const RUN_OPTIONS: StatusHooksRequest = StatusHooksRequest::Wanted(StatusHookStyle::RunOptions);

    #[test]
    fn a_wanted_run_option_is_the_config_option_with_the_one_value() {
        let fixture = fixture();

        let plan = fixture.files.plan(&RUN_OPTIONS, "s1", "codex", &[]);

        assert_eq!(plan.arguments, [CONFIG_OPTION, OPTION_VALUE]);
        assert_eq!(plan.note, NOTE_FIRST_REPORT);
    }

    #[test]
    fn a_wanted_run_option_before_the_listener_is_bound_says_so_and_adds_nothing() {
        let folder = tempfile::tempdir().expect("folder");
        let config = crate::config::Config::at(folder.path().join("office"));
        let log = crate::bootstrap::open_log(&config).expect("log");
        let unbound = StatusHookLaunch::new(
            StatusHookFiles::new(
                folder.path().join("hooks"),
                log.clone(),
                HelperLaunch::unhidden_for_tests(),
            ),
            Arc::new(MemoryHookSecretStore::new().expect("store")),
            Arc::new(Switch(AtomicBool::new(true))),
            log,
            StatusOptionsOffer::Value(OPTION_VALUE.to_owned()),
        );

        let plan = unbound.plan(&RUN_OPTIONS, "s1", "codex", &[]);

        assert_eq!(
            (plan.arguments.len(), plan.note.as_str()),
            (0, NOTE_NOT_LISTENING)
        );
    }

    #[test]
    fn a_refused_run_option_adds_nothing_and_keeps_the_reason() {
        let fixture = fixture();

        let plan = fixture.files.plan(
            &StatusHooksRequest::Refused("codex 0.1.0 is older".to_owned()),
            "s1",
            "codex",
            &[],
        );

        assert_eq!(plan.arguments, Vec::<String>::new());
        assert_eq!(plan.note, "codex 0.1.0 is older");
    }

    #[test]
    fn activation_gives_exactly_the_secret_and_the_address_and_writes_no_file() {
        let fixture = fixture();

        let environment = fixture
            .files
            .activate(agent(), "s1", StatusHookStyle::RunOptions)
            .expect("activate");

        let names: Vec<&str> = environment.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, [HOOK_SECRET_VARIABLE, HOOK_URL_VARIABLE]);
        assert_eq!(environment[1].1, "http://127.0.0.1:4321/v1/hook/s1");
        assert!(!fixture.folder.path().join("hooks").exists());
        assert_eq!(
            fixture.secrets.authorize("s1", &environment[0].1),
            Some(agent())
        );
    }

    #[test]
    fn the_end_revokes_the_secret_and_leaves_any_other_file_alone() {
        let fixture = fixture();
        let environment = fixture
            .files
            .activate(agent(), "s1", StatusHookStyle::RunOptions)
            .expect("activate");
        std::fs::create_dir_all(fixture.folder.path().join("hooks")).expect("folder");
        let other = fixture.folder.path().join("hooks/s1.json");
        std::fs::write(&other, b"x").expect("other");

        fixture.files.end(agent());

        assert_eq!(fixture.secrets.authorize("s1", &environment[0].1), None);
        assert!(other.exists(), "only a settings file session deletes one");
    }

    #[test]
    fn a_secret_that_cannot_be_made_gives_a_note_by_style_and_the_added_pair_is_known() {
        let fixture = fixture();

        assert_eq!(
            secret_failed_note(StatusHookStyle::RunOptions),
            NOTE_SECRET_FAILED
        );
        assert_eq!(
            secret_failed_note(StatusHookStyle::SettingsFile),
            NOTE_FILE_FAILED
        );
        assert_eq!(
            fixture
                .files
                .arguments_added(StatusHookStyle::RunOptions, "s1"),
            [CONFIG_OPTION, OPTION_VALUE]
        );
    }
}
