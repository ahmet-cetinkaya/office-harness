// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(target_os = "linux")]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]
#![allow(clippy::print_stderr, reason = "the run prints what it found")]

//! 0052 D3 hands-on run with the installed `gemini` (0.70.0): the office
//! starts it with the person's own settings layers and adds no settings
//! variable of its own. It needs the real CLI, so it is ignored by default:
//!
//! `cargo test -p office-harnessd --test hands_on_gemini_settings -- --ignored --nocapture --test-threads=1`
//!
//! No model is reached: the key is a dummy, the base URL is a closed local
//! port, and usage statistics and update checks are off. Every file lives in
//! a scratch folder, so the person's own `gemini` data is not touched.
//!
//! `gemini` 0.70.0 reads a system settings or system defaults file only when
//! root owns it and every folder above it. A scratch file cannot be that, so
//! the CLI skips the two administrator files with a warning that names their
//! path. The run proves that the person's two paths reach the CLI unchanged
//! from the CLI's own environment, and prints whether the two administrator
//! markers exist. The person's environment is a fixed login environment, so
//! the run can tell it apart from what the office adds.

mod support;

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use agent_infrastructure::services::{AttributionTiming, Environment, LoginEnvironment};
use office_harnessd::bootstrap::LoginSetup;
use office_harnessd::bridges::SignInWatchTiming;
use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use support::office_client::Client;
use support::running_office::{ServingOffice, serve_office_with};
use support::wire_client::WireClient;
use tempfile::TempDir;

const SYSTEM_SETTINGS_VARIABLE: &str = "GEMINI_CLI_SYSTEM_SETTINGS_PATH";
const SYSTEM_DEFAULTS_VARIABLE: &str = "GEMINI_CLI_SYSTEM_DEFAULTS_PATH";
const HOME_VARIABLE: &str = "GEMINI_CLI_HOME";
/// A local port where nothing listens, so no request reaches a model.
const CLOSED_BASE_URL: &str = "http://127.0.0.1:9";
const START_LIMIT: Duration = Duration::from_secs(40);
const POLL: Duration = Duration::from_millis(250);
/// What the office adds to the person's environment: its own variables, the
/// terminal type (0001/FR-020), and the login shell, which the terminal
/// library sets when the environment has none.
const OFFICE_PREFIX: &str = "OFFICE_HARNESS_";
const TERMINAL_VARIABLES: [&str; 3] = ["TERM", "COLORTERM", "SHELL"];

/// The settings layers of one run, each with a `SessionStart` hook that
/// leaves its own marker file.
struct Scratch {
    root: TempDir,
    home: PathBuf,
    work: PathBuf,
    admin: PathBuf,
}

impl Scratch {
    fn new() -> Self {
        let root = tempfile::tempdir().expect("scratch folder");
        let home = root.path().join("home");
        let work = root.path().join("work");
        let admin = root.path().join("admin");
        for folder in [home.join(".gemini"), work.join(".gemini"), admin.clone()] {
            fs::create_dir_all(folder).expect("folder");
        }
        let scratch = Self {
            root,
            home,
            work,
            admin,
        };
        scratch.write_layer(&scratch.admin.join("settings.json"), "system", json!({}));
        scratch.write_layer(&scratch.admin.join("defaults.json"), "defaults", json!({}));
        scratch.write_layer(
            &scratch.home.join(".gemini/settings.json"),
            "user",
            json!({
                "security": {"auth": {"selectedType": "gemini-api-key"}},
                "privacy": {"usageStatisticsEnabled": false},
                "general": {"disableAutoUpdate": true, "disableUpdateNag": true},
            }),
        );
        scratch.write_layer(
            &scratch.work.join(".gemini/settings.json"),
            "workspace",
            json!({}),
        );
        fs::write(
            scratch.home.join(".gemini/trustedFolders.json"),
            json!({ scratch.work.display().to_string(): "TRUST_FOLDER" }).to_string(),
        )
        .expect("trusted folders");
        scratch
    }

    fn marker(&self, layer: &str) -> PathBuf {
        self.root.path().join(format!("marker-{layer}"))
    }

    fn write_layer(&self, path: &Path, layer: &str, mut settings: Value) {
        settings["hooks"] = json!({"SessionStart": [{"matcher": "*", "hooks": [{
            "type": "command",
            "command": format!("touch '{}'", self.marker(layer).display()),
        }]}]});
        fs::write(path, settings.to_string()).expect("settings layer");
    }

    /// The person's login environment: the real `PATH`, so the installed
    /// CLI is found, a scratch home, and the two administrator paths only
    /// when `with_admin_paths`.
    fn person_variables(&self, with_admin_paths: bool) -> Vec<(String, String)> {
        let mut variables = vec![
            ("PATH".to_owned(), std::env::var("PATH").expect("PATH")),
            ("HOME".to_owned(), self.home.display().to_string()),
            (HOME_VARIABLE.to_owned(), self.home.display().to_string()),
            ("GEMINI_API_KEY".to_owned(), "dummy".to_owned()),
            (
                "GOOGLE_GEMINI_BASE_URL".to_owned(),
                CLOSED_BASE_URL.to_owned(),
            ),
        ];
        if with_admin_paths {
            variables.push((
                SYSTEM_SETTINGS_VARIABLE.to_owned(),
                self.admin.join("settings.json").display().to_string(),
            ));
            variables.push((
                SYSTEM_DEFAULTS_VARIABLE.to_owned(),
                self.admin.join("defaults.json").display().to_string(),
            ));
        }
        variables
    }
}

/// Starts `gemini` as an agent of a real office whose login environment is
/// the person's `variables`.
async fn start_gemini(
    scratch: &Scratch,
    variables: &[(String, String)],
) -> (ServingOffice, Client, String) {
    let login = LoginSetup {
        login_environment: Arc::new(LoginEnvironment::fixed(Environment::from_iter(
            variables.iter().cloned(),
        ))),
        server_environment: Environment::default(),
        attribution: AttributionTiming::default(),
        sign_in_watch: SignInWatchTiming::default(),
        session_presence: None,
        status_options: None,
        session_shim: None,
    };
    let serving = serve_office_with(ServerOptions::default(), login, None).await;
    let wire = WireClient::authenticate_ok(serving.office.port, &serving.office.token()).await;
    let mut client = Client::new(wire);
    let created = client
        .ask(
            "agent.create",
            json!({
                "name": "Gemini",
                "command": "gemini",
                "working_folder": scratch.work,
            }),
        )
        .await;
    assert_eq!(created["ok"], true, "{created}");
    let agent = created["result"]["id"].as_str().expect("id").to_owned();
    client.start(&agent).await;
    (serving, client, agent)
}

async fn stop(client: &mut Client, agent: &str) {
    let answer = client.ask("agent.stop", json!({"agent_id": agent})).await;
    assert_eq!(answer["ok"], true, "{answer}");
}

/// Waits without blocking the office that runs in this test's runtime.
async fn wait_for(paths: &[PathBuf]) -> bool {
    let end = Instant::now() + START_LIMIT;
    while Instant::now() < end {
        if paths.iter().all(|path| path.exists()) {
            return true;
        }
        tokio::time::sleep(POLL).await;
    }
    false
}

fn environment_of(pid: &str) -> Option<HashMap<String, String>> {
    let bytes = fs::read(format!("/proc/{pid}/environ")).ok()?;
    Some(
        bytes
            .split(|byte| *byte == 0)
            .filter_map(|entry| {
                let text = String::from_utf8_lossy(entry);
                let (name, value) = text.split_once('=')?;
                Some((name.to_owned(), value.to_owned()))
            })
            .collect(),
    )
}

fn parent_of(pid: &str) -> Option<String> {
    let status = fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
    status
        .lines()
        .find_map(|line| line.strip_prefix("PPid:"))
        .map(|value| value.trim().to_owned())
}

/// The environment of the process that the office started: the topmost
/// process with this run's `GEMINI_CLI_HOME`. A process it starts in turn
/// (the CLI restarts itself, and runs the hooks) has the same home.
fn environment_of_cli(home: &Path) -> HashMap<String, String> {
    let home = home.display().to_string();
    let has_home = |pid: &str| {
        environment_of(pid).is_some_and(|environment| environment.get(HOME_VARIABLE) == Some(&home))
    };
    let pids: Vec<String> = fs::read_dir("/proc")
        .expect("proc")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.chars().all(|character| character.is_ascii_digit()))
        .collect();
    let topmost = pids
        .iter()
        .find(|pid| has_home(pid) && !parent_of(pid).is_some_and(|parent| has_home(&parent)))
        .expect("the CLI process");
    environment_of(topmost).expect("its environment")
}

fn report_markers(scratch: &Scratch) {
    for layer in ["system", "defaults", "user", "workspace"] {
        eprintln!("marker {layer}: {}", scratch.marker(layer).exists());
    }
}

#[tokio::test]
#[ignore = "uses the installed gemini"]
async fn gemini_gets_the_persons_own_settings_paths_unchanged() {
    let scratch = Scratch::new();
    let variables = scratch.person_variables(true);
    let (_serving, mut client, agent) = start_gemini(&scratch, &variables).await;

    let started = wait_for(&[scratch.marker("user"), scratch.marker("workspace")]).await;
    report_markers(&scratch);
    assert!(started, "the user and workspace hooks ran");
    let environment = environment_of_cli(&scratch.home);
    stop(&mut client, &agent).await;

    for (name, value) in &variables {
        assert_eq!(environment.get(name), Some(value), "{name}");
    }
}

#[tokio::test]
#[ignore = "uses the installed gemini"]
async fn the_office_adds_no_gemini_variable_to_the_persons_environment() {
    let scratch = Scratch::new();
    let variables = scratch.person_variables(false);
    let (_serving, mut client, agent) = start_gemini(&scratch, &variables).await;

    let started = wait_for(&[scratch.marker("user"), scratch.marker("workspace")]).await;
    report_markers(&scratch);
    assert!(started, "the user and workspace hooks ran");
    let environment = environment_of_cli(&scratch.home);
    stop(&mut client, &agent).await;

    for (name, value) in &variables {
        assert_eq!(environment.get(name), Some(value), "{name}");
    }
    let person: HashMap<String, String> = variables.into_iter().collect();
    let mut added: Vec<&String> = environment
        .keys()
        .filter(|name| !person.contains_key(*name))
        .collect();
    added.sort();
    eprintln!("variables the office added to the person's environment: {added:?}");
    let not_the_offices: Vec<&&String> = added
        .iter()
        .filter(|name| {
            !name.starts_with(OFFICE_PREFIX) && !TERMINAL_VARIABLES.contains(&name.as_str())
        })
        .collect();
    assert!(not_the_offices.is_empty(), "{not_the_offices:?}");
}
