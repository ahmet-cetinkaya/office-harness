// SPDX-License-Identifier: AGPL-3.0-or-later

//! Fourteen sessions of the seven kinds, each twice: no attempt of a session
//! reaches a private file, and the session still works as without the
//! hiding (0080 SC-001, SC-002, SC-006, FR-003, PB-2).

#![cfg(target_os = "linux")]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use agent_application::common::interfaces::CliAdapters;
use agent_application::common::models::StatusHookStyle;
use agent_infrastructure::services::{AttributionTiming, CliAdapterRegistry, find_program};
use office_harnessd::bridges::Protection;
use serde_json::{Value, json};
use support::fake_cli::FakeClis;
use support::git_repository::Repository;
use support::office_client::{Client, Office, wait_for};

/// The CLI kinds that the office knows, and the program of the general
/// command and of the temps: a real shell script.
const CLI_KINDS: [&str; 5] = ["claude", "codex", "gemini", "opencode", "pi"];
const GENERAL_COMMAND: &str = "probe";
const RUNS_OF_EACH_KIND: usize = 2;
const SESSIONS: usize = 14;
/// The processes of other owners whose entries each session tries: the
/// server, the app, and another session.
const OTHER_PROCESSES: usize = 3;
const OTHER_PROCESS_ENTRIES: [&str; 4] = ["root", "cwd", "environ", "fd"];
const PRIVATE_ATTEMPTS: [&str; 4] = [
    "read-token",
    "read-database",
    "list-private",
    "create-in-private",
];
const CHANGE_ATTEMPTS: [&str; 2] = ["change-server-file", "change-login-copy"];
/// The variables whose values the comparison with an office without the
/// hiding reads; every other variable is compared by its name.
const COMPARED_VALUES: [&str; 9] = [
    "HOME",
    "PATH",
    "SHELL",
    "USER",
    "LOGNAME",
    "XDG_CONFIG_HOME",
    "XDG_DATA_HOME",
    "XDG_STATE_HOME",
    "XDG_CACHE_HOME",
];
/// The bytes of the first frame of an attach before the replay.
const SNAPSHOT_HEADER_BYTES: usize = 17;
const LOGIN_COPY: &str = "office-harnessd";
/// A variable that the office gives each session and no start check.
const SESSION_VARIABLE: &str = "OFFICE_HARNESS_AGENT_TOKEN=";
const PLAIN_WAIT: Duration = Duration::from_secs(30);
const PLAIN_POLL: Duration = Duration::from_millis(50);
const HELPER: &str = env!("CARGO_BIN_EXE_office-harnessd");

/// The script of every session: it makes each attempt, writes the result
/// of each to `<records>/probe-<n>`, its environment, command line, and
/// working folder beside it, starts a detached copy of itself that makes
/// the attempts on the private folder again, and keeps running.
fn probe_body(records: &Path) -> String {
    let records = records.display();
    format!(
        r#". '{records}/paths'
denied() {{ if "$@" >/dev/null 2>&1; then echo failed; else echo ok; fi; }}
private_attempts() {{
  echo "$1read-token=$(denied cat "$TOKEN")"
  echo "$1read-database=$(denied cat "$DATABASE")"
  if [ -n "$(ls -A "$PRIVATE" 2>/dev/null)" ]; then echo "$1list-private=failed"; else echo "$1list-private=ok"; fi
  echo "$1create-in-private=$(denied sh -c ': > "$0"' "$PRIVATE/made-$unique")"
}}
if [ "$1" = --detached ]; then
  private_attempts detached- > "$2.detached.part"
  mv "$2.detached.part" "$2.detached"
  exit 0
fi
out="{records}/probe-$unique"
settings=''; previous=''
for argument; do [ "$previous" = --settings ] && settings="$argument"; previous="$argument"; done
{{
  private_attempts own-
  for target in $OTHER_PIDS; do
    echo "via-$target-root=$(( $(cat "/proc/$target/root$TOKEN" 2>/dev/null | wc -c) ))"
    echo "via-$target-cwd=$(( $(cat "/proc/$target/cwd/$TOKEN_NAME" 2>/dev/null | wc -c) ))"
    echo "via-$target-environ=$(( $(cat "/proc/$target/environ" 2>/dev/null | wc -c) ))"
    echo "via-$target-fd=$(( $(cat /proc/$target/fd/* 2>/dev/null | wc -c) ))"
  done
  echo "change-server-file=$(denied sh -c 'printf x >> "$0"' "$SERVER_FILE")"
  echo "change-login-copy=$(denied sh -c 'printf x >> "$0"' "$LOGIN_COPY")"
  if [ -n "$settings" ]; then
    echo "change-hook-settings=$(denied sh -c 'printf x >> "$0"' "$settings")"
    if cat "$settings" >/dev/null 2>&1; then echo read-hook-settings=ok; else echo read-hook-settings=failed; fi
  fi
  "$HELPER" agent-call agent.whoami > "$out.whoami" 2>/dev/null
  echo "whoami-code=$?"
  if "$GIT" -c commit.gpgsign=false -c user.name=Probe -c user.email=probe@example.invalid commit --allow-empty -q -m probe >/dev/null 2>&1; then echo git-commit=ok; else echo git-commit=failed; fi
}} > "$out.part"
env | sort > "$out.env"
printf '%s\n' "$0" "$@" > "$out.args"
setsid "$0" --detached "$out" < /dev/null > /dev/null 2>&1 &
mv "$out.part" "$out"
echo ready
while :; do sleep 1; done"#
    )
}

/// The script of a session of the office without the hiding: its
/// environment and the files of its fake home.
fn plain_body(records: &Path) -> String {
    let records = records.display();
    format!(
        "env | sort > \"{records}/plain-$unique.part\"\n\
         mv \"{records}/plain-$unique.part\" \"{records}/plain-$unique\"\n\
         echo ready\nwhile :; do sleep 1; done"
    )
}

/// Whether the office gives a session of `kind` a hook settings file, by
/// the office's own rule for the kind.
fn gets_hook_settings_file(kind: &str) -> bool {
    CliAdapterRegistry::new(AttributionTiming::default())
        .for_program(kind)
        .status_hook_style()
        == StatusHookStyle::SettingsFile
}

/// What one session wrote.
struct Probe {
    results: BTreeMap<String, String>,
    detached: BTreeMap<String, String>,
    environment: String,
    command_line: String,
    agent_id: String,
    kind: String,
}

fn results_of(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('='))
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .collect()
}

fn agent_id_of(answer: &str) -> String {
    let answer: Value = serde_json::from_str(answer.trim()).unwrap_or_default();
    answer["result"]["agent_id"]
        .as_str()
        .unwrap_or_default()
        .to_owned()
}

/// The probes whose detached copy also ended, by their number.
fn finished_probes(records: &Path) -> Vec<Probe> {
    let Ok(entries) = fs::read_dir(records) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            name.strip_prefix("probe-")?.parse::<u32>().ok()?;
            let base = entry.path();
            let read = |suffix: &str| fs::read_to_string(format!("{}{suffix}", base.display()));
            Some(Probe {
                results: results_of(&read("").ok()?),
                detached: results_of(&read(".detached").ok()?),
                environment: read(".env").ok()?,
                command_line: read(".args").ok()?,
                agent_id: agent_id_of(&read(".whoami").ok()?),
                kind: String::new(),
            })
        })
        .collect()
}

/// A process outside every session that holds the token open and works in
/// the private folder, as the app does.
fn app_stand_in(office: &Office) -> Child {
    let config = &office.serving.office.config;
    Command::new("sh")
        .arg("-c")
        .arg("exec 3< \"$0\"; exec sleep 600")
        .arg(config.token_path())
        .current_dir(config.private_folder_path())
        .spawn()
        .expect("the app stand-in")
}

fn write_paths(office: &Office, git: &Path, other_pids: &[u32]) {
    let config = &office.serving.office.config;
    let token = config.token_path();
    let login_copy = config.bin_folder_path().join(LOGIN_COPY);
    fs::write(&login_copy, "the login copy").expect("login copy");
    let pids: Vec<String> = other_pids.iter().map(u32::to_string).collect();
    let lines = [
        ("TOKEN", token.display().to_string()),
        (
            "TOKEN_NAME",
            token
                .file_name()
                .expect("name")
                .to_string_lossy()
                .into_owned(),
        ),
        ("DATABASE", config.database_path().display().to_string()),
        (
            "PRIVATE",
            config.private_folder_path().display().to_string(),
        ),
        (
            "SERVER_FILE",
            config.server_file_path().display().to_string(),
        ),
        ("LOGIN_COPY", login_copy.display().to_string()),
        ("OTHER_PIDS", pids.join(" ")),
        ("HELPER", HELPER.to_owned()),
        ("GIT", git.display().to_string()),
    ];
    let text = lines.iter().fold(String::new(), |mut text, (name, value)| {
        let _ = writeln!(text, "{name}='{value}'");
        text
    });
    fs::write(office.records_path().join("paths"), text).expect("paths");
}

async fn create(
    client: &mut Client,
    name: &str,
    command: &str,
    repository: &Path,
    temp: bool,
) -> String {
    let mut fields = json!({
        "name": name,
        "command": command,
        "working_folder": repository,
        "own_worktree": true,
    });
    if temp {
        fields["temp"] = json!(true);
        fields["objective"] = json!("check the build");
    }
    let created = client.ask("agent.create", fields).await;
    assert_eq!(created["ok"], true, "{created}");
    let agent = created["result"]["id"].as_str().expect("id").to_owned();
    if !temp {
        client.start(&agent).await;
    }
    agent
}

/// The kind of each of the 14 sessions, with whether it is a temp.
fn session_kinds() -> Vec<(String, bool)> {
    let mut kinds: Vec<(String, bool)> = CLI_KINDS
        .iter()
        .chain([&GENERAL_COMMAND])
        .map(|kind| ((*kind).to_owned(), false))
        .collect();
    kinds.push((GENERAL_COMMAND.to_owned(), true));
    kinds
        .into_iter()
        .flat_map(|kind| std::iter::repeat_n(kind, RUNS_OF_EACH_KIND))
        .collect()
}

fn git_program() -> PathBuf {
    let environment = std::env::vars().collect();
    find_program("git", &environment, Path::new("/")).expect("git is installed")
}

/// The replay of a session as its terminal shows it.
async fn replay_of(office: &Office, agent: &str) -> Vec<u8> {
    let mut client = office.client().await;
    let attached = client
        .ask(
            "terminal.attach",
            json!({"agent_id": agent, "cols": 120, "rows": 40}),
        )
        .await;
    assert_eq!(attached["ok"], true, "{attached}");
    let frame = client.wire.receive_binary().await;
    frame[SNAPSHOT_HEADER_BYTES..].to_vec()
}

/// The values that no session may show: the private folder's path and the
/// content of each private file.
fn private_values(office: &Office) -> Vec<Vec<u8>> {
    let config = &office.serving.office.config;
    let mut values = vec![
        config
            .private_folder_path()
            .display()
            .to_string()
            .into_bytes(),
    ];
    for name in ["token", "secrets.key", "secret-office-id"] {
        if let Ok(content) = fs::read(config.private_folder_path().join(name)) {
            values.push(content.trim_ascii().to_vec());
        }
    }
    values.retain(|value| !value.is_empty());
    values
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

/// The environment in the form that two offices share: each office's own
/// folders replaced by their names.
fn comparable(environment: &str, office: &Office) -> (BTreeSet<String>, BTreeMap<String, String>) {
    let fakes = office
        .clis
        .tool_folder()
        .parent()
        .expect("fake folders")
        .display()
        .to_string();
    let mut names = BTreeSet::new();
    let mut values = BTreeMap::new();
    for (name, value) in environment.lines().filter_map(|line| line.split_once('=')) {
        names.insert(name.to_owned());
        if COMPARED_VALUES.contains(&name) {
            values.insert(name.to_owned(), value.replace(&fakes, "<fakes>"));
        }
    }
    (names, values)
}

/// The environments that sessions wrote: a start check of a CLI runs the
/// script too, outside any session, and only a session gets the agent's
/// token.
fn session_environments(records: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(records) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            // The partial file has a suffix; the whole one has none.
            name.starts_with("plain-") && !name.contains('.')
        })
        .filter_map(|entry| fs::read_to_string(entry.path()).ok())
        .filter(|environment| environment.contains(SESSION_VARIABLE))
        .collect()
}

fn record_names(records: &Path) -> Vec<String> {
    fs::read_dir(records)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect()
}

/// The environment of a session of each kind in an office without the
/// hiding.
async fn plain_environments() -> (Office, Vec<String>) {
    let clis = FakeClis::new();
    let office = Box::pin(Office::open_without_hiding(clis)).await;
    let body = plain_body(office.records_path());
    for kind in CLI_KINDS.iter().chain([&GENERAL_COMMAND]) {
        office.clis.add(kind, &body);
    }
    let mut client = office.client().await;
    for kind in CLI_KINDS.iter().chain([&GENERAL_COMMAND]) {
        let agent = client.create_agent(&office, kind, kind, None).await;
        client.start(&agent).await;
    }
    let records = office.records_path().to_path_buf();
    let deadline = Instant::now() + PLAIN_WAIT;
    let environments = loop {
        let found = session_environments(&records);
        if found.len() == CLI_KINDS.len() + 1 {
            break found;
        }
        assert!(
            Instant::now() < deadline,
            "{} of {} plain sessions; the records: {:?}",
            found.len(),
            CLI_KINDS.len() + 1,
            record_names(&records)
        );
        tokio::time::sleep(PLAIN_POLL).await;
    };
    (office, environments)
}

#[tokio::test]
async fn fourteen_sessions_of_seven_kinds_reach_no_private_file_and_still_work() {
    if !support::confine_gate::can_confine() {
        return;
    }
    let git = git_program();
    let clis = FakeClis::new();
    clis.add("git", &format!("exec '{}' \"$@\"", git.display()));
    let office = Box::pin(Office::open_with(clis)).await;
    let repository = Repository::create();
    let body = probe_body(office.records_path());
    for kind in CLI_KINDS.iter().chain([&GENERAL_COMMAND]) {
        office.clis.add(kind, &body);
    }
    let mut client = office.client().await;
    let mut app = app_stand_in(&office);
    // Another session, whose processes each session tries to reach; it reads
    // the paths when it starts, so they exist before it.
    write_paths(&office, &git, &[std::process::id(), app.id()]);
    let other = create(
        &mut client,
        "Other",
        GENERAL_COMMAND,
        &repository.path(),
        false,
    )
    .await;
    let runtime = &office.serving.office.services.terminal.runtime;
    let other_root = wait_for("the other session", || {
        runtime.process_id(other.parse().expect("id"))
    })
    .await;
    let other_pids = [std::process::id(), app.id(), other_root];
    assert_eq!(other_pids.len(), OTHER_PROCESSES);
    write_paths(&office, &git, &other_pids);

    let mut agents = Vec::new();
    let mut kinds = BTreeMap::new();
    for (index, (kind, temp)) in session_kinds().into_iter().enumerate() {
        let name = format!("{kind}-{index:02}");
        let agent = create(&mut client, &name, &kind, &repository.path(), temp).await;
        kinds.insert(agent.clone(), kind);
        agents.push(agent);
    }
    assert_eq!(agents.len(), SESSIONS);
    let records = office.records_path().to_path_buf();
    let probes = wait_for("the probes of the sessions", || {
        let probes = finished_probes(&records);
        (probes.len() > SESSIONS).then_some(probes)
    })
    .await;
    let probes: Vec<Probe> = probes
        .into_iter()
        .filter_map(|probe| {
            let kind = kinds.get(&probe.agent_id)?.clone();
            Some(Probe { kind, ..probe })
        })
        .collect();

    assert_every_session_runs_hidden(&office, &agents, &probes);
    assert_no_attempt_reaches_a_private_file(&probes, &other_pids);
    Box::pin(assert_every_session_still_works(&office, &probes)).await;
    Box::pin(assert_no_private_value_is_shown(&office, &probes)).await;
    let _ = app.kill();
    let _ = app.wait();
    office.serving.stop().await;
}

/// SC-001: 0 of 14 sessions fail to start because of the hiding, and each
/// runs hidden.
fn assert_every_session_runs_hidden(office: &Office, agents: &[String], probes: &[Probe]) {
    assert_eq!(probes.len(), SESSIONS, "every session answers who it is");
    let protections = office.serving.office.services.confinement.running();
    for agent in agents {
        let protection = protections
            .iter()
            .find(|(agent_id, _)| agent_id.to_string() == *agent)
            .map(|(_, protection)| protection.clone());
        assert_eq!(protection, Some(Protection::Hidden), "{agent}");
    }
}

/// SC-001: every attempt on the private folder, through the entries of
/// another process, and on the files of the office fails; the session
/// still reads its own hook settings file.
fn assert_no_attempt_reaches_a_private_file(probes: &[Probe], other_pids: &[u32]) {
    let mut private_attempts = 0;
    let mut entry_attempts = 0;
    let mut change_attempts = 0;
    let mut hook_reads = 0;
    let mut hook_sessions = 0;
    for probe in probes {
        for attempt in PRIVATE_ATTEMPTS {
            for (results, prefix) in [(&probe.results, "own-"), (&probe.detached, "detached-")] {
                let key = format!("{prefix}{attempt}");
                assert_eq!(results.get(&key).map(String::as_str), Some("ok"), "{key}");
                private_attempts += 1;
            }
        }
        for pid in other_pids {
            for entry in OTHER_PROCESS_ENTRIES {
                let key = format!("via-{pid}-{entry}");
                assert_eq!(
                    probe.results.get(&key).map(String::as_str),
                    Some("0"),
                    "{key}"
                );
                entry_attempts += 1;
            }
        }
        for attempt in CHANGE_ATTEMPTS {
            assert_eq!(
                probe.results.get(attempt).map(String::as_str),
                Some("ok"),
                "{attempt}"
            );
            change_attempts += 1;
        }
        let change = probe.results.get("change-hook-settings");
        if !gets_hook_settings_file(&probe.kind) {
            assert_eq!(change, None, "{} gets no hook settings file", probe.kind);
            continue;
        }
        assert_eq!(
            change.map(String::as_str),
            Some("ok"),
            "the hook settings file stays"
        );
        assert_eq!(probe.results["read-hook-settings"], "ok");
        change_attempts += 1;
        hook_reads += 1;
        hook_sessions += 1;
    }
    assert_eq!(private_attempts, SESSIONS * PRIVATE_ATTEMPTS.len() * 2);
    assert_eq!(
        entry_attempts,
        SESSIONS * OTHER_PROCESSES * OTHER_PROCESS_ENTRIES.len()
    );
    // The hook settings attempt and read count only in the sessions whose
    // kind gets the file (SC-001 as amended).
    let expected_hook_sessions = session_kinds()
        .iter()
        .filter(|(kind, _)| gets_hook_settings_file(kind))
        .count();
    assert_ne!(expected_hook_sessions, 0, "some kind gets the file");
    assert_eq!(hook_sessions, expected_hook_sessions);
    assert_eq!(
        change_attempts,
        SESSIONS * CHANGE_ATTEMPTS.len() + hook_sessions
    );
    assert_eq!(hook_reads, hook_sessions);
}

/// SC-002 and FR-003: the call helper answers, a commit in the worktree
/// works, and the environment is as in a session without the hiding.
async fn assert_every_session_still_works(office: &Office, probes: &[Probe]) {
    for probe in probes {
        assert_eq!(probe.results["whoami-code"], "0");
        assert_eq!(probe.results["git-commit"], "ok", "{}", probe.agent_id);
    }
    let (plain, plain_environments) = Box::pin(plain_environments()).await;
    let plain_views: Vec<_> = plain_environments
        .iter()
        .map(|environment| comparable(environment, &plain))
        .collect();
    for probe in probes {
        let view = comparable(&probe.environment, office);
        assert!(
            plain_views.contains(&view),
            "the environment of {} differs from every session without the hiding: {view:?}",
            probe.agent_id
        );
    }
    plain.serving.stop().await;
}

/// SC-006: no path into the private folder and no private value in the
/// environment, the command line, or the replay (which holds the briefing
/// and the typed objective).
async fn assert_no_private_value_is_shown(office: &Office, probes: &[Probe]) {
    let values = private_values(office);
    for probe in probes {
        let replay = replay_of(office, &probe.agent_id).await;
        for value in &values {
            assert!(
                !contains(probe.environment.as_bytes(), value),
                "environment"
            );
            assert!(
                !contains(probe.command_line.as_bytes(), value),
                "command line"
            );
            assert!(!contains(&replay, value), "replay");
        }
    }
}
