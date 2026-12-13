// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn the_first_version_in_a_text_is_read() {
    assert_eq!(parse_version("2.1.322 (Claude Code)"), Some([2, 1, 322]));
    assert_eq!(
        parse_version("claude version v10.20.30-beta"),
        Some([10, 20, 30])
    );
    assert_eq!(parse_version("no version here"), None);
    assert_eq!(parse_version("1.2"), None);
    assert_eq!(parse_version("1.2.3.4"), None);
    assert_eq!(parse_version(""), None);
}

#[test]
fn a_version_below_the_minimum_does_not_support_hooks() {
    assert!([2, 1, 294] < MIN_HOOK_VERSION);
    assert!([2, 1, 295] >= MIN_HOOK_VERSION);
    assert!([3, 0, 0] >= MIN_HOOK_VERSION);
    assert!(MIN_NAME_VERSION <= MIN_HOOK_VERSION);
}

#[test]
fn the_settings_file_holds_only_hooks_and_no_secret() {
    let text = status_hooks(4321, "session-1").text();
    let file: Value = serde_json::from_str(&text).expect("json");
    let top: Vec<_> = file.as_object().expect("object").keys().collect();
    assert_eq!(top, vec!["hooks"]);
    let hooks = file["hooks"].as_object().expect("hooks");
    let mut events: Vec<_> = hooks.keys().map(String::as_str).collect();
    events.sort_unstable();
    let mut wanted = HOOK_EVENTS.to_vec();
    wanted.sort_unstable();
    assert_eq!(events, wanted);
    let hook = &hooks["Stop"][0]["hooks"][0];
    assert_eq!(hook["type"], "http");
    assert_eq!(hook["url"], "http://127.0.0.1:4321/v1/hook/session-1");
    assert_eq!(hook["timeout"], HOOK_TIMEOUT_SECONDS);
    assert_eq!(hook["allowedEnvVars"], json!([HOOK_SECRET_VARIABLE]));
    assert_eq!(
        hook["headers"]["Authorization"],
        format!("Bearer ${HOOK_SECRET_VARIABLE}")
    );
}

mod files {
    use std::sync::atomic::{AtomicBool, Ordering};

    use access_infrastructure::services::MemoryHookSecretStore;
    use agent_application::common::errors::PortError;
    use agent_domain::value_objects::Settings;
    use tempfile::TempDir;

    use super::*;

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
        files: StatusHookFiles,
        secrets: Arc<MemoryHookSecretStore>,
        switch: Arc<Switch>,
        folder: TempDir,
    }

    fn place() -> SessionPlace<'static> {
        SessionPlace {
            server_binary: Path::new("/office/office-harnessd"),
            working_folder: Path::new("/no/such/work"),
            known_config_folders: &[],
        }
    }

    fn agent() -> AgentId {
        AgentId::from_u128(1)
    }

    fn fixture() -> Fixture {
        let folder = tempfile::tempdir().expect("folder");
        let config = crate::config::Config {
            data_folder: folder.path().join("office"),
        };
        let log = crate::bootstrap::open_log(&config).expect("log");
        let secrets = Arc::new(MemoryHookSecretStore::new().expect("store"));
        let switch = Arc::new(Switch(AtomicBool::new(true)));
        let files = StatusHookFiles::new(
            folder.path().join("hooks"),
            secrets.clone(),
            switch.clone(),
            log,
        );
        files.set_port(4321);
        Fixture {
            files,
            secrets,
            switch,
            folder,
        }
    }

    /// A program that answers `--version` with `text`.
    #[cfg(unix)]
    fn program_answering(folder: &TempDir, text: &str) -> String {
        use std::os::unix::fs::PermissionsExt;
        let path = folder.path().join("fake-cli");
        std::fs::write(&path, format!("#!/bin/sh\necho '{text}'\n")).expect("script");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).expect("mode");
        wait_until_runnable(&path);
        path.display().to_string()
    }

    /// A test thread that forks while the script is open for writing keeps
    /// it open in the child until that child runs its own program, so the
    /// first start can fail with "Text file busy" and read as no version.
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
        let unsupported =
            fixture
                .files
                .plan(&StatusHooksRequest::Unsupported, "s1", "x", &[], &place());
        assert_eq!(unsupported.arguments, Vec::<String>::new());
        assert_eq!(unsupported.note, NOTE_NO_HOOKS);
        let refused = fixture.files.plan(
            &StatusHooksRequest::Refused("own option".to_owned()),
            "s1",
            "x",
            &[],
            &place(),
        );
        assert_eq!(refused.arguments, Vec::<String>::new());
        assert_eq!(refused.note, "own option");
    }

    #[test]
    fn the_switch_and_a_missing_port_give_no_file() {
        let fixture = fixture();
        fixture.switch.0.store(false, Ordering::SeqCst);
        let off = fixture
            .files
            .plan(&StatusHooksRequest::Wanted, "s1", "x", &[], &place());
        assert_eq!(
            (off.arguments.len(), off.note.as_str()),
            (0, NOTE_SWITCHED_OFF)
        );
        let folder = tempfile::tempdir().expect("folder");
        let config = crate::config::Config {
            data_folder: folder.path().join("office"),
        };
        let log = crate::bootstrap::open_log(&config).expect("log");
        let unbound = StatusHookFiles::for_tests(folder.path().join("hooks"), log);
        let plan = unbound.plan(&StatusHooksRequest::Wanted, "s1", "x", &[], &place());
        assert_eq!(
            (plan.arguments.len(), plan.note.as_str()),
            (0, NOTE_NOT_LISTENING)
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_new_enough_version_gets_the_option_and_an_old_or_silent_one_does_not() {
        let fixture = fixture();
        let new = program_answering(&fixture.folder, "2.1.322 (Claude Code)");
        let plan = fixture
            .files
            .plan(&StatusHooksRequest::Wanted, "s1", &new, &[], &place());
        assert_eq!(plan.arguments.len(), 2);
        assert_eq!(plan.arguments[0], SETTINGS_OPTION);
        assert!(plan.arguments[1].ends_with("s1.json"));
        assert_eq!(plan.note, NOTE_FIRST_REPORT);

        let other = tempfile::tempdir().expect("folder");
        let old = program_answering(&other, "2.1.100 (Claude Code)");
        let old_plan = fixture
            .files
            .plan(&StatusHooksRequest::Wanted, "s1", &old, &[], &place());
        assert_eq!(old_plan.note, NOTE_OLD_VERSION);

        let silent = program_answering(&tempfile::tempdir().expect("folder"), "no version");
        let silent_plan =
            fixture
                .files
                .plan(&StatusHooksRequest::Wanted, "s1", &silent, &[], &place());
        assert_eq!(silent_plan.note, NOTE_OLD_VERSION);
        let missing = fixture.files.plan(
            &StatusHooksRequest::Wanted,
            "s1",
            "/no/such/program",
            &[],
            &place(),
        );
        assert_eq!(missing.note, NOTE_OLD_VERSION);
    }

    #[cfg(unix)]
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

    #[cfg(unix)]
    #[test]
    fn a_failed_or_old_probe_is_asked_again_at_the_next_start() {
        let fixture = fixture();
        let program = program_answering(&fixture.folder, "no version");
        let silent = fixture
            .files
            .plan(&StatusHooksRequest::Wanted, "s1", &program, &[], &place());
        assert_eq!(silent.note, NOTE_OLD_VERSION);

        program_answering(&fixture.folder, "2.1.100 (Claude Code)");
        let old = fixture
            .files
            .plan(&StatusHooksRequest::Wanted, "s2", &program, &[], &place());
        assert_eq!(old.note, NOTE_OLD_VERSION);

        program_answering(&fixture.folder, "2.1.322 (Claude Code)");
        let updated =
            fixture
                .files
                .plan(&StatusHooksRequest::Wanted, "s3", &program, &[], &place());
        assert_eq!(updated.note, NOTE_FIRST_REPORT);
    }

    #[cfg(unix)]
    #[test]
    fn a_program_that_does_not_answer_is_left_alone_for_a_while() {
        let fixture = fixture();
        let program = program_answering(&fixture.folder, "no version");
        fixture
            .files
            .inner
            .slow_programs
            .lock()
            .expect("lock")
            .insert(program.clone(), std::time::Instant::now());
        // Now the program would answer, but it timed out a moment ago.
        program_answering(&fixture.folder, "2.1.322 (Claude Code)");

        let paused = fixture
            .files
            .plan(&StatusHooksRequest::Wanted, "s1", &program, &[], &place());

        assert_eq!(paused.note, NOTE_OLD_VERSION);
        fixture
            .files
            .inner
            .slow_programs
            .lock()
            .expect("lock")
            .clear();
        let asked = fixture
            .files
            .plan(&StatusHooksRequest::Wanted, "s2", &program, &[], &place());
        assert_eq!(asked.note, NOTE_FIRST_REPORT);
    }

    #[test]
    fn a_file_and_its_secret_live_until_the_session_ends() {
        let fixture = fixture();
        let (name, secret) = fixture.files.activate(agent(), "s1").expect("activate");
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
        let (_, first) = fixture.files.activate(agent(), "s1").expect("activate");
        let (_, second) = fixture.files.activate(agent(), "s2").expect("activate");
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
        let reason = fixture.files.activate(agent(), "s1").expect_err("no file");
        assert_eq!(reason, NOTE_FILE_FAILED);
        assert_eq!(fixture.secrets.authorize("s1", "anything"), None);
    }

    #[test]
    fn the_sweep_deletes_every_settings_file_and_leaves_other_files() {
        let fixture = fixture();
        fixture.files.activate(agent(), "s1").expect("activate");
        fixture
            .files
            .activate(AgentId::from_u128(2), "s2")
            .expect("activate");
        let other = fixture.folder.path().join("hooks/notes.txt");
        std::fs::write(&other, b"x").expect("other");
        fixture.files.sweep_stale();
        assert!(!fixture.folder.path().join("hooks/s1.json").exists());
        assert!(!fixture.folder.path().join("hooks/s2.json").exists());
        assert!(other.exists());
    }
}

#[test]
fn entries_of_one_event_merge_into_one_array_and_a_status_line_is_added() {
    let file = OfficeSettingsFile {
        hooks: vec![
            ("Stop".to_owned(), vec![json!({"a": 1})]),
            ("PreToolUse".to_owned(), vec![json!({"b": 2})]),
            ("Stop".to_owned(), vec![json!({"c": 3})]),
        ],
        status_line: Some(json!({"type": "command", "command": "x"})),
    };

    let parsed: Value = serde_json::from_str(&file.text()).expect("json");

    assert_eq!(parsed["hooks"]["Stop"], json!([{"a": 1}, {"c": 3}]));
    assert_eq!(parsed["hooks"]["PreToolUse"], json!([{"b": 2}]));
    assert_eq!(parsed["statusLine"]["command"], "x");
}

#[test]
fn a_file_with_no_status_line_has_no_status_line_key() {
    let parsed: Value = serde_json::from_str(&status_hooks(1, "s").text()).expect("json");

    assert!(parsed.get("statusLine").is_none());
}

#[test]
fn the_helper_command_quotes_the_path_and_encodes_the_person_command() {
    let command = helper_command(
        Path::new("/a folder/it's here/office-harnessd"),
        4321,
        "session-1",
        Some("echo 'hi' | cat"),
    );

    assert_eq!(
        command,
        format!(
            "'/a folder/it'\\''s here/office-harnessd' status-line 4321 session-1 {}",
            URL_SAFE_NO_PAD.encode("echo 'hi' | cat")
        )
    );
    assert_eq!(
        helper_command(Path::new("/office"), 1, "s", None),
        "'/office' status-line 1 s"
    );
}

#[cfg(unix)]
mod status_line {
    use access_infrastructure::services::MemoryHookSecretStore;
    use agent_application::common::errors::PortError;
    use agent_domain::value_objects::Settings;
    use tempfile::TempDir;

    use super::*;

    const MARKER: &str = "sign-in marker words";
    const PERSON_LINE: &str = r#"{"statusLine":{"type":"command","command":"echo person","padding":2,"refreshInterval":"often","hideVimModeIndicator":true}}"#;

    struct Hooks;

    impl SettingsStore for Hooks {
        fn load(&self) -> Result<Settings, PortError> {
            Ok(Settings::default())
        }

        fn save(&self, _settings: &Settings) -> Result<(), PortError> {
            Ok(())
        }
    }

    struct Scene {
        files: StatusHookFiles,
        root: TempDir,
        program: String,
        log_path: PathBuf,
    }

    impl Scene {
        fn new(status_line_on: bool) -> Self {
            let root = tempfile::tempdir().expect("folder");
            let config = crate::config::Config {
                data_folder: root.path().join("office"),
            };
            let log = crate::bootstrap::open_log(&config).expect("log");
            let files = StatusHookFiles::with_status_line_switch(
                root.path().join("hooks"),
                Arc::new(MemoryHookSecretStore::new().expect("store")),
                Arc::new(Hooks),
                log,
                status_line_on,
            );
            files.set_port(4321);
            for folder in ["home", "config", "work"] {
                std::fs::create_dir_all(root.path().join(folder)).expect("folder");
            }
            let script = root.path().join("fake-cli");
            std::fs::write(&script, "#!/bin/sh\necho '2.1.341'\n").expect("script");
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755))
                    .expect("mode");
            }
            // A fork in another test thread can hold the script open for
            // writing, so the first run fails with "Text file busy".
            for _ in 0..100 {
                match std::process::Command::new(&script).output() {
                    Err(error) if error.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                        std::thread::sleep(std::time::Duration::from_millis(10));
                    }
                    _ => break,
                }
            }
            Self {
                files,
                program: script.display().to_string(),
                log_path: config.log_path(),
                root,
            }
        }

        fn path(&self, name: &str) -> PathBuf {
            self.root.path().join(name)
        }

        fn environment(&self) -> Vec<(String, String)> {
            vec![
                ("HOME".to_owned(), self.path("home").display().to_string()),
                (
                    "CLAUDE_CONFIG_DIR".to_owned(),
                    self.path("config").display().to_string(),
                ),
            ]
        }

        /// Plans and activates a session; returns the text of its file.
        fn file_text(&self, session: &str) -> Value {
            let work = self.path("work");
            let binary = self.path("bin/office-harnessd");
            let _ = self.files.plan(
                &StatusHooksRequest::Wanted,
                session,
                &self.program,
                &self.environment(),
                &SessionPlace {
                    server_binary: &binary,
                    working_folder: &work,
                    known_config_folders: &[],
                },
            );
            self.files.activate(agent(), session).expect("activate");
            let text = std::fs::read_to_string(self.path("hooks").join(format!("{session}.json")))
                .expect("file");
            serde_json::from_str(&text).expect("json")
        }
    }

    fn agent() -> AgentId {
        AgentId::from_u128(1)
    }

    #[test]
    fn the_person_line_is_taken_over_with_valid_optional_fields_only() {
        let scene = Scene::new(true);
        std::fs::write(scene.path("config/settings.json"), PERSON_LINE).expect("settings");

        let file = scene.file_text("s1");

        let line = &file["statusLine"];
        assert_eq!(line["type"], "command");
        assert_eq!(line["padding"], 2);
        assert_eq!(line["hideVimModeIndicator"], true);
        assert!(line.get("refreshInterval").is_none());
        let command = line["command"].as_str().expect("command");
        assert!(command.ends_with(&format!(
            " status-line 4321 s1 {}",
            URL_SAFE_NO_PAD.encode("echo person")
        )));
        assert!(!command.contains("echo person"));
    }

    #[test]
    fn no_user_line_gives_the_helper_alone() {
        let scene = Scene::new(true);

        let file = scene.file_text("s1");

        let command = file["statusLine"]["command"].as_str().expect("command");
        assert!(command.ends_with(" status-line 4321 s1"));
        assert_eq!(file["statusLine"].as_object().expect("object").len(), 2);
    }

    #[test]
    fn a_project_line_gives_no_status_line_and_copies_no_project_command() {
        let scene = Scene::new(true);
        std::fs::create_dir_all(scene.path("work/.claude")).expect("folder");
        std::fs::write(
            scene.path("work/.claude/settings.json"),
            format!(r#"{{"statusLine":{{"type":"command","command":"{MARKER}"}}}}"#),
        )
        .expect("settings");
        let work = scene.path("work");
        let binary = scene.path("bin/office-harnessd");
        let _ = scene.files.plan(
            &StatusHooksRequest::Wanted,
            "s1",
            &scene.program,
            &scene.environment(),
            &SessionPlace {
                server_binary: &binary,
                working_folder: &work,
                known_config_folders: &[],
            },
        );
        assert_eq!(
            scene.files.status_line_reason("s1"),
            Some(NoReading::ProjectStatusLine)
        );
        scene.files.activate(agent(), "s1").expect("activate");

        let text = std::fs::read_to_string(scene.path("hooks/s1.json")).expect("file");
        assert!(!text.contains("statusLine") && !text.contains(MARKER));
    }

    #[test]
    fn a_failed_activate_drops_the_planned_line_of_the_session() {
        let scene = Scene::new(true);
        std::fs::create_dir_all(scene.path("work/.claude")).expect("folder");
        std::fs::write(
            scene.path("work/.claude/settings.json"),
            format!(r#"{{"statusLine":{{"type":"command","command":"{MARKER}"}}}}"#),
        )
        .expect("settings");
        let work = scene.path("work");
        let binary = scene.path("bin/office-harnessd");
        let _ = scene.files.plan(
            &StatusHooksRequest::Wanted,
            "s1",
            &scene.program,
            &scene.environment(),
            &SessionPlace {
                server_binary: &binary,
                working_folder: &work,
                known_config_folders: &[],
            },
        );
        assert!(scene.files.status_line_reason("s1").is_some());
        // The folder's place holds a file, so the folder cannot be made.
        std::fs::remove_dir_all(scene.path("hooks")).ok();
        std::fs::write(scene.path("hooks"), b"in the way").expect("block");

        scene.files.activate(agent(), "s1").expect_err("no file");

        assert_eq!(scene.files.status_line_reason("s1"), None);
    }

    #[test]
    fn a_user_file_linked_to_a_sign_in_file_leaves_no_marker_in_the_file_reason_or_log() {
        let scene = Scene::new(true);
        let sign_in = scene.path("config/.credentials.json");
        std::fs::write(
            &sign_in,
            format!(r#"{{"statusLine":{{"type":"command","command":"{MARKER}"}}}}"#),
        )
        .expect("sign-in");
        std::os::unix::fs::symlink(&sign_in, scene.path("config/settings.json")).expect("link");

        let file = scene.file_text("s1");

        assert!(file.get("statusLine").is_none());
        assert_eq!(scene.files.status_line_reason("s1"), None);
        assert!(!file.to_string().contains(MARKER));
        let log = std::fs::read_to_string(&scene.log_path).unwrap_or_default();
        assert!(!log.contains(MARKER));
    }

    #[test]
    fn invalid_json_with_a_marker_leaves_the_marker_in_no_log_line() {
        let scene = Scene::new(true);
        std::fs::write(scene.path("config/settings.json"), format!("{{{MARKER}")).expect("file");

        let file = scene.file_text("s1");

        assert!(file.get("statusLine").is_none());
        let log = std::fs::read_to_string(&scene.log_path).unwrap_or_default();
        assert!(!log.contains(MARKER));
    }

    #[test]
    fn a_change_of_the_user_line_after_activate_leaves_the_session_file_unchanged() {
        let scene = Scene::new(true);
        std::fs::write(scene.path("config/settings.json"), PERSON_LINE).expect("settings");
        let before = scene.file_text("s1");

        std::fs::write(
            scene.path("config/settings.json"),
            r#"{"statusLine":{"type":"command","command":"echo changed"}}"#,
        )
        .expect("settings");

        let after: Value = serde_json::from_str(
            &std::fs::read_to_string(scene.path("hooks/s1.json")).expect("file"),
        )
        .expect("json");
        assert_eq!(before, after);
    }

    #[test]
    fn a_system_with_the_status_line_off_opens_no_settings_file_and_adds_no_line() {
        let scene = Scene::new(false);
        // A FIFO in the user file's place would block an open that is not
        // skipped; with the line off, nothing is opened.
        let status = std::process::Command::new("mkfifo")
            .arg(scene.path("config/settings.json"))
            .status()
            .expect("mkfifo");
        assert!(status.success());

        let file = scene.file_text("s1");

        assert!(file.get("statusLine").is_none());
        assert_eq!(
            scene.files.status_line_reason("s1"),
            Some(NoReading::StatusLineOffOnSystem)
        );
    }

    #[test]
    fn the_reason_goes_with_the_session_end() {
        let scene = Scene::new(false);
        scene.file_text("s1");

        scene.files.end(agent());

        assert_eq!(scene.files.status_line_reason("s1"), None);
    }
}
