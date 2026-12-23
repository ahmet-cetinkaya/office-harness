// SPDX-License-Identifier: AGPL-3.0-or-later

//! Runs the system `git` program for the worktree service (0010 D1): no
//! shell, a null input, a clean environment, a timeout that ends the whole
//! process tree, and bounded output.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use crate::services::bounded_child::{
    bounded_reader, end_tree, exited_output, kept_output, own_process_group, prefix_reader,
    wait_until_or,
};
use crate::services::helper_launch::{HelperLaunch, NOT_STARTED_UNHIDDEN};
use crate::services::login_environment::{Environment, LoginEnvironment};
use crate::services::program_lookup::find_program;

/// `core.hooksPath` for every run: a device, never a folder that anyone can
/// fill, so git finds no hook file there.
#[cfg(windows)]
pub const NO_HOOKS_PATH: &str = "core.hooksPath=NUL";
#[cfg(not(windows))]
pub const NO_HOOKS_PATH: &str = "core.hooksPath=/dev/null";
/// Newer git also runs hooks named in its configuration
/// (`hook.<name>.command`), which `core.hooksPath` does not turn off. These
/// switch off every hook of the events the office's commands can fire.
pub const DISABLED_HOOK_EVENTS: [&str; 4] = [
    "hook.post-checkout.enabled=false",
    "hook.reference-transaction.enabled=false",
    "hook.post-index-change.enabled=false",
    "hook.pre-auto-gc.enabled=false",
];

/// Read commands: status, rev-parse, rev-list, for-each-ref.
pub const READ_TIMEOUT: Duration = Duration::from_secs(10);
/// `worktree add` checks out every file and runs checkout filters.
pub const CHECKOUT_TIMEOUT: Duration = Duration::from_secs(120);
pub const STDOUT_LIMIT_BYTES: usize = 1024 * 1024;
const GIT_PROGRAM: &str = "git";
const STDERR_LIMIT_BYTES: usize = 64 * 1024;
const REASON_MAX_CHARS: usize = 500;
const MINIMUM_VERSION: (u32, u32) = (2, 22);
const GIT_VARIABLE_PREFIX: &str = "GIT_";
const ASKPASS_VARIABLES: [&str; 2] = ["SSH_ASKPASS", "SUDO_ASKPASS"];
/// Pinned so git's messages parse and read the same on every machine, and
/// so git never waits for a credential prompt.
const FIXED_VARIABLES: [(&str, &str); 3] = [
    ("LC_ALL", "C"),
    ("GIT_TERMINAL_PROMPT", "0"),
    ("GCM_INTERACTIVE", "never"),
];
/// Read commands do not refresh the index, so a status never takes a lock
/// that the user's own git would then find.
const NO_OPTIONAL_LOCKS: (&str, &str) = ("GIT_OPTIONAL_LOCKS", "0");
/// Read commands never fetch a missing object: in a partial clone that
/// fetch runs the transport the repository's configuration names.
const NO_LAZY_FETCH: (&str, &str) = ("GIT_NO_LAZY_FETCH", "1");
/// `GIT_NO_LAZY_FETCH` needs git 2.44. On every supported git, an allow
/// list that names no transport refuses each one, whatever the
/// configuration allows; no transport name holds a `/`.
const NO_TRANSPORT: (&str, &str) = ("GIT_ALLOW_PROTOCOL", "none/");

/// Why a git run failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GitFailure {
    /// The program could not start.
    Start(String),
    /// The run took longer than its timeout and was ended.
    Timeout,
    /// More output than the limit; holds the whole size in bytes.
    OutputTooLarge(usize),
    /// git ended with an error; the text is its cleaned reason.
    Exit(String),
    /// git was ended by a signal, so it gave no exit code and no answer.
    Signal,
}

impl GitFailure {
    /// The text a user reads.
    #[must_use]
    pub fn reason(&self) -> String {
        match self {
            Self::Start(reason) => format!("git could not start: {reason}"),
            Self::Timeout => "git did not finish in time".to_owned(),
            Self::OutputTooLarge(_) => "git answered with more output than expected".to_owned(),
            Self::Exit(reason) => reason.clone(),
            Self::Signal => "git was ended before it finished".to_owned(),
        }
    }
}

/// The git program and the environment it runs with.
#[derive(Debug, Clone)]
pub struct GitRunner {
    program: PathBuf,
    environment: Environment,
    read_timeout: Duration,
    checkout_timeout: Duration,
    helpers: HelperLaunch,
}

impl GitRunner {
    /// A runner for `program`. `login_environment` is the user's environment;
    /// every `GIT_*` and askpass variable is dropped from it, so nothing in it
    /// can point git at another repository.
    #[must_use]
    pub fn new(program: PathBuf, login_environment: &Environment) -> Self {
        Self {
            program,
            environment: child_environment(login_environment),
            read_timeout: READ_TIMEOUT,
            checkout_timeout: CHECKOUT_TIMEOUT,
            helpers: HelperLaunch::direct(),
        }
    }

    /// Starts every git run through `helpers`.
    #[must_use]
    pub fn with_helpers(mut self, helpers: HelperLaunch) -> Self {
        self.helpers = helpers;
        self
    }

    /// Shorter timeouts, for tests that make git hang.
    #[must_use]
    pub fn with_timeouts(mut self, read: Duration, checkout: Duration) -> Self {
        self.read_timeout = read;
        self.checkout_timeout = checkout;
        self
    }

    /// True when the program answers `git version` with 2.22 or newer.
    #[must_use]
    pub fn is_supported(&self) -> bool {
        self.supported_version() == Ok(true)
    }

    /// The failure when git did not start, so a later run may answer.
    fn supported_version(&self) -> Result<bool, GitFailure> {
        match self.read(Path::new("."), &["version"]) {
            Ok(output) => {
                Ok(parse_version(&output).is_some_and(|version| version >= MINIMUM_VERSION))
            }
            Err(failure @ GitFailure::Start(_)) => Err(failure),
            Err(_) => Ok(false),
        }
    }

    /// Runs a command that changes nothing, in `folder`, and returns its
    /// standard output.
    ///
    /// # Errors
    /// See `GitFailure`.
    pub fn read<A: AsRef<OsStr>>(
        &self,
        folder: &Path,
        arguments: &[A],
    ) -> Result<String, GitFailure> {
        self.read_bytes(folder, arguments, STDOUT_LIMIT_BYTES)
            .map(|output| lossy_text(&output))
    }

    /// Like `read`, but the raw standard output, at most `stdout_limit`
    /// bytes: more is `OutputTooLarge`.
    ///
    /// # Errors
    /// See `GitFailure`.
    pub fn read_bytes<A: AsRef<OsStr>>(
        &self,
        folder: &Path,
        arguments: &[A],
        stdout_limit: usize,
    ) -> Result<Vec<u8>, GitFailure> {
        self.run(
            folder,
            arguments,
            self.read_timeout,
            true,
            StdoutLimit::Whole(stdout_limit),
        )
    }

    /// Like `read_bytes`, but more output than `limit` is no failure: once
    /// `limit` bytes are kept the run and everything it started are ended,
    /// so a huge output answers at once, and those bytes return.
    ///
    /// # Errors
    /// See `GitFailure`; never `OutputTooLarge`.
    pub fn read_prefix<A: AsRef<OsStr>>(
        &self,
        folder: &Path,
        arguments: &[A],
        limit: usize,
    ) -> Result<Vec<u8>, GitFailure> {
        self.run(
            folder,
            arguments,
            self.read_timeout,
            true,
            StdoutLimit::Prefix(limit),
        )
    }

    /// Runs a command that changes the repository's git data.
    ///
    /// # Errors
    /// See `GitFailure`.
    pub fn write<A: AsRef<OsStr>>(
        &self,
        folder: &Path,
        arguments: &[A],
    ) -> Result<String, GitFailure> {
        self.run(
            folder,
            arguments,
            self.read_timeout,
            false,
            StdoutLimit::Whole(STDOUT_LIMIT_BYTES),
        )
        .map(|output| lossy_text(&output))
    }

    /// Runs `worktree add` or `worktree remove`, which may take long on a
    /// large repository.
    ///
    /// # Errors
    /// See `GitFailure`.
    pub fn checkout<A: AsRef<OsStr>>(
        &self,
        folder: &Path,
        arguments: &[A],
    ) -> Result<String, GitFailure> {
        self.run(
            folder,
            arguments,
            self.checkout_timeout,
            false,
            StdoutLimit::Whole(STDOUT_LIMIT_BYTES),
        )
        .map(|output| lossy_text(&output))
    }

    fn run<A: AsRef<OsStr>>(
        &self,
        folder: &Path,
        arguments: &[A],
        timeout: Duration,
        is_read: bool,
        stdout_limit: StdoutLimit,
    ) -> Result<Vec<u8>, GitFailure> {
        let mut command = self.command(folder, is_read).map_err(GitFailure::Start)?;
        command.args(arguments);
        let deadline = Instant::now() + timeout;
        let mut child = command
            .spawn()
            .map_err(|error| GitFailure::Start(error.to_string()))?;
        let has_prefix = Arc::new(AtomicBool::new(false));
        let stdout = child.stdout.take().map(|pipe| match stdout_limit {
            StdoutLimit::Whole(limit) => bounded_reader(pipe, limit),
            StdoutLimit::Prefix(limit) => prefix_reader(pipe, limit, Arc::clone(&has_prefix)),
        });
        let stderr = child
            .stderr
            .take()
            .map(|pipe| bounded_reader(pipe, STDERR_LIMIT_BYTES));
        let is_cut = || has_prefix.load(Ordering::Acquire);
        if !wait_until_or(&mut child, deadline, is_cut) {
            end_tree(&mut child);
            return Err(GitFailure::Timeout);
        }
        if is_cut() {
            // The prefix is all the caller asked for; how the ended run
            // exits says nothing about those bytes.
            end_tree(&mut child);
            return Ok(kept_output(stdout.as_ref()));
        }
        let (Some((stdout, stdout_total)), stderr) =
            exited_output(&mut child, stdout.as_ref(), stderr.as_ref())
        else {
            return Err(GitFailure::Timeout);
        };
        // The child exited on its own after the reader had its prefix.
        if is_cut() {
            return Ok(stdout);
        }
        let status = child
            .wait()
            .map_err(|error| GitFailure::Start(error.to_string()))?;
        if !status.success() {
            let reason = clean_reason(&String::from_utf8_lossy(&stderr));
            if reason.contains(NOT_STARTED_UNHIDDEN) {
                return Err(GitFailure::Start(reason));
            }
            return Err(status.code().map_or(GitFailure::Signal, |_| {
                GitFailure::Exit(clean_reason(&String::from_utf8_lossy(&stderr)))
            }));
        }
        if stdout_total > stdout.len() {
            return Err(GitFailure::OutputTooLarge(stdout_total));
        }
        Ok(stdout)
    }

    fn command(&self, folder: &Path, is_read: bool) -> Result<Command, String> {
        let mut command = self.helpers.command(&self.program)?;
        command.args(["-c", NO_HOOKS_PATH]);
        for switch in DISABLED_HOOK_EVENTS {
            command.args(["-c", switch]);
        }
        command
            // A configured file-system monitor is a program git would start.
            .args(["-c", "core.fsmonitor=false", "-C"])
            .arg(folder)
            .env_clear()
            .envs(&self.environment)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if is_read {
            command
                .env(NO_OPTIONAL_LOCKS.0, NO_OPTIONAL_LOCKS.1)
                .env(NO_LAZY_FETCH.0, NO_LAZY_FETCH.1)
                .env(NO_TRANSPORT.0, NO_TRANSPORT.1);
        }
        own_process_group(&mut command);
        Ok(command)
    }
}

/// How much standard output a run keeps, and what more output means.
#[derive(Debug, Clone, Copy)]
enum StdoutLimit {
    /// The whole output, at most this many bytes; more is `OutputTooLarge`.
    Whole(usize),
    /// The first this many bytes; the run is ended once it printed them.
    Prefix(usize),
}

fn lossy_text(output: &[u8]) -> String {
    String::from_utf8_lossy(output).into_owned()
}

/// Where the git runner comes from: built once, on first use, because the
/// login environment takes a login shell to read.
enum RunnerSource {
    Login {
        environment: Arc<LoginEnvironment>,
        server_environment: Environment,
    },
    Fixed(Option<GitRunner>),
}

/// The git runner of the office, found on first use and shared by every
/// service that runs git (0016 D9). `None` when git is missing or too old.
pub struct LazyGitRunner {
    /// A folder git must not be found in, as `find_program` takes it.
    lookup_folder: PathBuf,
    source: RunnerSource,
    runner: OnceLock<Option<GitRunner>>,
    helpers: HelperLaunch,
}

impl LazyGitRunner {
    /// Finds git on the login environment's `PATH` on first use.
    #[must_use]
    pub fn login(
        lookup_folder: PathBuf,
        environment: Arc<LoginEnvironment>,
        server_environment: Environment,
    ) -> Self {
        Self::from_source(
            lookup_folder,
            RunnerSource::Login {
                environment,
                server_environment,
            },
        )
    }

    /// Uses `runner`, or no git at all for `None`; for tests.
    #[must_use]
    pub fn fixed(runner: Option<GitRunner>) -> Self {
        Self::from_source(PathBuf::new(), RunnerSource::Fixed(runner))
    }

    fn from_source(lookup_folder: PathBuf, source: RunnerSource) -> Self {
        Self {
            lookup_folder,
            source,
            runner: OnceLock::new(),
            helpers: HelperLaunch::direct(),
        }
    }

    /// Starts every git run through `helpers`.
    #[must_use]
    pub fn with_helpers(mut self, helpers: HelperLaunch) -> Self {
        self.helpers = helpers;
        self
    }

    /// The runner, or `None` without a usable git.
    #[must_use]
    pub fn get(&self) -> Option<&GitRunner> {
        self.find().ok().flatten()
    }

    /// As `get`, with the failure when git did not start; the next use asks
    /// it again.
    ///
    /// # Errors
    /// `GitFailure::Start`.
    pub fn find(&self) -> Result<Option<&GitRunner>, GitFailure> {
        if let Some(known) = self.runner.get() {
            return Ok(known.as_ref());
        }
        let found = match &self.source {
            RunnerSource::Fixed(runner) => runner.clone(),
            RunnerSource::Login {
                environment,
                server_environment,
            } => login_runner(&self.lookup_folder, environment, server_environment),
        };
        let runner = match found {
            Some(runner) => {
                let runner = runner.with_helpers(self.helpers.clone());
                runner.supported_version()?.then_some(runner)
            }
            None => None,
        };
        Ok(self.runner.get_or_init(|| runner).as_ref())
    }
}

fn login_runner(
    lookup_folder: &Path,
    environment: &LoginEnvironment,
    server_environment: &Environment,
) -> Option<GitRunner> {
    let login = environment.resolve(server_environment).variables;
    let program = find_program(GIT_PROGRAM, &login, lookup_folder)?;
    Some(GitRunner::new(program, &login))
}

/// A path that does not depend on the working folder of the process.
#[must_use]
pub fn absolute(path: PathBuf) -> PathBuf {
    // A relative folder would make the hooks path relative to each
    // worktree and put new worktrees inside the repository.
    std::path::absolute(&path).unwrap_or(path)
}

const FILTER_SECTION: &str = "filter.";
/// Each filter driver's commands emptied and its required flag off: git then
/// compares the plain file and runs no filter program.
const FILTER_SWITCHES: [&str; 4] = ["clean=", "smudge=", "process=", "required=false"];
/// `-c` switches that turn off every filter driver the configuration of
/// `folder` names, so a read runs no program an agent could write into the
/// shared configuration (0010 D1 allows filters for `worktree add` only).
///
/// # Errors
/// The reason, when the configuration cannot be read or names a driver
/// that a switch cannot name.
pub fn filter_switches(runner: &GitRunner, folder: &Path) -> Result<Vec<String>, String> {
    let names = runner
        .read(folder, &["config", "--list", "--name-only", "-z"])
        .map_err(|failure| failure.reason())?;
    let mut drivers: Vec<&str> = names.split('\0').filter_map(filter_driver).collect();
    drivers.sort_unstable();
    drivers.dedup();
    if let Some(driver) = drivers.iter().find(|driver| driver.contains(['=', '\n'])) {
        return Err(format!("the filter driver {driver:?} cannot be turned off"));
    }
    Ok(drivers
        .iter()
        .flat_map(|driver| {
            FILTER_SWITCHES.iter().flat_map(move |switch| {
                [
                    "-c".to_owned(),
                    format!("{FILTER_SECTION}{driver}.{switch}"),
                ]
            })
        })
        .collect())
}

/// The driver of a `filter.<driver>.<key>` name; the driver may hold dots.
fn filter_driver(name: &str) -> Option<&str> {
    let (driver, _) = name.strip_prefix(FILTER_SECTION)?.rsplit_once('.')?;
    Some(driver)
}

/// The user's environment without any variable that would change which
/// repository git reads or make it ask for a credential, plus the fixed
/// variables.
#[must_use]
pub fn child_environment(login_environment: &Environment) -> Environment {
    let mut environment: Environment = login_environment
        .iter()
        .filter(|(name, _)| {
            !name.to_ascii_uppercase().starts_with(GIT_VARIABLE_PREFIX)
                && !ASKPASS_VARIABLES.contains(&name.to_ascii_uppercase().as_str())
        })
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect();
    for (name, value) in FIXED_VARIABLES {
        environment.insert(name.to_owned(), value.to_owned());
    }
    environment
}

/// The major and minor version of `git version` output, such as
/// `git version 2.45.1.windows.1` or `git version 2.39.3 (Apple Git-145)`.
#[must_use]
pub fn parse_version(output: &str) -> Option<(u32, u32)> {
    let version = output.trim().strip_prefix("git version ")?;
    let mut parts = version.split(['.', ' ']);
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    Some((major, minor))
}

/// git's error text as a user may read it: every `user:password@` part of a
/// URL removed, on one line, at most 500 characters.
#[must_use]
pub fn clean_reason(stderr: &str) -> String {
    let one_line = stderr.split_whitespace().collect::<Vec<_>>().join(" ");
    let cleaned = without_url_credentials(&one_line);
    // The repository partly controls this text; a control or bidirectional
    // format character could change how the client shows it.
    cleaned
        .chars()
        .filter(|character| !character.is_control() && !is_bidi_format(*character))
        .take(REASON_MAX_CHARS)
        .collect()
}

fn is_bidi_format(character: char) -> bool {
    matches!(character, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

fn without_url_credentials(text: &str) -> String {
    const SCHEME_END: &str = "://";
    let mut cleaned = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find(SCHEME_END) {
        let authority_start = start + SCHEME_END.len();
        cleaned.push_str(&rest[..authority_start]);
        rest = &rest[authority_start..];
        let authority_end = rest.find(['/', ' ', '\'', '"']).unwrap_or(rest.len());
        if let Some(at) = rest[..authority_end].rfind('@') {
            rest = &rest[at + 1..];
        }
    }
    cleaned.push_str(rest);
    cleaned
}

#[cfg(test)]
#[path = "git_runner.tests.rs"]
mod tests;
