// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::mpsc;
use std::time::Duration;

use serde_json::json;
use tempfile::TempDir;

use super::*;

const MARKER: &str = "sign-in marker words";
const COMMAND_LINE: &str = r#"{"statusLine":{"type":"command","command":"echo person"}}"#;
const OTHER_LINE: &str = r#"{"statusLine":{"type":"command","command":"echo other"}}"#;
const LONG_WAIT: Duration = Duration::from_secs(10);

/// A scratch home, configuration folder, and working folder.
struct Scene {
    root: TempDir,
}

impl Scene {
    fn new() -> Self {
        let scene = Self {
            root: tempfile::tempdir().expect("scratch folder"),
        };
        for folder in [scene.home(), scene.config(), scene.work()] {
            std::fs::create_dir_all(folder).expect("folder");
        }
        scene
    }

    fn home(&self) -> PathBuf {
        self.root.path().join("home")
    }

    fn config(&self) -> PathBuf {
        self.root.path().join("config")
    }

    fn work(&self) -> PathBuf {
        self.root.path().join("work")
    }

    fn environment(&self) -> Vec<(String, String)> {
        vec![
            ("HOME".to_owned(), self.home().display().to_string()),
            ("USERPROFILE".to_owned(), self.home().display().to_string()),
            (
                "CLAUDE_CONFIG_DIR".to_owned(),
                self.config().display().to_string(),
            ),
        ]
    }

    fn user_file(&self) -> PathBuf {
        self.config().join(SETTINGS_FILE)
    }

    fn project_file(&self, name: &str) -> PathBuf {
        let folder = self.work().join(PROJECT_SETTINGS_FOLDER);
        std::fs::create_dir_all(&folder).expect("project folder");
        folder.join(name)
    }

    fn managed_file(&self) -> PathBuf {
        self.root.path().join("managed").join(MANAGED_FILE)
    }

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().expect("parent")).expect("folder");
        std::fs::write(path, text).expect("file");
    }

    /// The outcome with the scratch managed file and drop-in folder, and the
    /// other configuration folders `known`.
    fn outcome(&self, known: &[PathBuf]) -> StatusLineOutcome {
        let mut places = places_for(true, &self.environment(), &self.work(), known);
        places.managed_files = vec![self.managed_file()];
        places.managed_folders = vec![
            self.root
                .path()
                .join("managed")
                .join(MANAGED_DROP_IN_FOLDER),
        ];
        within_a_limit(move || resolve_status_line(&places))
    }
}

/// Runs `work` on its own thread, so a blocking open fails the test instead
/// of hanging it.
fn within_a_limit<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(work());
    });
    receiver.recv_timeout(LONG_WAIT).expect("no blocking open")
}

fn person(command: &str) -> PersonStatusLine {
    PersonStatusLine {
        command: Some(command.to_owned()),
        ..PersonStatusLine::default()
    }
}

fn sign_in_text() -> String {
    format!(r#"{{"statusLine":{{"type":"command","command":"{MARKER}"}}}}"#)
}

fn assert_withheld(outcome: &StatusLineOutcome, reason: NoReading) {
    assert_eq!(outcome, &StatusLineOutcome::Withheld(reason));
    assert!(!format!("{outcome:?}").contains(MARKER));
}

#[test]
fn a_system_that_is_off_opens_no_file_and_gives_its_own_reason() {
    let scene = Scene::new();
    Scene::write(&scene.managed_file(), OTHER_LINE);
    Scene::write(&scene.project_file(SETTINGS_FILE), OTHER_LINE);
    Scene::write(&scene.user_file(), COMMAND_LINE);
    let mut places = places_for(false, &scene.environment(), &scene.work(), &[]);
    assert!(places.config_folder.is_none() && places.refused.is_empty());
    assert!(places.managed_files.is_empty() && places.managed_folders.is_empty());
    // Even with places filled in, an off system reads none of them.
    places.managed_files = vec![scene.managed_file()];
    places.config_folder = Some(scene.config());

    assert_withheld(
        &resolve_status_line(&places),
        NoReading::StatusLineOffOnSystem,
    );
}

#[test]
fn no_configuration_folder_leaves_the_line_to_the_person() {
    let scene = Scene::new();
    let mut places = places_for(true, &scene.environment(), &scene.work(), &[]);
    places.config_folder = None;
    places.managed_files = vec![scene.managed_file()];

    assert_eq!(
        resolve_status_line(&places),
        StatusLineOutcome::LeftToPerson
    );
}

#[test]
fn a_wsl_session_also_checks_the_windows_managed_folder() {
    let scene = Scene::new();
    let mut environment = scene.environment();
    environment.push((WSL_VARIABLE.to_owned(), "Ubuntu".to_owned()));

    let places = places_for(true, &environment, &scene.work(), &[]);

    let windows_file = Path::new(WSL_MANAGED_FOLDER).join(MANAGED_FILE);
    assert_eq!(
        places.managed_files.contains(&windows_file),
        cfg!(target_os = "linux")
    );
}

#[test]
fn a_person_command_over_the_limit_stays_the_persons_own_line() {
    let scene = Scene::new();
    let long_command = "x".repeat(MAX_PERSON_COMMAND_BYTES + 1);
    Scene::write(
        &scene.user_file(),
        &format!(r#"{{"statusLine":{{"type":"command","command":"{long_command}"}}}}"#),
    );

    assert_eq!(scene.outcome(&[]), StatusLineOutcome::LeftToPerson);
}

#[test]
fn the_outcomes_come_in_the_order_of_the_plan() {
    let scene = Scene::new();
    assert_eq!(
        scene.outcome(&[]),
        StatusLineOutcome::Add(PersonStatusLine::default())
    );

    Scene::write(&scene.user_file(), COMMAND_LINE);
    assert_eq!(
        scene.outcome(&[]),
        StatusLineOutcome::Add(person("echo person"))
    );

    Scene::write(&scene.user_file(), "{not json");
    assert_eq!(scene.outcome(&[]), StatusLineOutcome::LeftToPerson);

    Scene::write(&scene.project_file(SETTINGS_FILE), "{broken");
    assert_withheld(&scene.outcome(&[]), NoReading::ProjectSettingsUnreadable);

    Scene::write(&scene.project_file(LOCAL_SETTINGS_FILE), OTHER_LINE);
    assert_withheld(&scene.outcome(&[]), NoReading::ProjectStatusLine);

    Scene::write(&scene.managed_file(), OTHER_LINE);
    assert_withheld(&scene.outcome(&[]), NoReading::ManagedStatusLine);
}

#[test]
fn a_user_file_without_a_status_line_adds_the_helper_alone() {
    let scene = Scene::new();
    Scene::write(&scene.user_file(), r#"{"model":"x"}"#);
    assert_eq!(
        scene.outcome(&[]),
        StatusLineOutcome::Add(PersonStatusLine::default())
    );
}

#[test]
fn a_managed_file_that_cannot_be_read_counts_as_not_found() {
    let scene = Scene::new();
    Scene::write(&scene.managed_file(), "{broken");
    Scene::write(&scene.user_file(), COMMAND_LINE);
    assert_eq!(
        scene.outcome(&[]),
        StatusLineOutcome::Add(person("echo person"))
    );
}

#[test]
fn a_managed_drop_in_file_with_a_status_line_wins() {
    let scene = Scene::new();
    let drop_in = scene
        .root
        .path()
        .join("managed")
        .join(MANAGED_DROP_IN_FOLDER)
        .join("10-line.json");
    Scene::write(&drop_in, OTHER_LINE);
    assert_withheld(&scene.outcome(&[]), NoReading::ManagedStatusLine);
}

#[test]
fn a_byte_order_mark_is_removed_before_the_parse() {
    let scene = Scene::new();
    Scene::write(&scene.user_file(), &format!("\u{feff}{COMMAND_LINE}"));
    assert_eq!(
        scene.outcome(&[]),
        StatusLineOutcome::Add(person("echo person"))
    );
    Scene::write(
        &scene.project_file(SETTINGS_FILE),
        &format!("\u{feff}{OTHER_LINE}"),
    );
    assert_withheld(&scene.outcome(&[]), NoReading::ProjectStatusLine);
}

#[test]
fn invalid_json_with_a_marker_leaves_the_marker_nowhere() {
    let scene = Scene::new();
    Scene::write(
        &scene.project_file(SETTINGS_FILE),
        &format!(r#"{{"statusLine": {MARKER} "#),
    );
    Scene::write(&scene.user_file(), &format!("[\"{MARKER}\""));
    let outcome = scene.outcome(&[]);
    assert_withheld(&outcome, NoReading::ProjectSettingsUnreadable);
    assert!(matches!(
        parse_status_line(MARKER.as_bytes()),
        SettingsFile::Unusable
    ));
}

#[test]
fn a_project_file_that_is_not_an_object_is_unreadable() {
    let scene = Scene::new();
    Scene::write(&scene.project_file(LOCAL_SETTINGS_FILE), "[1, 2]");
    assert_withheld(&scene.outcome(&[]), NoReading::ProjectSettingsUnreadable);
}

#[test]
fn a_project_file_over_one_mebibyte_is_unreadable() {
    let scene = Scene::new();
    let filler = " ".repeat(2 * 1024 * 1024);
    Scene::write(&scene.project_file(SETTINGS_FILE), &format!("{{}}{filler}"));
    assert_withheld(&scene.outcome(&[]), NoReading::ProjectSettingsUnreadable);
}

#[test]
fn a_user_file_over_one_mebibyte_or_not_an_object_leaves_the_line_to_the_person() {
    let scene = Scene::new();
    let filler = " ".repeat(2 * 1024 * 1024);
    Scene::write(&scene.user_file(), &format!("{COMMAND_LINE}{filler}"));
    assert_eq!(scene.outcome(&[]), StatusLineOutcome::LeftToPerson);
    Scene::write(&scene.user_file(), r#""just text""#);
    assert_eq!(scene.outcome(&[]), StatusLineOutcome::LeftToPerson);
}

#[test]
fn a_user_status_line_that_is_not_a_command_object_is_left_to_the_person() {
    let scene = Scene::new();
    for line in [
        r#"{"statusLine":"echo x"}"#,
        r#"{"statusLine":null}"#,
        r#"{"statusLine":{"type":"text","command":"echo x"}}"#,
        r#"{"statusLine":{"type":"command"}}"#,
        r#"{"statusLine":{"type":"command","command":7}}"#,
    ] {
        Scene::write(&scene.user_file(), line);
        assert_eq!(
            scene.outcome(&[]),
            StatusLineOutcome::LeftToPerson,
            "{line}"
        );
    }
}

#[test]
fn optional_fields_are_copied_only_with_their_documented_types() {
    let scene = Scene::new();
    let good = json!({"statusLine": {
        "type": "command", "command": "echo x",
        "padding": 2, "refreshInterval": 5, "hideVimModeIndicator": true
    }});
    Scene::write(&scene.user_file(), &good.to_string());
    let StatusLineOutcome::Add(line) = scene.outcome(&[]) else {
        panic!("the helper is added");
    };
    assert_eq!(line.padding, Some(Number::from(2)));
    assert_eq!(line.refresh_interval, Some(Number::from(5)));
    assert_eq!(line.hide_vim_mode_indicator, Some(true));

    let bad = json!({"statusLine": {
        "type": "command", "command": "echo x",
        "padding": "2", "refreshInterval": 0.5, "hideVimModeIndicator": "yes"
    }});
    Scene::write(&scene.user_file(), &bad.to_string());
    assert_eq!(scene.outcome(&[]), StatusLineOutcome::Add(person("echo x")));
}

#[cfg(unix)]
mod links {
    use std::os::unix::fs::symlink;
    use std::process::Command;

    use super::*;

    fn fifo(path: &Path) {
        let status = Command::new("mkfifo").arg(path).status().expect("mkfifo");
        assert!(status.success());
    }

    fn sign_in_file(scene: &Scene) -> PathBuf {
        let path = scene.config().join(SIGN_IN_FILE);
        Scene::write(&path, &sign_in_text());
        path
    }

    #[test]
    fn a_project_file_that_is_a_fifo_a_device_link_or_a_link_to_a_sign_in_file_is_unreadable() {
        let scene = Scene::new();
        let sign_in = sign_in_file(&scene);
        let file = scene.project_file(LOCAL_SETTINGS_FILE);

        fifo(&file);
        assert_withheld(&scene.outcome(&[]), NoReading::ProjectSettingsUnreadable);
        std::fs::remove_file(&file).expect("remove");

        symlink("/dev/zero", &file).expect("link");
        assert_withheld(&scene.outcome(&[]), NoReading::ProjectSettingsUnreadable);
        std::fs::remove_file(&file).expect("remove");

        symlink(&sign_in, &file).expect("link");
        assert_withheld(&scene.outcome(&[]), NoReading::ProjectSettingsUnreadable);
        std::fs::remove_file(&file).expect("remove");

        std::fs::hard_link(&sign_in, &file).expect("hard link");
        assert_withheld(&scene.outcome(&[]), NoReading::ProjectSettingsUnreadable);
    }

    #[test]
    fn a_project_settings_folder_that_is_a_link_is_unreadable() {
        let scene = Scene::new();
        let real = scene.root.path().join("real-claude");
        Scene::write(&real.join(SETTINGS_FILE), &sign_in_text());
        symlink(&real, scene.work().join(PROJECT_SETTINGS_FOLDER)).expect("link");
        assert_withheld(&scene.outcome(&[]), NoReading::ProjectSettingsUnreadable);
    }

    #[test]
    fn a_user_file_that_is_a_link_to_a_regular_file_is_read() {
        let scene = Scene::new();
        let real = scene.root.path().join("dotfiles").join("settings.json");
        Scene::write(&real, COMMAND_LINE);
        symlink(&real, scene.user_file()).expect("link");
        assert_eq!(
            scene.outcome(&[]),
            StatusLineOutcome::Add(person("echo person"))
        );
    }

    #[test]
    fn a_user_file_with_a_second_hard_link_is_left_to_the_person() {
        let scene = Scene::new();
        Scene::write(&scene.user_file(), COMMAND_LINE);
        std::fs::hard_link(scene.user_file(), scene.root.path().join("copy.json")).expect("link");
        assert_eq!(scene.outcome(&[]), StatusLineOutcome::LeftToPerson);
    }

    #[test]
    fn a_user_file_linked_to_a_sign_in_or_account_file_is_left_to_the_person() {
        let scene = Scene::new();
        let other_folder = scene.root.path().join("other-config");
        let others = [
            sign_in_file(&scene),
            scene.config().join(ACCOUNT_FILE),
            scene.home().join(ACCOUNT_FILE),
            other_folder.join(SIGN_IN_FILE),
        ];
        for target in &others {
            Scene::write(target, &sign_in_text());
        }
        for target in &others {
            for hard in [false, true] {
                let _ = std::fs::remove_file(scene.user_file());
                if hard {
                    std::fs::hard_link(target, scene.user_file()).expect("hard link");
                } else {
                    symlink(target, scene.user_file()).expect("link");
                }
                let outcome = scene.outcome(std::slice::from_ref(&other_folder));
                assert_eq!(
                    outcome,
                    StatusLineOutcome::LeftToPerson,
                    "{target:?} {hard}"
                );
            }
        }
    }

    #[test]
    fn a_user_file_linked_to_an_unknown_backup_account_file_is_left_to_the_person() {
        let scene = Scene::new();
        let backup = scene
            .config()
            .join("backups")
            .join(".claude.json.backup.1700");
        Scene::write(&backup, &sign_in_text());
        symlink(&backup, scene.user_file()).expect("link");
        assert_eq!(scene.outcome(&[]), StatusLineOutcome::LeftToPerson);
    }

    #[test]
    fn a_user_file_that_is_a_fifo_or_a_device_link_is_left_to_the_person() {
        let scene = Scene::new();
        fifo(&scene.user_file());
        assert_eq!(scene.outcome(&[]), StatusLineOutcome::LeftToPerson);
        std::fs::remove_file(scene.user_file()).expect("remove");
        symlink("/dev/zero", scene.user_file()).expect("link");
        assert_eq!(scene.outcome(&[]), StatusLineOutcome::LeftToPerson);
    }
}
