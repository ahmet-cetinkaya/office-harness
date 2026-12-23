// SPDX-License-Identifier: AGPL-3.0-or-later

//! Gives an `opencode` session its title once the session exists (0052 D11,
//! amendment A2). `opencode` creates the session on the first input, so the
//! title is set by the CLI's own commands as separate processes, never by
//! typing into the terminal (FR-021).

use std::process::{ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use agent_application::common::interfaces::{SessionTitler, TitleQuery};
use agent_domain::services::program_stem;
use serde_json::{Value, json};

use super::opencode_model::runs_own_server;
use super::session_presence::{STDERR_LIMIT_BYTES, first_line, opencode_global_arguments};
use crate::services::bounded_child::{
    bounded_reader, end_tree, exited_output, own_process_group, wait_until,
};
use crate::services::helper_launch::HelperLaunch;

/// How long the three steps may take together.
const DEFAULT_TIME_LIMIT: Duration = Duration::from_secs(10);
const POLL_INTERVAL: Duration = Duration::from_millis(500);
const OPENCODE_PROGRAM: &str = "opencode";
/// A list of sessions is read whole; a longer one is cut and reads as
/// "session not listed".
const LIST_LIMIT_BYTES: usize = 8 * 1024 * 1024;
const ID_FIELD: &str = "id";
const TITLE_FIELD: &str = "title";
const SESSION_PATH_PREFIX: &str = "/api/session/";

const REASON_NO_TITLE_COMMAND: &str = "the CLI has no title command";
const REASON_STANDALONE: &str =
    "the session runs on its own server (--standalone), so no other process can reach it";

/// The title command of each supported CLI; only `opencode` has one.
pub struct CliSessionTitler {
    time_limit: Duration,
    helpers: HelperLaunch,
}

impl CliSessionTitler {
    #[must_use]
    pub fn new() -> Self {
        Self::with_time_limit(DEFAULT_TIME_LIMIT)
    }

    /// A shorter (or longer) limit for all three steps together.
    #[must_use]
    pub fn with_time_limit(time_limit: Duration) -> Self {
        Self {
            time_limit,
            helpers: HelperLaunch::direct(),
        }
    }

    /// Starts the CLI through `helpers`.
    #[must_use]
    pub fn with_helpers(mut self, helpers: HelperLaunch) -> Self {
        self.helpers = helpers;
        self
    }
}

impl Default for CliSessionTitler {
    fn default() -> Self {
        Self::new()
    }
}

impl SessionTitler for CliSessionTitler {
    fn set_title(&self, query: &TitleQuery<'_>) -> Result<(), String> {
        if program_stem(query.program).as_deref() != Some(OPENCODE_PROGRAM) {
            return Err(REASON_NO_TITLE_COMMAND.to_owned());
        }
        if runs_own_server(query.fixed_arguments, query.flags) {
            return Err(REASON_STANDALONE.to_owned());
        }
        let run = Run {
            query,
            helpers: &self.helpers,
            global_arguments: opencode_global_arguments(query.fixed_arguments),
            time_limit: self.time_limit,
            deadline: Instant::now() + self.time_limit,
        };
        run.wait_for_session(|session| id_of(session) == Some(query.cli_session_id))?;
        run.patch_title()?;
        run.wait_for_session(|session| {
            id_of(session) == Some(query.cli_session_id)
                && session.get(TITLE_FIELD).and_then(Value::as_str) == Some(query.title)
        })
    }
}

/// What one process of `opencode` left behind.
struct Finished {
    status: ExitStatus,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

/// One `set_title` call: the processes share the call's deadline.
struct Run<'a> {
    helpers: &'a HelperLaunch,
    query: &'a TitleQuery<'a>,
    global_arguments: Vec<&'a str>,
    time_limit: Duration,
    deadline: Instant,
}

impl Run<'_> {
    /// Lists sessions until one satisfies `wanted`. A list that fails or
    /// cannot be read is tried again: the server may still be starting.
    fn wait_for_session(&self, wanted: impl Fn(&Value) -> bool) -> Result<(), String> {
        loop {
            let listed = self.run(&["session", "list", "--format", "json"])?;
            if listed.is_some_and(|finished| {
                finished.status.success() && any_session(&finished.stdout, &wanted)
            }) {
                return Ok(());
            }
            self.pause()?;
        }
    }

    fn patch_title(&self) -> Result<(), String> {
        let path = format!("{SESSION_PATH_PREFIX}{}", self.query.cli_session_id);
        let body = json!({ TITLE_FIELD: self.query.title }).to_string();
        let finished = self
            .run(&["api", "PATCH", &path, "-d", &body])?
            .ok_or_else(|| self.timed_out())?;
        if finished.status.success() {
            return Ok(());
        }
        Err(first_line(&finished.stderr)
            .unwrap_or_else(|| format!("the CLI exited with {}", finished.status)))
    }

    /// Runs one process. `None` means the deadline passed and the process
    /// tree was ended.
    fn run(&self, arguments: &[&str]) -> Result<Option<Finished>, String> {
        let program = self.query.program;
        let mut command = self.helpers.command(program)?;
        command
            .args(arguments)
            .args(&self.global_arguments)
            .current_dir(self.query.working_folder)
            .env_clear()
            .envs(
                self.query
                    .environment
                    .iter()
                    .map(|(key, value)| (key, value)),
            )
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        own_process_group(&mut command);
        let mut child = command
            .spawn()
            .map_err(|error| format!("{program} could not start: {error}"))?;
        let stdout = child
            .stdout
            .take()
            .map(|pipe| bounded_reader(pipe, LIST_LIMIT_BYTES));
        let stderr = child
            .stderr
            .take()
            .map(|pipe| bounded_reader(pipe, STDERR_LIMIT_BYTES));
        if !wait_until(&mut child, self.deadline) {
            end_tree(&mut child);
            return Ok(None);
        }
        let (stdout_read, stderr_bytes) =
            exited_output(&mut child, stdout.as_ref(), stderr.as_ref());
        let status = child
            .wait()
            .map_err(|error| format!("the exit of {program} is unknown: {error}"))?;
        Ok(Some(Finished {
            status,
            stdout: stdout_read.map_or_else(Vec::new, |(bytes, _)| bytes),
            stderr: stderr_bytes,
        }))
    }

    /// Waits one poll interval, or fails when the deadline comes first.
    fn pause(&self) -> Result<(), String> {
        let remaining = self.deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(self.timed_out());
        }
        thread::sleep(remaining.min(POLL_INTERVAL));
        Ok(())
    }

    fn timed_out(&self) -> String {
        format!("no title after {} seconds", self.time_limit.as_secs_f64())
    }
}

fn id_of(session: &Value) -> Option<&str> {
    session.get(ID_FIELD).and_then(Value::as_str)
}

fn any_session(list: &[u8], wanted: impl Fn(&Value) -> bool) -> bool {
    serde_json::from_slice::<Value>(list)
        .ok()
        .and_then(|value| {
            value
                .as_array()
                .map(|sessions| sessions.iter().any(&wanted))
        })
        .unwrap_or(false)
}

#[cfg(test)]
#[path = "session_titler.tests.rs"]
mod tests;
