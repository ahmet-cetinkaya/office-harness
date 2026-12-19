// SPDX-License-Identifier: AGPL-3.0-or-later

//! Where `agy` (Antigravity CLI 1.4) keeps its conversations. A
//! conversation is `conversations/<id>.db` in the CLI's data folder, made at
//! the first submit; the folder it works in is in the CLI's summary index,
//! `conversation_summaries.db`, as a list of `file://` addresses. Both are
//! only listed and read (FR-021): the index is opened read only.

use std::path::{Path, PathBuf};
use std::sync::Once;
use std::time::Duration;

use rusqlite::{Connection, ErrorCode, OpenFlags, OptionalExtension};
use serde_json::Value;

use super::codex_sessions::{SessionFile, SessionLayout, SessionMeta, is_uuid};

const HOME_VARIABLES: [&str; 2] = ["HOME", "USERPROFILE"];
const SETTINGS_FOLDER: &str = ".gemini";
const DATA_FOLDER: &str = "antigravity-cli";
const CONVERSATIONS_FOLDER: &str = "conversations";
const CONVERSATION_EXTENSION: &str = "db";
const SUMMARIES_FILE: &str = "conversation_summaries.db";
const WORKSPACES_OF_CONVERSATION: &str =
    "SELECT workspace_uris FROM conversation_summaries WHERE conversation_id = ?1";
/// The CLI writes the index while it runs; a read waits this long for it.
const BUSY_WAIT: Duration = Duration::from_millis(100);
const FILE_ADDRESS_PREFIX: &str = "file://";
const PERCENT_SIGN: u8 = b'%';
const HEX_RADIX: u32 = 16;

/// The conversations folder of `agy` for this environment: the CLI's data
/// folder in the home folder.
#[must_use]
pub fn conversations_folder(environment: &[(String, String)]) -> Option<PathBuf> {
    let home = HOME_VARIABLES.iter().find_map(|name| {
        environment
            .iter()
            .find(|(key, value)| key == name && !value.is_empty())
            .map(|(_, value)| PathBuf::from(value))
    })?;
    Some(
        home.join(SETTINGS_FOLDER)
            .join(DATA_FOLDER)
            .join(CONVERSATIONS_FOLDER),
    )
}

/// The id of a conversation file of `agy`, `<uuid>.db`; `None` for any
/// other file.
#[must_use]
pub fn conversation_id(path: &Path) -> Option<&str> {
    let has_extension = path
        .extension()
        .is_some_and(|extension| extension == CONVERSATION_EXTENSION);
    path.file_stem()
        .and_then(|stem| stem.to_str())
        .filter(|stem| has_extension && is_uuid(stem))
}

/// `agy`: one file in the conversations folder for each conversation.
pub struct AgyLayout;

impl SessionLayout for AgyLayout {
    fn depth(&self) -> usize {
        0
    }

    fn is_session_file(&self, path: &Path) -> bool {
        conversation_id(path).is_some()
    }

    /// The id is the file's name; the folder comes from the index, which
    /// may get the conversation's row a moment after the file.
    fn read(&self, file: &Path) -> SessionFile {
        let Some(id) = conversation_id(file) else {
            return SessionFile::Rejected;
        };
        let Some(index) = file.parent().and_then(Path::parent) else {
            return SessionFile::Rejected;
        };
        match workspaces_of(&index.join(SUMMARIES_FILE), id) {
            Ok(Some(workspaces)) => {
                folders_of(&workspaces).map_or(SessionFile::Rejected, |working_folders| {
                    SessionFile::Session(SessionMeta {
                        id: id.to_owned(),
                        working_folders,
                    })
                })
            }
            Ok(None) => SessionFile::Incomplete,
            Err(error) => {
                report_unreadable_index_once(&error);
                SessionFile::Incomplete
            }
        }
    }
}

/// An index that cannot be read, such as a write-ahead-log index whose `-shm`
/// file cannot be opened read only, ends every read as no id. That stays the
/// result (it is safe), but the cause is printed once for the process, so the
/// missing id can be diagnosed without a line for each poll. A busy or locked
/// index is only the CLI writing, so it never uses up that one report.
#[allow(
    clippy::print_stderr,
    reason = "the server has no logging crate; its errors go to the error stream"
)]
fn report_unreadable_index_once(error: &rusqlite::Error) {
    static REPORTED: Once = Once::new();
    if is_transient(error) {
        return;
    }
    REPORTED.call_once(|| eprintln!("agy: the conversation index cannot be read: {error}"));
}

/// A read that failed only because the CLI held the index at that moment.
fn is_transient(error: &rusqlite::Error) -> bool {
    matches!(
        error,
        rusqlite::Error::SqliteFailure(failure, _)
            if matches!(failure.code, ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked)
    )
}

/// The `workspace_uris` of the conversation's row, or `None` before the CLI
/// wrote the row.
fn workspaces_of(index: &Path, id: &str) -> rusqlite::Result<Option<String>> {
    let connection = Connection::open_with_flags(
        index,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    connection.busy_timeout(BUSY_WAIT)?;
    connection
        .query_row(WORKSPACES_OF_CONVERSATION, [id], |row| row.get(0))
        .optional()
}

/// The folder that `agy` started in and the folders of `--add-dir`, in the
/// sorted order that `agy` 1.4.8 writes, so the first one is not always the
/// folder it started in. `None` when the list or an address cannot be read.
fn folders_of(workspaces: &str) -> Option<Vec<PathBuf>> {
    let addresses: Value = serde_json::from_str(workspaces).ok()?;
    let folders: Vec<PathBuf> = addresses
        .as_array()?
        .iter()
        .map(|address| address.as_str().and_then(path_of_file_address))
        .collect::<Option<_>>()?;
    (!folders.is_empty()).then_some(folders)
}

/// The path of a `file://` address: `file:///home/a%20b` is `/home/a b`,
/// and `file:///C:/work` is `C:/work`.
fn path_of_file_address(address: &str) -> Option<PathBuf> {
    let path = percent_decoded(address.strip_prefix(FILE_ADDRESS_PREFIX)?)?;
    let path = if starts_with_drive_letter(&path) {
        &path[1..]
    } else {
        &path
    };
    Some(PathBuf::from(path))
}

/// `/C:/...`: a Windows path behind the slash of the address.
fn starts_with_drive_letter(path: &str) -> bool {
    matches!(path.as_bytes(), [b'/', letter, b':', ..] if letter.is_ascii_alphabetic())
}

/// The text with each `%XX` replaced by its byte; `None` for a broken escape
/// or a result that is not UTF-8.
fn percent_decoded(text: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.bytes();
    while let Some(byte) = rest.next() {
        if byte != PERCENT_SIGN {
            bytes.push(byte);
            continue;
        }
        let high = char::from(rest.next()?).to_digit(HEX_RADIX)?;
        let low = char::from(rest.next()?).to_digit(HEX_RADIX)?;
        bytes.push(u8::try_from(high * HEX_RADIX + low).ok()?);
    }
    String::from_utf8(bytes).ok()
}

#[cfg(test)]
#[path = "agy_sessions.tests.rs"]
mod tests;
