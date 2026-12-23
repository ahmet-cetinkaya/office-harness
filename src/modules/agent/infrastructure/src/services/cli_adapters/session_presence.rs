// SPDX-License-Identifier: AGPL-3.0-or-later

//! Tells whether a CLI still has a session (0052 D10). Files of the CLI are
//! only listed and read; the one process that runs (`opencode session
//! export`) never writes either, and nothing types into a terminal (FR-021).

use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use agent_application::common::interfaces::{Presence, PresenceQuery, SessionPresence};
use agent_domain::services::program_stem;
use serde_json::Value;

use super::agy_sessions::{conversation_id, conversations_folder};
use super::codex_sessions::{is_session_file, sessions_folder};
use super::opencode_server::options_of;
use super::pi_sessions;
use crate::services::bounded_child::{
    bounded_reader, end_tree, exited_output, own_process_group, wait_until,
};
use crate::services::helper_launch::{HelperLaunch, NOT_STARTED_UNHIDDEN};

/// How long one check may take.
const DEFAULT_TIME_LIMIT: Duration = Duration::from_secs(10);
pub(super) const PI_STEM: &str = "pi";
const HOME_VARIABLES: [&str; 2] = ["HOME", "USERPROFILE"];
const CLAUDE_CONFIG_VARIABLE: &str = "CLAUDE_CONFIG_DIR";
const CLAUDE_FOLDER: &str = ".claude";
const CLAUDE_PROJECTS_FOLDER: &str = "projects";
/// `projects/<folder>/<id>.jsonl`: one folder below `projects`.
const CLAUDE_DEPTH: usize = 1;
const TRANSCRIPT_EXTENSION: &str = "jsonl";
const CODEX_ARCHIVE_FOLDER: &str = "archived_sessions";
/// Sessions live in `sessions/<year>/<month>/<day>/`.
const CODEX_DEPTH: usize = 4;
const GEMINI_HOME_VARIABLE: &str = "GEMINI_CLI_HOME";
const GEMINI_FOLDER: &str = ".gemini";
const GEMINI_TEMP_FOLDER: &str = "tmp";
/// `tmp/<project>/chats/session-*.jsonl`.
const GEMINI_DEPTH: usize = 2;
const GEMINI_CHATS_FOLDER: &str = "chats";
const GEMINI_FILE_PREFIX: &str = "session-";
const GEMINI_ID_FIELD: &str = "sessionId";
/// A chat file names its session in its first line; the read of a longer
/// line stops here.
pub(super) const MAX_FIRST_LINE_BYTES: u64 = 1024 * 1024;
pub(super) const OPENCODE_SERVER_FLAG: &str = "--server";
pub(super) const OPENCODE_STANDALONE_FLAG: &str = "--standalone";
pub(super) const STDERR_LIMIT_BYTES: usize = 4096;

pub(super) const REASON_NO_HOME: &str = "the home folder of the CLI is not known";
pub(super) const REASON_TIMED_OUT: &str = "the check timed out";
const REASON_UNSUPPORTED: &str = "the CLI cannot reopen a session";
const REASON_NO_ID: &str = "the session has no id";

/// The check of each supported CLI, chosen by the program's name as
/// `CliAdapterRegistry` does.
pub struct CliSessionPresence {
    time_limit: Duration,
    helpers: HelperLaunch,
}

impl CliSessionPresence {
    #[must_use]
    pub fn new(helpers: HelperLaunch) -> Self {
        Self::with_time_limit(DEFAULT_TIME_LIMIT, helpers)
    }

    /// A shorter (or longer) limit for every check: the process of `opencode`
    /// and the reads of the others.
    #[must_use]
    pub fn with_time_limit(time_limit: Duration, helpers: HelperLaunch) -> Self {
        Self {
            time_limit,
            helpers,
        }
    }
}

impl SessionPresence for CliSessionPresence {
    fn check(&self, query: &PresenceQuery<'_>) -> Presence {
        if query.cli_session_id.is_empty() {
            return Presence::Missing(REASON_NO_ID.to_owned());
        }
        // One deadline for the whole check, whichever CLI it asks.
        let deadline = Instant::now() + self.time_limit;
        let outcome = match program_stem(query.program).as_deref() {
            Some(PI_STEM) => return pi_sessions::check_within(query, deadline),
            Some("agy") => check_agy(query, deadline),
            Some("claude") => check_claude(query, deadline),
            Some("codex") => check_codex(query, deadline),
            Some("gemini") => check_gemini(query, deadline),
            Some("opencode") => self.check_opencode(query),
            _ => Err(REASON_UNSUPPORTED.to_owned()),
        };
        match outcome {
            Ok(()) => Presence::Present,
            // The CLI was not asked, so nothing says the session is gone.
            Err(reason) if reason.contains(NOT_STARTED_UNHIDDEN) => Presence::Unchecked(reason),
            Err(reason) => Presence::Missing(reason),
        }
    }
}

/// `agy` keeps each conversation in `conversations/<id>.db`.
fn check_agy(query: &PresenceQuery<'_>, deadline: Instant) -> Result<(), String> {
    let conversations =
        conversations_folder(query.environment).ok_or_else(|| REASON_NO_HOME.to_owned())?;
    let found = files_under(&conversations, 0, deadline)?
        .iter()
        .any(|file| conversation_id(file) == Some(query.cli_session_id));
    found_or(found, || {
        format!(
            "no conversation file of session {} in {}",
            query.cli_session_id,
            conversations.display()
        )
    })
}

fn check_claude(query: &PresenceQuery<'_>, deadline: Instant) -> Result<(), String> {
    let projects = claude_projects_folder(query)?;
    let transcript = claude_transcript(query, &projects, deadline)?;
    found_or(transcript.is_some(), || {
        format!(
            "no transcript of session {} in {}",
            query.cli_session_id,
            projects.display()
        )
    })
}

pub(super) fn claude_projects_folder(query: &PresenceQuery<'_>) -> Result<PathBuf, String> {
    let config = variable(query.environment, CLAUDE_CONFIG_VARIABLE)
        .or_else(|| home_folder(query.environment).map(|home| home.join(CLAUDE_FOLDER)))
        .ok_or_else(|| REASON_NO_HOME.to_owned())?;
    Ok(config.join(CLAUDE_PROJECTS_FOLDER))
}

/// The transcript of the session, or `None` when `projects` holds none.
pub(super) fn claude_transcript(
    query: &PresenceQuery<'_>,
    projects: &Path,
    deadline: Instant,
) -> Result<Option<PathBuf>, String> {
    let transcript = format!("{}.{TRANSCRIPT_EXTENSION}", query.cli_session_id);
    Ok(files_under(projects, CLAUDE_DEPTH, deadline)?
        .into_iter()
        .find(|file| file_name(file) == Some(transcript.as_str())))
}

fn check_codex(query: &PresenceQuery<'_>, deadline: Instant) -> Result<(), String> {
    let sessions = sessions_folder(query.environment).ok_or_else(|| REASON_NO_HOME.to_owned())?;
    if files_under(&sessions, CODEX_DEPTH, deadline)?
        .iter()
        .any(|file| is_rollout_of(file, query.cli_session_id))
    {
        return Ok(());
    }
    // `codex resume` of an archived session stops at a confirm prompt (A4).
    let archived = sessions
        .parent()
        .map(|home| home.join(CODEX_ARCHIVE_FOLDER))
        .and_then(|folder| files_under(&folder, CODEX_DEPTH, deadline).ok())
        .is_some_and(|files| {
            files
                .iter()
                .any(|file| is_rollout_of(file, query.cli_session_id))
        });
    Err(if archived {
        format!("session {} is archived", query.cli_session_id)
    } else {
        format!(
            "no session file of session {} in {}",
            query.cli_session_id,
            sessions.display()
        )
    })
}

fn check_gemini(query: &PresenceQuery<'_>, deadline: Instant) -> Result<(), String> {
    let home = variable(query.environment, GEMINI_HOME_VARIABLE)
        .or_else(|| home_folder(query.environment))
        .ok_or_else(|| REASON_NO_HOME.to_owned())?;
    let temporary = home.join(GEMINI_FOLDER).join(GEMINI_TEMP_FOLDER);
    // `gemini --list-sessions` would send a model request and delete empty
    // sessions, so the chat files are read instead (A3).
    let chats: Vec<PathBuf> = files_under(&temporary, GEMINI_DEPTH, deadline)?
        .into_iter()
        .filter(|file| is_gemini_chat(file))
        .collect();
    let found = any_before(&chats, deadline, |file| {
        first_line_names_session(file, query.cli_session_id)
    })?;
    found_or(found, || {
        format!(
            "no chat file of session {} in {}",
            query.cli_session_id,
            temporary.display()
        )
    })
}

impl CliSessionPresence {
    /// `opencode` creates a missing session on `--session`, so the id is
    /// exported first: the export fails for an id that does not exist.
    fn check_opencode(&self, query: &PresenceQuery<'_>) -> Result<(), String> {
        let mut command = self.helpers.command(query.program)?;
        command
            .args(["session", "export"])
            .args(opencode_global_arguments(
                query.fixed_arguments,
                query.flags,
            ))
            .arg(query.cli_session_id)
            .current_dir(query.working_folder)
            .env_clear()
            .envs(query.environment.iter().map(|(key, value)| (key, value)))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        own_process_group(&mut command);
        let mut child = command
            .spawn()
            .map_err(|error| format!("{} could not start: {error}", query.program))?;
        let stderr = child
            .stderr
            .take()
            .map(|pipe| bounded_reader(pipe, STDERR_LIMIT_BYTES));
        if !wait_until(&mut child, Instant::now() + self.time_limit) {
            end_tree(&mut child);
            return Err(REASON_TIMED_OUT.to_owned());
        }
        let (_, stderr_bytes) = exited_output(&mut child, None, stderr.as_ref());
        let status = child
            .wait()
            .map_err(|error| format!("the exit of {} is unknown: {error}", query.program))?;
        if status.success() {
            return Ok(());
        }
        Err(first_line(&stderr_bytes).unwrap_or_else(|| format!("the CLI exited with {status}")))
    }
}

/// The options that choose which `opencode` server answers a helper command:
/// the server that the agent's command or additions name, else one of the
/// command's own, so that it runs inside the office's hiding (0080/FR-010).
/// Both are global options, so the CLI accepts them after the subcommand.
pub(super) fn opencode_global_arguments<'a>(
    fixed_arguments: &'a [String],
    flags: &'a [String],
) -> Vec<&'a str> {
    let mut selected = Vec::new();
    let mut arguments = options_of(fixed_arguments)
        .iter()
        .chain(options_of(flags))
        .map(String::as_str);
    while let Some(argument) = arguments.next() {
        if argument == OPENCODE_SERVER_FLAG {
            selected.push(argument);
            selected.extend(arguments.next());
        } else if argument.starts_with("--server=") {
            selected.push(argument);
        }
    }
    if selected.is_empty() {
        selected.push(OPENCODE_STANDALONE_FLAG);
    }
    selected
}

pub(super) fn first_line(bytes: &[u8]) -> Option<String> {
    String::from_utf8_lossy(bytes)
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_owned)
}

/// Whether one of `files` matches; reading stops at `deadline` and answers
/// as a timed-out export does.
fn any_before(
    files: &[PathBuf],
    deadline: Instant,
    matches: impl Fn(&Path) -> bool,
) -> Result<bool, String> {
    for file in files {
        if Instant::now() >= deadline {
            return Err(REASON_TIMED_OUT.to_owned());
        }
        if matches(file) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn found_or(found: bool, reason: impl FnOnce() -> String) -> Result<(), String> {
    if found { Ok(()) } else { Err(reason()) }
}

fn variable(environment: &[(String, String)], name: &str) -> Option<PathBuf> {
    environment
        .iter()
        .find(|(key, value)| key == name && !value.is_empty())
        .map(|(_, value)| PathBuf::from(value))
}

pub(super) fn home_folder(environment: &[(String, String)]) -> Option<PathBuf> {
    HOME_VARIABLES
        .iter()
        .find_map(|name| variable(environment, name))
}

fn file_name(path: &Path) -> Option<&str> {
    path.file_name().and_then(|name| name.to_str())
}

fn is_rollout_of(file: &Path, session_id: &str) -> bool {
    is_session_file(file) && file_name(file).is_some_and(|name| name.contains(session_id))
}

fn is_gemini_chat(file: &Path) -> bool {
    let in_chats_folder = file
        .parent()
        .and_then(Path::file_name)
        .is_some_and(|name| name == GEMINI_CHATS_FOLDER);
    in_chats_folder
        && file_name(file).is_some_and(|name| name.starts_with(GEMINI_FILE_PREFIX))
        && file
            .extension()
            .is_some_and(|extension| extension == TRANSCRIPT_EXTENSION)
}

/// Whether the first line of the file is JSON whose `sessionId` is the id.
/// A file that cannot be read or parsed is not a chat of the session.
fn first_line_names_session(file: &Path, session_id: &str) -> bool {
    let Ok(opened) = fs::File::open(file) else {
        return false;
    };
    let mut line = String::new();
    let mut reader = BufReader::new(opened.take(MAX_FIRST_LINE_BYTES));
    if reader.read_line(&mut line).is_err() {
        return false;
    }
    serde_json::from_str::<Value>(line.trim())
        .ok()
        .and_then(|value| {
            value
                .get(GEMINI_ID_FIELD)
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .is_some_and(|id| id == session_id)
}

/// The regular files under `root`, descending at most `depth` folders. A
/// root that cannot be listed is the error; a folder below it that cannot be
/// listed holds no session of ours. Links are neither followed nor listed.
/// A walk that reaches `deadline` answers as a timed-out export does.
fn files_under(root: &Path, depth: usize, deadline: Instant) -> Result<Vec<PathBuf>, String> {
    let entries = fs::read_dir(root)
        .map_err(|error| format!("{} cannot be read: {error}", root.display()))?;
    let mut files = Vec::new();
    for entry in entries.flatten() {
        if Instant::now() >= deadline {
            return Err(REASON_TIMED_OUT.to_owned());
        }
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_file() {
            files.push(entry.path());
        } else if kind.is_dir() && depth > 0 {
            files.extend(files_under(&entry.path(), depth - 1, deadline).unwrap_or_default());
        }
    }
    // A folder below that gave up at the deadline was swallowed above.
    if Instant::now() >= deadline {
        return Err(REASON_TIMED_OUT.to_owned());
    }
    Ok(files)
}

#[cfg(test)]
#[path = "session_presence.tests.rs"]
mod tests;
