// SPDX-License-Identifier: AGPL-3.0-or-later

//! Reads the name that a CLI keeps for a session (0102 D6). The files are
//! only read, from their end and at most `MAX_TAIL_BYTES`, on a thread of its
//! own, so a file operation that blocks holds nobody past the deadline. A
//! reason never holds a text of a file.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::time::Instant;

use agent_application::common::interfaces::PresenceQuery;
use agent_domain::services::program_stem;
use serde_json::Value;

use super::codex_sessions::sessions_folder;
use super::pi_sessions::{self, OwnedQuery, within};
use super::session_presence::{
    PI_STEM, REASON_NO_HOME, REASON_TIMED_OUT, claude_projects_folder, claude_transcript,
};

/// A name that is written before this many bytes of later lines is not
/// found; the office reads right after it gave the name.
const MAX_TAIL_BYTES: u64 = 4 * 1024 * 1024;
const CODEX_INDEX_FILE: &str = "session_index.jsonl";
const REASON_NOT_READ: &str = "the office does not read the session names of this CLI";
const REASON_NO_SESSION_FILE: &str = "the CLI stores no such session yet";
const REASON_UNREADABLE: &str = "the session data of the CLI cannot be read";

/// How a CLI writes a name: a line of JSON whose `marker` fields have these
/// values holds it in `name_field`. The last such line counts.
struct NameLine<'a> {
    marker: (&'a str, &'a str),
    name_field: &'a str,
}

pub(super) fn read(query: &PresenceQuery<'_>, deadline: Instant) -> Result<Option<String>, String> {
    let owned = OwnedQuery::of(query);
    within(deadline, move || read_now(&owned.as_query(), deadline))
        .unwrap_or_else(|| Err(REASON_TIMED_OUT.to_owned()))
}

fn read_now(query: &PresenceQuery<'_>, deadline: Instant) -> Result<Option<String>, String> {
    match program_stem(query.program).as_deref() {
        Some("claude") => {
            let projects = claude_projects_folder(query)?;
            let transcript = claude_transcript(query, &projects, deadline)?
                .ok_or_else(|| REASON_NO_SESSION_FILE.to_owned())?;
            let line = NameLine {
                marker: ("type", "custom-title"),
                name_field: "customTitle",
            };
            last_name(&transcript, &line)
        }
        Some("codex") => {
            let sessions =
                sessions_folder(query.environment).ok_or_else(|| REASON_NO_HOME.to_owned())?;
            let line = NameLine {
                marker: ("id", query.cli_session_id),
                name_field: "thread_name",
            };
            last_name(&sessions.with_file_name(CODEX_INDEX_FILE), &line)
        }
        Some(PI_STEM) => {
            let session = pi_sessions::session_file(query, deadline)?
                .ok_or_else(|| REASON_NO_SESSION_FILE.to_owned())?;
            let line = NameLine {
                marker: ("type", "session_info"),
                name_field: "name",
            };
            last_name(&session, &line)
        }
        _ => Err(REASON_NOT_READ.to_owned()),
    }
}

fn last_name(file: &Path, wanted: &NameLine<'_>) -> Result<Option<String>, String> {
    let tail = tail_of(file).map_err(|_| REASON_UNREADABLE.to_owned())?;
    Ok(tail
        .split(|byte| *byte == b'\n')
        .rev()
        .find_map(|line| name_in(line, wanted)))
}

fn name_in(line: &[u8], wanted: &NameLine<'_>) -> Option<String> {
    let line: Value = serde_json::from_slice(line).ok()?;
    let (field, value) = wanted.marker;
    if line.get(field)?.as_str()? != value {
        return None;
    }
    line.get(wanted.name_field)?.as_str().map(str::to_owned)
}

/// The end of a regular file. A first line that the cut leaves half is no
/// JSON, so it never counts.
fn tail_of(file: &Path) -> std::io::Result<Vec<u8>> {
    // A named pipe would block the open, and a link could lead anywhere.
    if !std::fs::symlink_metadata(file)?.is_file() {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    let mut opened = File::open(file)?;
    let length = opened.metadata()?.len();
    opened.seek(SeekFrom::Start(length.saturating_sub(MAX_TAIL_BYTES)))?;
    let mut tail = Vec::new();
    opened.take(MAX_TAIL_BYTES).read_to_end(&mut tail)?;
    Ok(tail)
}

#[cfg(test)]
#[path = "stored_title.tests.rs"]
mod tests;
