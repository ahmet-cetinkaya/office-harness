// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! A login environment stand-in and fake agent CLIs, so a test can start
//! agents through the whole server without a real CLI or the user's shell.
//! On Unix the stand-in is a login shell script and the fake CLIs are `sh`
//! scripts. On Windows the environment is fixed (the registry would give the
//! user's real `PATH` and profile folders) and the fake CLIs are `.cmd` files.

use agent_infrastructure::services::HelperLaunch;
use std::fs;
#[cfg(unix)]
use std::io::ErrorKind;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::process::{Command, Stdio};
use std::sync::Arc;
#[cfg(unix)]
use std::thread;
use std::time::Duration;

use agent_application::common::hook_options_gate::StatusOptionsOffer;
use agent_application::common::interfaces::{Presence, PresenceQuery, SessionPresence};
use agent_infrastructure::services::{
    AttributionTiming, CliSessionPresence, Environment, LoginEnvironment,
};
use office_harnessd::bootstrap::LoginSetup;
use office_harnessd::bridges::SignInWatchTiming;
use tempfile::TempDir;

#[cfg(unix)]
use super::office_client::recording_body;

#[cfg(unix)]
const MARKER: &str = "__OFFICE_HARNESS_ENVIRONMENT__";
/// Generous, because the stand-in shell always ends and that ends the wait.
#[cfg(unix)]
const SHELL_TIMEOUT: Duration = Duration::from_secs(60);
#[cfg(unix)]
const START_TRIES: usize = 100;
#[cfg(unix)]
const START_PAUSE: Duration = Duration::from_millis(10);
/// What a script needs for `sleep` and `cat`, since the login PATH of the
/// stand-in holds only the tool folder.
#[cfg(unix)]
const SCRIPT_PATH: &str = "PATH=/usr/bin:/bin";
/// The folder of the fake home, tools, and XDG folders, which tests watch
/// for writes, and the folder beside it where each run of a fake CLI claims
/// its own number.
const FAKES_FOLDER: &str = "fakes";
const CLAIMS_FOLDER: &str = "claims";
/// The shell text by which a fake CLI names its own process: its pid in its
/// PID namespace, that namespace, and its start time. A session has its own
/// PID namespace (0080), so a pid alone names no process outside it; `host_pid`
/// turns the three into the pid that the office and the test see. The start
/// time tells it from a process of a later namespace: the kernel gives the
/// number of an ended namespace to a new one.
pub const OWN_PROCESS: &str =
    "\"$$ $(readlink /proc/$$/ns/pid) $(cut -d\\  -f22 /proc/$$/stat 2>/dev/null)\"";

/// The pid outside a session of a process that a fake CLI named with
/// `OWN_PROCESS`; a bare pid is already one. `None` once the process ended.
#[cfg(target_os = "linux")]
pub fn host_pid(named: &str) -> Option<u32> {
    let mut words = named.split_whitespace();
    let inner: u32 = words.next()?.parse().ok()?;
    let Some(namespace) = words.next() else {
        return Some(inner);
    };
    let started = words.next();
    fs::read_dir("/proc")
        .ok()?
        .flatten()
        .filter_map(|entry| entry.file_name().to_str()?.parse::<u32>().ok())
        .find(|pid| {
            fs::read_link(format!("/proc/{pid}/ns/pid"))
                .is_ok_and(|link| link.as_os_str() == namespace)
                && innermost_pid(*pid) == Some(inner)
                && started.is_none_or(|started| start_time(*pid).as_deref() == Some(started))
        })
}

/// A bare pid on a system without PID namespaces.
#[cfg(not(target_os = "linux"))]
pub fn host_pid(named: &str) -> Option<u32> {
    named.split_whitespace().next()?.parse().ok()
}

/// The pid of a process in its own PID namespace.
#[cfg(target_os = "linux")]
fn innermost_pid(pid: u32) -> Option<u32> {
    let status = fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
    let line = status.lines().find(|line| line.starts_with("NSpid:"))?;
    line.split_whitespace().last()?.parse().ok()
}

/// When a process started, in clock ticks since the boot.
#[cfg(target_os = "linux")]
fn start_time(pid: u32) -> Option<String> {
    const START_TIME_FIELD_AFTER_NAME: usize = 19;
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let (_, after_name) = stat.rsplit_once(')')?;
    let field = after_name
        .split_whitespace()
        .nth(START_TIME_FIELD_AFTER_NAME)?;
    Some(field.to_owned())
}

/// The version that every fake CLI answers to `--version`, as the office
/// asks before it gives a `claude` session its status hooks (0024 D5).
const DEFAULT_CLI_VERSION: &str = "2.1.322";
/// The version that the fake `pi` answers when a test sets none, in the
/// style of the real one (`pi --version` prints the bare number).
const DEFAULT_PI_VERSION: &str = "1.10.0";
/// Every fake CLI answers a sign-in status command (`claude auth status`,
/// `codex login status`) as signed in, so a test that is not about the
/// check sees each start as before (0019).
#[cfg(unix)]
const SIGNED_IN_STATUS: &str = "case \"$1 $2\" in 'auth status'|'login status') exit 0;; esac";
#[cfg(windows)]
const SIGNED_IN_STATUS: &str =
    "if \"%~1 %~2\"==\"auth status\" exit /b 0\r\nif \"%~1 %~2\"==\"login status\" exit /b 0";
#[cfg(windows)]
const SYSTEM_ROOT_VARIABLE: &str = "SystemRoot";
#[cfg(windows)]
const SYSTEM_FOLDER: &str = "System32";
/// How long a fake CLI stays alive after it wrote what the test looks for.
const KEEP_ALIVE_SECONDS: u32 = 30;
/// How the fake CLIs' folders of the fake home are named under it: the fake
/// home and the fake XDG folders keep every test off the real folders of the
/// machine's user.
const HOME_FOLDER: &str = "home";
const XDG_CONFIG_FOLDER: &str = "xdg-config";
const XDG_DATA_FOLDER: &str = "xdg-data";
const XDG_STATE_FOLDER: &str = "xdg-state";
const XDG_CACHE_FOLDER: &str = "xdg-cache";
/// A window that is short for a test that waits for it to close.
pub const SHORT_ATTRIBUTION: Duration = Duration::from_millis(600);
const ATTRIBUTION_POLL: Duration = Duration::from_millis(20);
const ATTRIBUTION_TIMEOUT: Duration = Duration::from_secs(3);

/// A folder of fake CLIs that only the stand-in login environment's `PATH`
/// knows.
pub struct FakeClis {
    /// Holds the fake folders and, beside them, the claims folder.
    folder: TempDir,
    tool_folder: PathBuf,
    /// How long the stand-in login shell takes to answer, in seconds.
    #[cfg(unix)]
    login_delay_seconds: u32,
    /// Variables the stand-in login shell reports besides its own.
    #[cfg(unix)]
    login_variables: Vec<(String, String)>,
    /// Folders after the tool folder on the fixed `PATH`, such as the one of
    /// `node.exe`.
    #[cfg(windows)]
    extra_path_folders: Vec<PathBuf>,
    attribution: AttributionTiming,
    sign_in_watch: SignInWatchTiming,
    /// What `--version` answers.
    cli_version: String,
    /// How long each presence check waits before it answers, as a check of
    /// a slow folder does; none for the real check alone.
    presence_delay: Option<Duration>,
    /// What the office offers a CLI with run options, in place of the real
    /// offer of this system.
    status_options: Option<StatusOptionsOffer>,
}

/// The real presence check after a wait.
struct SlowPresence {
    delay: Duration,
    real: CliSessionPresence,
}

impl SessionPresence for SlowPresence {
    fn check(&self, query: &PresenceQuery<'_>) -> Presence {
        std::thread::sleep(self.delay);
        self.real.check(query)
    }
}

impl FakeClis {
    #[must_use]
    pub fn new() -> Self {
        let folder = TempDir::new().expect("folder");
        let fakes = folder.path().join(FAKES_FOLDER);
        let tool_folder = fakes.join("tools");
        fs::create_dir_all(&tool_folder).expect("tools folder");
        for name in [
            HOME_FOLDER,
            XDG_CONFIG_FOLDER,
            XDG_DATA_FOLDER,
            XDG_STATE_FOLDER,
            XDG_CACHE_FOLDER,
        ] {
            fs::create_dir_all(fakes.join(name)).expect("fake folder");
        }
        fs::create_dir_all(folder.path().join(CLAIMS_FOLDER)).expect("claims folder");
        Self {
            folder,
            tool_folder,
            #[cfg(unix)]
            login_delay_seconds: 0,
            #[cfg(unix)]
            login_variables: Vec::new(),
            #[cfg(windows)]
            extra_path_folders: Vec::new(),
            attribution: AttributionTiming {
                poll_interval: ATTRIBUTION_POLL,
                timeout: ATTRIBUTION_TIMEOUT,
                settle: ATTRIBUTION_POLL,
            },
            sign_in_watch: SignInWatchTiming::default(),
            cli_version: DEFAULT_CLI_VERSION.to_owned(),
            presence_delay: None,
            status_options: None,
        }
    }

    /// Makes every presence check of the office wait `delay` before it
    /// answers.
    #[must_use]
    pub fn with_presence_delay(mut self, delay: Duration) -> Self {
        self.presence_delay = Some(delay);
        self
    }

    /// Makes the office offer `offer` to a CLI with run options, so a test
    /// of one system can run on another.
    #[must_use]
    pub fn with_status_options(mut self, offer: StatusOptionsOffer) -> Self {
        self.status_options = Some(offer);
        self
    }

    /// The version that the CLIs added later answer to `--version`.
    #[must_use]
    pub fn with_cli_version(mut self, version: &str) -> Self {
        version.clone_into(&mut self.cli_version);
        self
    }

    /// A variable that the login environment holds, as the person's own
    /// profile would set it. `value` holds no quote.
    #[cfg(unix)]
    #[must_use]
    pub fn with_login_variable(mut self, name: &str, value: &str) -> Self {
        self.login_variables
            .push((name.to_owned(), value.to_owned()));
        self
    }

    /// A shorter sign-in watch, for tests that wait for its end (0019).
    #[must_use]
    pub fn with_sign_in_watch_period(mut self, period: Duration) -> Self {
        self.sign_in_watch.period = period;
        self
    }

    /// The folder that holds the fake CLIs, the first one on the login `PATH`.
    #[must_use]
    pub fn tool_folder(&self) -> &Path {
        &self.tool_folder
    }

    /// The fake home folder that every fake CLI sees as `HOME`.
    #[must_use]
    pub fn home_folder(&self) -> PathBuf {
        self.tool_folder.with_file_name(HOME_FOLDER)
    }

    /// The fake XDG folders, which hold the fake configuration of the CLIs
    /// that follow XDG. On Windows the first two are also `APPDATA` and
    /// `LOCALAPPDATA`.
    #[must_use]
    pub fn xdg_folders(&self) -> [PathBuf; 4] {
        [
            XDG_CONFIG_FOLDER,
            XDG_DATA_FOLDER,
            XDG_STATE_FOLDER,
            XDG_CACHE_FOLDER,
        ]
        .map(|name| self.tool_folder.with_file_name(name))
    }

    /// How long to look for the session id of a CLI that does not take one.
    #[must_use]
    pub fn with_attribution_timeout(mut self, timeout: Duration) -> Self {
        self.attribution.timeout = timeout;
        self
    }

    /// Puts `folder` on the fixed login `PATH`, after the tool folder.
    #[cfg(windows)]
    #[must_use]
    pub fn with_path_folder(mut self, folder: PathBuf) -> Self {
        self.extra_path_folders.push(folder);
        self
    }

    /// A login shell that answers only after `seconds`, so a start is slow.
    #[cfg(unix)]
    #[must_use]
    pub fn with_slow_login(mut self, seconds: u32) -> Self {
        self.login_delay_seconds = seconds;
        self
    }

    /// Adds an executable `name` that runs `body` with `sh`, and answers a
    /// sign-in status command as signed in.
    #[cfg(unix)]
    pub fn add(&self, name: &str, body: &str) {
        self.add_with_status_answer(name, SIGNED_IN_STATUS, body);
    }

    /// As `add`, with `status` as the script's first lines, so a test of the
    /// sign-in check decides how the status command answers (0019).
    #[cfg(unix)]
    pub fn add_with_status_answer(&self, name: &str, status: &str, body: &str) {
        self.add_answering_version(name, &self.cli_version, status, body);
    }

    #[cfg(unix)]
    fn add_answering_version(&self, name: &str, version: &str, status: &str, body: &str) {
        let path = self.tool_folder.join(name);
        write_executable(
            &path,
            &format!(
                "#!/bin/sh\n{SCRIPT_PATH}\n{}\nif [ \"$1\" = '--version' ]; then echo '{version} (Claude Code)'; exit 0; fi\n{status}\n{body}\n",
                self.claim_line()
            ),
        );
    }

    /// The line that sets `$unique` to a number that no other run of a fake
    /// CLI of this test took. A session has its own PID namespace (0080), so
    /// `$$` repeats between sessions and names nothing alone. The count
    /// starts after the claims already made, by a shell builtin, so a run
    /// does not try every earlier number: a test runs a fake tool hundreds
    /// of times.
    #[cfg(unix)]
    fn claim_line(&self) -> String {
        let claims = self.folder.path().join(CLAIMS_FOLDER);
        let claims = claims.display();
        format!(
            "claimed() {{ unique=$(($# + 1)); }}; claimed \"{claims}\"/*; until mkdir \"{claims}/$unique\" 2>/dev/null; do unique=$((unique+1)); done"
        )
    }

    /// Adds an executable `name` that runs `script` and nothing else: it has
    /// no answer of its own to `--version` or to a sign-in status command, so
    /// a test decides what the program does for them.
    #[cfg(unix)]
    pub fn add_raw(&self, name: &str, script: &str) {
        write_executable(
            &self.tool_folder.join(name),
            &format!(
                "#!/bin/sh\n{SCRIPT_PATH}\n{}\n{script}\n",
                self.claim_line()
            ),
        );
    }

    /// Adds the batch file `name.cmd` that runs `body` with `cmd.exe`. The
    /// lookup finds it by `name`, as it finds an npm shim.
    #[cfg(windows)]
    pub fn add(&self, name: &str, body: &str) {
        let path = self.tool_folder.join(format!("{name}.cmd"));
        // One line, not a block: the `)` of the answer would close a block.
        let version = format!(
            "if \"%~1\"==\"--version\" echo {} (Claude Code)& exit /b 0",
            self.cli_version
        );
        let lines: Vec<&str> = ["@echo off", version.as_str(), SIGNED_IN_STATUS]
            .into_iter()
            .chain(body.lines())
            .collect();
        fs::write(&path, lines.join("\r\n")).expect("write script");
    }

    /// Adds the fake CLI of `shape` under its program name, with a store of
    /// sessions in the fake home (see `session_store_body`).
    #[cfg(unix)]
    pub fn add_session_cli(&self, shape: CliShape, records: &Path) {
        self.add(shape.program(), &session_store_body(shape, records));
    }

    /// As `add_session_cli` for `codex`, which ends a start that has the
    /// office's status option at once with exit code 1, as a `codex` that
    /// does not accept it does (0057 D11); `error_line` is what it prints
    /// first, if anything. Its check of the option still passes, and a start
    /// without the option runs as usual.
    #[cfg(unix)]
    pub fn add_codex_refusing_options(&self, records: &Path, error_line: Option<&str>) {
        self.add_codex_refusing_key(records, "hooks", error_line);
    }

    /// As `add_codex_refusing_options`, for a start that has the config key
    /// `key` on its command line.
    #[cfg(unix)]
    pub fn add_codex_refusing_key(&self, records: &Path, key: &str, error_line: Option<&str>) {
        let print = error_line.map_or_else(String::new, |line| format!("echo '{line}'; "));
        let refusal = format!(
            "for argument in \"$@\"; do case \"$argument\" in {key}=*) {print}exit 1;; esac; done\n"
        );
        let body = session_store_body(CliShape::Codex, records).replacen(
            "id=''\n",
            &format!("{refusal}id=''\n"),
            1,
        );
        self.add(CliShape::Codex.program(), &body);
    }

    /// Adds a fake `codex` that runs the office's status hooks as `codex`
    /// does: each typed key names an event, and the fake runs the command
    /// that the office's `-c` value holds for that event through `sh -c`,
    /// with the event's JSON on standard input (0057 T7). `office_program`
    /// stands in for the office program that `OFFICE_HARNESS_CLI` names in a
    /// real session; the key `e` runs `Stop` with the variable empty. The
    /// fake prints `ran <event> <exit code> <output>` after each hook.
    #[cfg(unix)]
    pub fn add_codex_running_hooks(&self, office_program: &Path) {
        let program = office_program.display();
        let body = format!(
            concat!(
                "if [ \"$1 $2\" = 'features list' ]; then exit 0; fi\n",
                "value=''; previous=''\n",
                "for argument in \"$@\"; do [ \"$previous\" = -c ] && value=\"$argument\"; previous=\"$argument\"; done\n",
                "command_of() {{ printf '%s' \"$value\" | sed -n \"s/.*[{{,]$1=\\[{{hooks=\\[{{type=\\\"command\\\",command=\\\"\\([^,]*\\)\\\",timeout=3}}\\]}}\\].*/\\1/p\" | sed 's/\\\\\"/\"/g'; }}\n",
                "echo ready\n",
                "while IFS= read -r key; do\n",
                "key=$(printf '%s' \"$key\" | tr -d '\\r')\n",
                "cli='{program}'; helper=''\n",
                "case \"$key\" in\n",
                "u) event=UserPromptSubmit;; s) event=Stop;; a) event=PermissionRequest;;\n",
                "h) event=PermissionRequest; helper=',\"agent_id\":\"helper-1\"';; t) event=PostToolUse;;\n",
                "i) event=Interrupt;; c) event=PreCompact;; C) event=PostCompact;;\n",
                "e) event=Stop; cli='';;\n",
                "*) continue;;\n",
                "esac\n",
                "hook=$(command_of \"$event\")\n",
                "[ -n \"$hook\" ] || {{ echo \"no hook for $event\"; continue; }}\n",
                "output=$(printf '{{\"hook_event_name\":\"%s\"%s}}' \"$event\" \"$helper\" | OFFICE_HARNESS_CLI=\"$cli\" sh -c \"$hook\" 2>&1)\n",
                "echo \"ran $event $? $output\"\n",
                "done\n",
            ),
            program = program,
        );
        self.add(CliShape::Codex.program(), &body);
    }

    /// Adds the fake `pi` with the scripted behavior of `script` (see
    /// `PiScript`). Its sessions go to `$PI_CODING_AGENT_DIR`, which a test
    /// sets through the agent's variables, or else to the fake home.
    #[cfg(unix)]
    pub fn add_pi_cli(&self, records: &Path, script: &PiScript) {
        let version = if self.cli_version == DEFAULT_CLI_VERSION {
            DEFAULT_PI_VERSION
        } else {
            &self.cli_version
        };
        self.add_answering_version(
            CliShape::Pi.program(),
            version,
            SIGNED_IN_STATUS,
            &session_store_body_scripted(CliShape::Pi, records, script),
        );
    }

    /// Removes the stored session `cli_session_id` from every fake store, as
    /// a person deletes a session in the CLI.
    #[cfg(unix)]
    pub fn delete_session(&self, cli_session_id: &str) {
        let [_, data, _, _] = self.xdg_folders();
        for folder in [self.home_folder(), data] {
            delete_files_named_with(&folder, cli_session_id);
        }
    }

    /// A server environment that holds only an `AppImage` variable, and a
    /// login environment whose `PATH` is the tool folder alone.
    #[must_use]
    pub fn login_setup(&self) -> LoginSetup {
        LoginSetup {
            login_environment: Arc::new(self.login_environment()),
            server_environment: Environment::from([(
                "APPDIR".to_owned(),
                "/appimage/mount".to_owned(),
            )]),
            attribution: self.attribution,
            sign_in_watch: self.sign_in_watch,
            session_presence: self.presence_delay.map(|delay| {
                Arc::new(SlowPresence {
                    delay,
                    real: CliSessionPresence::new(HelperLaunch::unhidden_for_tests()),
                }) as Arc<dyn SessionPresence>
            }),
            status_options: self.status_options.clone(),
            // Sessions start through the real shim, as in the app (0080).
            session_shim: Some(env!("CARGO_BIN_EXE_office-harnessd").into()),
        }
    }

    #[cfg(unix)]
    fn login_environment(&self) -> LoginEnvironment {
        LoginEnvironment::with_shells(Some(self.stand_in_login_shell()), None, SHELL_TIMEOUT)
    }

    /// The tool folder and the system folder (for `ping` and `cmd.exe`) are
    /// the whole `PATH`. The profile and temporary folders point into the
    /// fake home; `ComSpec` and `windir` are what `cmd.exe` expects to find.
    #[cfg(windows)]
    fn login_environment(&self) -> LoginEnvironment {
        let system_root = std::env::var(SYSTEM_ROOT_VARIABLE).expect("the system root");
        let path = std::env::join_paths(
            [
                self.tool_folder.clone(),
                Path::new(&system_root).join(SYSTEM_FOLDER),
            ]
            .into_iter()
            .chain(self.extra_path_folders.iter().cloned()),
        )
        .expect("path entries");
        let home = self.home_folder();
        let [config, data, state, cache] = self.xdg_folders();
        let text = |path: &Path| path.display().to_string();
        LoginEnvironment::fixed(Environment::from([
            ("PATH".to_owned(), text(Path::new(&path))),
            (
                "ComSpec".to_owned(),
                text(&Path::new(&system_root).join(SYSTEM_FOLDER).join("cmd.exe")),
            ),
            ("windir".to_owned(), system_root.clone()),
            ("TEMP".to_owned(), text(&home)),
            ("TMP".to_owned(), text(&home)),
            (SYSTEM_ROOT_VARIABLE.to_owned(), system_root),
            ("USERPROFILE".to_owned(), text(&home)),
            ("HOME".to_owned(), text(&home)),
            ("APPDATA".to_owned(), text(&config)),
            ("LOCALAPPDATA".to_owned(), text(&data)),
            ("XDG_CONFIG_HOME".to_owned(), text(&config)),
            ("XDG_DATA_HOME".to_owned(), text(&data)),
            ("XDG_STATE_HOME".to_owned(), text(&state)),
            ("XDG_CACHE_HOME".to_owned(), text(&cache)),
        ]))
    }

    #[cfg(unix)]
    fn stand_in_login_shell(&self) -> PathBuf {
        let shell = self.tool_folder.with_file_name("login-shell");
        let [config, data, state, cache] = self.xdg_folders();
        let extra = self
            .login_variables
            .iter()
            .fold(String::new(), |mut text, (name, value)| {
                use std::fmt::Write as _;
                let _ = write!(text, "{name}={value}\\0");
                text
            });
        let script = format!(
            "#!/bin/sh\n{SCRIPT_PATH}\nsleep {}\nprintf '%s' '{MARKER}'\nprintf 'PATH={}\\0APPDIR=%s\\0HOME={}\\0XDG_CONFIG_HOME={}\\0XDG_DATA_HOME={}\\0XDG_STATE_HOME={}\\0XDG_CACHE_HOME={}\\0{extra}' \"$APPDIR\"\nprintf '%s' '{MARKER}'\n",
            self.login_delay_seconds,
            self.tool_folder.display(),
            self.home_folder().display(),
            config.display(),
            data.display(),
            state.display(),
            cache.display(),
        );
        write_executable(&shell, &script);
        shell
    }
}

#[cfg(unix)]
fn delete_files_named_with(folder: &Path, text: &str) {
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            delete_files_named_with(&path, text);
        } else if entry.file_name().to_string_lossy().contains(text) {
            fs::remove_file(&path).expect("delete the stored session");
        }
    }
}

/// Writes `script`, makes it executable, and returns once the system agrees
/// to start it. A test thread that forks while the script is open for writing
/// keeps it open in the child until that child runs its own program, so the
/// first start by the office can fail with "Text file busy". The probe asks
/// for `--version`, which every script here either answers or ignores, and
/// ends the script as soon as it has started.
#[cfg(unix)]
fn write_executable(path: &Path, script: &str) {
    // Written aside and renamed, because a shell reads a running script as it
    // goes, so a test can replace a fake that already runs.
    let aside = path.with_extension("new");
    fs::write(&aside, script).expect("write script");
    fs::set_permissions(&aside, fs::Permissions::from_mode(0o755)).expect("make executable");
    fs::rename(&aside, path).expect("replace script");
    for _ in 0..START_TRIES {
        match Command::new(path)
            .arg("--version")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            Err(error) if error.kind() == ErrorKind::ExecutableFileBusy => {
                thread::sleep(START_PAUSE);
            }
            Err(_) => return,
            Ok(mut child) => {
                let _ = child.kill();
                let _ = child.wait();
                return;
            }
        }
    }
    panic!("{} stays busy", path.display());
}

/// The adapter shape of a fake CLI that keeps sessions: the program's name
/// picks the office's adapter, and the shape picks what the fake stores, so
/// that the office's presence check can find a session or miss it (0052).
#[cfg(unix)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CliShape {
    Claude,
    Codex,
    Gemini,
    Opencode,
    /// `pi`: takes `--session-id <id>` and `--name <name>`, keeps sessions in
    /// its own layout, and prints status reports (see `PiScript`).
    Pi,
}

#[cfg(unix)]
impl CliShape {
    #[must_use]
    pub fn program(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Codex => "codex",
            Self::Gemini => "gemini",
            Self::Opencode => "opencode",
            Self::Pi => "pi",
        }
    }

    /// The shell pattern of the options whose next argument is the session
    /// id of the start. `codex` continues with the `resume` subcommand.
    fn id_options(self) -> &'static str {
        match self {
            Self::Claude | Self::Gemini => "--session-id|--resume",
            Self::Pi => "--session-id",
            Self::Codex => "resume",
            Self::Opencode => "--session",
        }
    }

    /// The shell lines that store the session as the real CLI does, where
    /// the office's presence check looks. The real CLIs store a session only
    /// at its first submitted input. `$id` is the id of the start; the
    /// lines of `codex` choose it for a new session, and `opencode` creates
    /// an unknown id of a continue.
    fn store_lines(self) -> &'static str {
        match self {
            Self::Claude => concat!(
                "d=\"$HOME/.claude/projects/fake-project\"; mkdir -p \"$d\"\n",
                ": > \"$d/$id.jsonl\"\n",
            ),
            Self::Codex => concat!(
                "if [ -z \"$id\" ]; then\n",
                "id=$(printf '00000000-0000-0000-0000-%012d' \"$unique\")\n",
                "d=\"$HOME/.codex/sessions/2026/12/12\"; mkdir -p \"$d\"\n",
                "printf '{\"type\":\"session_meta\",\"payload\":{\"id\":\"%s\",\"cwd\":\"%s\"}}\\n' \"$id\" \"$PWD\" > \"$d/rollout-2026-12-12T00-00-00-$id.jsonl\"\n",
                "fi\n",
            ),
            Self::Gemini => concat!(
                "d=\"$HOME/.gemini/tmp/fake-project/chats\"; mkdir -p \"$d\"\n",
                "printf '{\"sessionId\":\"%s\"}\\n' \"$id\" > \"$d/session-$id.jsonl\"\n",
            ),
            Self::Opencode => concat!(
                "d=\"$XDG_DATA_HOME/opencode-sessions\"; mkdir -p \"$d\"\n",
                ": > \"$d/$id\"\n",
            ),
            Self::Pi => PI_STORE_LINES,
        }
    }

    /// The own commands of `opencode` that the office runs besides the TUI:
    /// `session export <id>` ends with 1 for an unknown id, `session list`
    /// lists the stored ids with their titles, and `api` sets the title of a
    /// stored session; as in `opencode` 2.2.5, a session that had no input yet
    /// is not stored, so `api` answers that it was not found.
    fn own_command_lines(self) -> &'static str {
        match self {
            Self::Opencode => concat!(
                "d=\"$XDG_DATA_HOME/opencode-sessions\"\n",
                "if [ \"$1\" = session ] && [ \"$2\" = export ]; then\n",
                "for last; do :; done\n",
                "[ -e \"$d/$last\" ] && exit 0\n",
                "echo \"Session not found: $last\" >&2; exit 1\n",
                "fi\n",
                "if [ \"$1\" = session ] && [ \"$2\" = list ]; then\n",
                "printf '['; separator=''\n",
                "for file in \"$d\"/*; do [ -e \"$file\" ] || continue\n",
                "printf '%s{\"id\":\"%s\",\"title\":\"%s\"}' \"$separator\" \"${file##*/}\" \"$(cat \"$file\")\"; separator=','\n",
                "done\n",
                "printf ']\\n'; exit 0\n",
                "fi\n",
                "if [ \"$1\" = api ]; then\n",
                "[ -e \"$d/${3##*/}\" ] || { echo \"Session not found: ${3##*/}\" >&2; exit 1; }\n",
                "title=\"${5#*:\\\"}\"; printf '%s' \"${title%\\\"*}\" > \"$d/${3##*/}\"; exit 0\n",
                "fi\n",
            ),
            Self::Codex => "if [ \"$1 $2\" = 'features list' ]; then exit 0; fi\n",
            _ => "",
        }
    }
}

/// The session store of the fake `pi`, in the layout of the real one: under
/// `$PI_CODING_AGENT_DIR` (the fake home's `.pi/agent` when it is not set),
/// `sessions/--<working folder, with / and : as ->--/<time>_<id>.jsonl`.
/// The first line is the header with the id and the folder; a session name
/// follows as a `session_info` line.
#[cfg(unix)]
const PI_STORE_LINES: &str = concat!(
    "agent=\"${PI_CODING_AGENT_DIR:-$HOME/.pi/agent}\"\n",
    "encoded=$(printf '%s' \"$PWD\" | sed 's|^[/\\\\]||; s|[/\\\\:]|-|g')\n",
    "d=\"$agent/sessions/--$encoded--\"; mkdir -p \"$d\"\n",
    "file=\"$d/$(date -u +%Y-%m-%dT%H-%M-%S-000Z)_$id.jsonl\"\n",
    "printf '{\"type\":\"session\",\"version\":3,\"id\":\"%s\",\"cwd\":\"%s\"}\\n' \"$id\" \"$PWD\" > \"$file\"\n",
    "escaped=$(printf '%s' \"$name\" | sed 's/\\\\/\\\\\\\\/g; s/\"/\\\\\"/g')\n",
    "if [ -n \"$name\" ]; then printf '{\"type\":\"session_info\",\"name\":\"%s\"}\\n' \"$escaped\" >> \"$file\"; fi\n",
);

/// How long the fake `pi` stays in a state that `reporting_every_turn`
/// gave it, in seconds. Longer than the one second a status may take after
/// its report (SC-003), so a test whose checks stall on a loaded runner still
/// sees each state; shorter than the turn safe quiet period of `pi_agent`.
#[cfg(unix)]
const TURN_REPORT_PAUSE: &str = "1.5";

/// The scripted behavior of a fake `pi` (`FakeClis::add_pi_cli`). Each knob
/// shapes what the fake prints at its pseudo terminal; the session file is
/// written at the first submitted input (Enter, byte 13), as by the real
/// `pi`. A report is `ESC ] 7501 ; state=<state>:app=pi ESC \` (the end is ESC and a backslash).
///
/// - `bracketed_paste` (default on): the fake prints `ESC [ ? 2004 h` before
///   anything else; off, it prints nothing, so the terminal stays in plain
///   mode.
/// - `startup_reports`: the states reported at the start, before the first
///   plain output (`ready`), in order.
/// - `submit_reports`: the states reported right after the first submitted
///   input stored the session, in order (for example `working`, `done`).
/// - `trust_question_after_ms`: draws the trust question (`Trust project
///   folder?` and two choices) this long after the first output; none by
///   default. `trust_reports_blocked` (default on) prints the `blocked`
///   report (`kind=permission`) just before the question.
/// - `question_answered_when`: a file; once it exists, the fake clears its
///   screen and reports `idle`, as Pi does after the person answers.
#[cfg(unix)]
#[derive(Debug, Clone)]
pub struct PiScript {
    pub bracketed_paste: bool,
    pub startup_reports: Vec<String>,
    pub submit_reports: Vec<String>,
    pub trust_question_after_ms: Option<u32>,
    pub trust_reports_blocked: bool,
    pub question_answered_when: Option<std::path::PathBuf>,
    pub custom_dialog_after_ms: Option<u32>,
    pub question: PiQuestion,
    pub false_reports_after_question: u32,
    pub turn_reports: Vec<String>,
    pub environment_folder: Option<std::path::PathBuf>,
}

/// The question that `asking_after_ms` draws, with the title, the
/// choices, and the key hint of the screens that Pi 1.10.0 showed (T1 (f)),
/// and the kind of blocked report that Pi sends with it.
#[cfg(unix)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PiQuestion {
    /// The project trust question.
    Trust,
    /// The first-time setup question.
    FirstTimeSetup,
    /// A select dialog of an extension.
    ExtensionSelect,
}

#[cfg(unix)]
impl PiQuestion {
    fn blocked_report(self) -> &'static str {
        match self {
            Self::Trust | Self::FirstTimeSetup => "blocked:kind=permission",
            Self::ExtensionSelect => "blocked:kind=question",
        }
    }

    fn screen(self) -> &'static str {
        match self {
            Self::Trust => concat!(
                "Trust project folder?\\r\\n  1. Yes, trust this folder\\r\\n",
                "  2. No, do not trust it\\r\\n"
            ),
            Self::FirstTimeSetup => concat!(
                "Welcome to pi, the minimal coding agent.\\r\\n",
                "Opt-in to anonymous usage data sharing?\\r\\n",
                "\u{2192} Share anonymous usage data\\r\\n  Don'\\''t share\\r\\n",
                "\u{2191}\u{2193} navigate  enter finish  escape/ctrl+c skip setup\\r\\n"
            ),
            Self::ExtensionSelect => concat!(
                "Pick a flavor\\r\\n\u{2192} Vanilla\\r\\n  Chocolate\\r\\n  Mint\\r\\n",
                "\u{2191}\u{2193} navigate  enter select  escape/ctrl+c cancel\\r\\n"
            ),
        }
    }
}

#[cfg(unix)]
impl Default for PiScript {
    fn default() -> Self {
        Self {
            bracketed_paste: true,
            startup_reports: Vec::new(),
            submit_reports: Vec::new(),
            trust_question_after_ms: None,
            trust_reports_blocked: true,
            question_answered_when: None,
            custom_dialog_after_ms: None,
            question: PiQuestion::Trust,
            false_reports_after_question: 0,
            turn_reports: Vec::new(),
            environment_folder: None,
        }
    }
}

#[cfg(unix)]
impl PiScript {
    #[must_use]
    pub fn without_bracketed_paste(mut self) -> Self {
        self.bracketed_paste = false;
        self
    }

    #[must_use]
    pub fn reporting_at_start(mut self, states: &[&str]) -> Self {
        self.startup_reports = states.iter().map(|state| (*state).to_owned()).collect();
        self
    }

    #[must_use]
    pub fn reporting_after_submit(mut self, states: &[&str]) -> Self {
        self.submit_reports = states.iter().map(|state| (*state).to_owned()).collect();
        self
    }

    #[must_use]
    pub fn asking_after_ms(mut self, delay_ms: u32) -> Self {
        self.trust_question_after_ms = Some(delay_ms);
        self
    }

    /// Draws the list dialog of an extension this long after the first
    /// output: no title, no key hint, no frame, no report, and the footer
    /// rows of Pi (the working folder and the usage line) right under it.
    #[must_use]
    pub fn asking_custom_dialog_after_ms(mut self, delay_ms: u32) -> Self {
        self.custom_dialog_after_ms = Some(delay_ms);
        self
    }

    /// Draws `question` instead of the trust question, with the blocked
    /// report of its kind.
    #[must_use]
    pub fn asking(mut self, question: PiQuestion) -> Self {
        self.question = question;
        self
    }

    /// Each start writes its environment to `environment-<pid>` in `folder`.
    #[must_use]
    pub fn recording_its_environment_in(mut self, folder: &Path) -> Self {
        self.environment_folder = Some(folder.to_path_buf());
        self
    }

    /// While the question shows, the fake reports `idle` and `done`, `count`
    /// reports in all, as a tool of the person that prints false reports
    /// does.
    #[must_use]
    pub fn reporting_false_idle_while_asking(mut self, count: u32) -> Self {
        self.false_reports_after_question = count;
        self
    }

    /// Each submitted input, the first one included, gets `states` as
    /// reports, a pause after each so that a test sees every state. Just
    /// before each report, the fake adds its state as a line to
    /// `reported-<unique>`, so a test can time from the report.
    #[must_use]
    pub fn reporting_every_turn(mut self, states: &[&str]) -> Self {
        self.turn_reports = states.iter().map(|state| (*state).to_owned()).collect();
        self
    }

    /// The question closes once `file` exists: the screen is cleared and the
    /// fake reports `idle`.
    #[must_use]
    pub fn closing_the_question_when(mut self, file: &Path) -> Self {
        self.question_answered_when = Some(file.to_path_buf());
        self
    }

    /// The shell lines at the start of the fake, before its first output.
    fn start_lines(&self) -> String {
        let paste = if self.bracketed_paste {
            "printf '\\033[?2004h'\n"
        } else {
            ""
        };
        let environment = self
            .environment_folder
            .as_ref()
            .map_or_else(String::new, |folder| {
                format!("env > \"{}/environment-$unique\"\n", folder.display())
            });
        format!(
            "{environment}{paste}{}",
            report_lines(&self.startup_reports)
        )
    }

    /// The shell lines that run after the session was stored.
    fn submit_lines(&self) -> String {
        let first = report_lines(&self.submit_reports);
        if self.turn_reports.is_empty() {
            return first;
        }
        let paced = self
            .turn_reports
            .iter()
            .fold(String::new(), |mut lines, state| {
                use std::fmt::Write as _;
                let _ = writeln!(
                    lines,
                    "printf '%s\\n' '{state}' >> \"$reported\"\n{}sleep {TURN_REPORT_PAUSE}",
                    report_lines(std::slice::from_ref(state))
                );
                lines
            });
        format!(
            "{first}reported=\"${{typed%/*}}/reported-$unique\"\nturns=0\nwhile true; do\nuntil [ \"$(tr -cd '\\r' < \"$typed\" | wc -c)\" -gt \"$turns\" ]; do sleep 0.05; done\nturns=$((turns+1))\n{paced}done\n"
        )
    }

    /// The shell lines that draw the trust question in the background, after
    /// the first output.
    fn question_lines(&self) -> String {
        let custom = self.custom_dialog_lines();
        let Some(delay_ms) = self.trust_question_after_ms else {
            return custom;
        };
        let blocked = if self.trust_reports_blocked {
            report_lines(&[self.question.blocked_report().to_owned()])
        } else {
            String::new()
        };
        let closing = self
            .question_answered_when
            .as_ref()
            .map_or_else(String::new, |file| {
                format!(
                    "until [ -e \"{}\" ]; do sleep 0.05; done; printf '\\033[2J\\033[H'; {}",
                    file.display(),
                    report_lines(&["idle".to_owned()])
                )
            });
        let false_reports = report_lines(
            &(0..self.false_reports_after_question)
                .map(|number| if number % 2 == 0 { "idle" } else { "done" }.to_owned())
                .collect::<Vec<_>>(),
        );
        format!(
            "( sleep {}.{:03}; {blocked}printf '{}'; {false_reports}{closing} ) &\n",
            delay_ms / 1000,
            delay_ms % 1000,
            self.question.screen()
        ) + &custom
    }

    fn custom_dialog_lines(&self) -> String {
        let Some(delay_ms) = self.custom_dialog_after_ms else {
            return String::new();
        };
        format!(
            "( sleep {}.{:03}; printf 'Pick one\\r\\n→ Alpha\\r\\n  Beta\\r\\n  Gamma\\r\\n/tmp/work\\r\\n0.0%%/8.0k (auto)' ) &\n",
            delay_ms / 1000,
            delay_ms % 1000
        )
    }
}

/// One `printf` line for each report; `state` may carry more pairs after the
/// state, joined by `:`.
#[cfg(unix)]
fn report_lines(states: &[String]) -> String {
    use std::fmt::Write as _;
    states.iter().fold(String::new(), |mut lines, state| {
        let _ = writeln!(lines, "printf '\\033]7501;state={state}:app=pi\\033\\\\'");
        lines
    })
}

/// The terminal mode of a fake CLI that keeps sessions: it reads each byte
/// as it comes and sees Enter as byte 13, as `stty raw` does, but it keeps
/// the output processing, so the echo of a pasted empty line returns to the
/// first column as a real input box does.
#[cfg(unix)]
const SESSION_CLI_TERMINAL: &str = "stty -icanon -icrnl -echoctl min 1 echo";

/// The script body of a fake CLI that keeps sessions. Each start writes its
/// arguments, `typed-<pid>` (every byte its terminal received), and, once
/// the first input was submitted (Enter, byte 13), the session in the
/// shape's store and the id of the start in `id-<pid>`. The terminal reader
/// runs in the background on a copy of standard input, because `dash` gives
/// a background job `/dev/null` as its input before `<&0` applies.
#[cfg(unix)]
#[must_use]
pub fn session_store_body(shape: CliShape, records: &Path) -> String {
    session_store_body_scripted(shape, records, &PiScript::default())
}

/// As `session_store_body`; `script` shapes the output of the `Pi` shape and
/// is ignored by every other shape.
#[cfg(unix)]
#[must_use]
pub fn session_store_body_scripted(shape: CliShape, records: &Path, script: &PiScript) -> String {
    let (start, trust, submit) = if shape == CliShape::Pi {
        (
            script.start_lines(),
            script.question_lines(),
            script.submit_lines(),
        )
    } else {
        (String::new(), String::new(), String::new())
    };
    let folder = records.display();
    let export = shape.own_command_lines();
    let options = shape.id_options();
    let store = shape.store_lines();
    let record = recording_body(
        records,
        &format!(
            "id=''\nname=''\nprevious=''\nfor argument in \"$@\"; do\ncase \"$previous\" in {options}) id=\"$argument\";; --name) name=\"$argument\";; esac\nprevious=\"$argument\"\ndone\n{SESSION_CLI_TERMINAL}\nprintf '%s' \"$OFFICE_HARNESS_AGENT_TOKEN\" > \"{folder}/token-$unique\"\nprintf '%s' \"$OFFICE_HARNESS_HOOK_SECRET\" > \"{folder}/hook-secret-$unique\"\n{start}echo ready\ntyped=\"{folder}/typed-$unique\"\n: > \"$typed\"\nexec 3<&0\ncat <&3 >> \"$typed\" &\n{trust}until grep -qa \"$(printf '\\r')\" \"$typed\"; do sleep 0.05; done\n{store}printf '%s' \"$id\" > \"{folder}/id-$unique\"\n{submit}wait\n"
        ),
    );
    // Before the record of the arguments, so a start that has its arguments
    // listed has its environment listed.
    format!("{export}env > \"{folder}/env-$unique\"\n{record}")
}

/// A script body that prints `text` and then keeps the CLI alive for the
/// test. On Windows it reads a line first, because the console only echoes
/// typed input while a program reads it; on Unix the terminal echoes it
/// anyway. The test proves the typed startup prompt by that echo.
#[must_use]
pub fn print_then_wait(text: &str) -> String {
    if cfg!(windows) {
        format!(
            "echo {text}\nset /p TYPED=\nping -n {} 127.0.0.1 >nul",
            KEEP_ALIVE_SECONDS + 1
        )
    } else {
        format!("echo {text}; sleep {KEEP_ALIVE_SECONDS}")
    }
}

/// The body of a CLI that ends with an error when it gets `option`, as one
/// that does not know it. Each start adds a line to `starts`, and what an
/// accepted one is typed goes to `typed`.
#[cfg(unix)]
#[must_use]
pub fn cli_refusing(records: &Path, option: &str) -> String {
    let folder = records.display();
    format!(
        "for argument in \"$@\"; do\n\
         if [ \"$argument\" = '{option}' ]; then\n\
         echo refused >> {folder}/starts\necho \"error: unknown option '{option}'\"\nexit 1\n\
         fi\ndone\n\
         echo accepted >> {folder}/starts\n\
         echo ready\nstty raw echo -echoctl\ncat >> {folder}/typed"
    )
}
