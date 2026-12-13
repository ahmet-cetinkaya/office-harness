// SPDX-License-Identifier: AGPL-3.0-or-later

//! The incremental reader of a conversation record. It finds the record of a
//! CLI session under `<config>/projects` through the checked open of
//! `private-fs`, reads it from the kept position, and counts the model calls
//! by their call id. Of a line it parses `type`, `timestamp`, `message.id`,
//! `message.usage`, and `isSidechain` and nothing else, so no text of the
//! conversation is kept, returned, or logged. This module has no log output,
//! and no parse error text leaves it: a failed parse is only a reading state.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::marker::PhantomData;
use std::path::Path;

use jiff::tz::TimeZone;
use kernel::Timestamp;
use private_fs::{BeneathRefusal, FileIdentity, OpenedFile, list_folders_beneath, open_beneath};
use serde::de::value::MapAccessDeserializer;
use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use usage_domain::{NoReading, TokenCounts, hour_start, is_cli_session_id};

/// One read takes at most 16 MiB.
const READ_WINDOW_BYTES: u64 = 16 * 1024 * 1024;
/// The longest line that is parsed, so that it and its line feed fit in one
/// read; a longer line is skipped and noted.
pub const MAX_READ_BYTES: u64 = READ_WINDOW_BYTES - 1;

const PROJECTS_FOLDER: &str = "projects";
const RECORD_EXTENSION: &str = "jsonl";
const ASSISTANT_KIND: &str = "assistant";
const LINE_FEED: u8 = b'\n';
const OBJECT_START: u8 = b'{';
/// The CLI cuts a project folder name that is longer than this and adds a
/// hash, which the office cannot compute, so a long name is matched by its
/// first part.
const PROJECT_NAME_LIMIT: usize = 200;
const PROJECT_NAME_FILLER: char = '-';
/// A call id is kept in memory, so its length has a bound.
const MAX_CALL_ID_BYTES: usize = 256;
/// How far past the read time a call may be timed, for a clock that runs a
/// little ahead. A later time is not a time the office knows: its hour would
/// never leave the history.
const MAX_CALL_TIME_LEAD_MILLIS: i64 = 5 * 60 * 1000;
/// The most tokens of one kind that one call can have: far above the context
/// window of any model, and small enough that the sum of a call stays far
/// from `i64::MAX`. A larger count is not a count the office knows.
const MAX_CALL_TOKENS: u64 = 1_000_000_000;

/// The name that the CLI gives the project folder of a session: its working
/// folder path with every character that is not an ASCII letter or digit
/// replaced by `-` (research C5). The CLI cuts a name over the limit and adds
/// a hash; `is_project_folder_of` takes that into account.
#[must_use]
pub fn project_folder_name(working_folder: &Path) -> String {
    working_folder
        .to_string_lossy()
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character
            } else {
                PROJECT_NAME_FILLER
            }
        })
        .collect()
}

/// Whether `folder` is the CLI's folder for the working folder named
/// `expected` (the output of `project_folder_name`).
fn is_project_folder_of(expected: &str, folder: &str) -> bool {
    if expected.len() > PROJECT_NAME_LIMIT {
        folder
            .get(..PROJECT_NAME_LIMIT)
            .is_some_and(|start| is_same_folder_name(&expected[..PROJECT_NAME_LIMIT], start))
    } else {
        is_same_folder_name(expected, folder)
    }
}

/// Windows and macOS find a folder name in any case, so the folder on disk
/// can differ in case from the name the office builds, which is ASCII.
fn is_same_folder_name(expected: &str, folder: &str) -> bool {
    if cfg!(any(windows, target_os = "macos")) {
        expected.eq_ignore_ascii_case(folder)
    } else {
        expected == folder
    }
}

/// Where a session's record is and what to count from it.
pub struct RecordRequest<'a> {
    pub config_folder: &'a Path,
    pub cli_session_id: &'a str,
    /// The session's working folder, which names the project folder.
    pub working_folder: &'a Path,
    /// A call counts only when its time is at or after this.
    pub started_at: Timestamp,
    /// When set, a call counts only when its time is before this.
    pub ended_at: Option<Timestamp>,
    /// The zone that fixes the local hour of a call seen the first time.
    pub zone: &'a TimeZone,
    /// The time of the read: a call timed later than this by more than
    /// `MAX_CALL_TIME_LEAD_MILLIS` is an unknown form.
    pub read_at: Timestamp,
}

/// The reading state that one read gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordReadState {
    /// Every line read was of a known form.
    Counting,
    /// The good lines counted; the reason says why the state is not good.
    /// One of `NotYet`, `UnknownForm`, `RecordCheckFailed`, `RecordUnreadable`.
    Stale(NoReading),
}

/// A counted call, or the change of one by a later entry of the same id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CallChange {
    /// The time of the first entry seen of the call.
    pub at: Timestamp,
    /// The local hour of that time, fixed when the call was first seen.
    pub hour: Timestamp,
    pub counted_delta: i64,
    pub cache_read_delta: i64,
}

/// The result of one read.
///
/// When `more_data` is set the caller reads again at once and treats the
/// whole chain as one read: the worst state of the chain wins.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordRead {
    /// The read hit its limit, so the caller reads again at once.
    pub more_data: bool,
    pub changes: Vec<CallChange>,
    /// `None` when this read consumed no whole line and noted no long line,
    /// so it says nothing new and the caller keeps the earlier state.
    pub state: Option<RecordReadState>,
}

impl RecordRead {
    fn stale(reason: NoReading) -> Self {
        Self {
            more_data: false,
            changes: Vec::new(),
            state: Some(RecordReadState::Stale(reason)),
        }
    }
}

/// The kept state of one session: the pin of the record location, where each
/// of its CLI session ids is read, and the counted calls. The host owns one
/// per session and drops it after the final read.
#[derive(Debug, Default)]
pub struct SessionRecords {
    projects_identity: Option<FileIdentity>,
    cursors: HashMap<String, RecordCursor>,
    /// Keyed by call id for the whole session, so a record that is read
    /// again from 0 or found a second time counts no call twice.
    calls: HashMap<String, CountedCall>,
    /// Call ids whose first seen entry was outside the session, so no later
    /// entry of the same call counts in this session.
    excluded: HashSet<String>,
}

#[derive(Debug)]
struct RecordCursor {
    folder: String,
    identity: FileIdentity,
    /// Always just after a line feed, or inside a skipped long line.
    position: u64,
    skipping_long_line: bool,
}

#[derive(Debug)]
struct CountedCall {
    at: Timestamp,
    hour: Timestamp,
    counted: i64,
    cache_read: i64,
}

impl SessionRecords {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The calls whose own time is at or after `at`, each as the one change
    /// that holds all it counted so far.
    #[must_use]
    pub fn calls_from(&self, at: Timestamp) -> Vec<CallChange> {
        self.calls
            .values()
            .filter(|call| call.at >= at)
            .map(|call| CallChange {
                at: call.at,
                hour: call.hour,
                counted_delta: call.counted,
                cache_read_delta: call.cache_read,
            })
            .collect()
    }

    /// Reads what the record of the request's session got since the last
    /// read.
    pub fn read(&mut self, request: &RecordRequest<'_>) -> RecordRead {
        if !is_cli_session_id(request.cli_session_id) {
            return RecordRead::stale(NoReading::RecordCheckFailed);
        }
        let mut opened = match self.open_record(request) {
            Ok(opened) => opened,
            Err(reason) => return RecordRead::stale(reason),
        };
        let Some(cursor) = self.cursors.get_mut(request.cli_session_id) else {
            return RecordRead::stale(NoReading::RecordCheckFailed);
        };
        if cursor.identity != opened.identity || opened.len < cursor.position {
            *cursor = RecordCursor::new(cursor.folder.clone(), opened.identity);
        }
        let Ok(bytes) = opened.read_bounded(cursor.position) else {
            return RecordRead::stale(NoReading::RecordUnreadable);
        };
        let mut counter = LineCounter {
            request,
            calls: &mut self.calls,
            excluded: &mut self.excluded,
            changes: Vec::new(),
            lines_read: false,
            unknown_form: false,
        };
        cursor.advance(&bytes, &mut counter);
        RecordRead {
            more_data: len_u64(bytes.len()) >= READ_WINDOW_BYTES,
            state: counter.state(),
            changes: counter.changes,
        }
    }

    fn open_record(&mut self, request: &RecordRequest<'_>) -> Result<OpenedFile, NoReading> {
        let projects = request.config_folder.join(PROJECTS_FOLDER);
        let file_name = format!("{}.{RECORD_EXTENSION}", request.cli_session_id);
        let expected = project_folder_name(request.working_folder);
        let kept_folder = self
            .cursors
            .get(request.cli_session_id)
            .map(|cursor| cursor.folder.clone());
        if let Some(kept) = kept_folder {
            let reopened = self.reopen_kept(
                request.cli_session_id,
                &projects,
                &file_name,
                &kept,
                &expected,
            )?;
            if let Some(opened) = reopened {
                return Ok(opened);
            }
        }
        let (folder, opened) = self.find_record(&projects, &file_name, &expected)?;
        self.cursors.insert(
            request.cli_session_id.to_owned(),
            RecordCursor::new(folder, opened.identity),
        );
        Ok(opened)
    }

    /// Opens the record in the kept folder. A kept folder that is not the
    /// working folder's own is checked against the working folder's folder
    /// first, with one open and no listing, and the read moves there when the
    /// record is there (the per-call counting stops a double count). `None`
    /// means the record left the kept folder and is to be found again.
    fn reopen_kept(
        &mut self,
        cli_session_id: &str,
        projects: &Path,
        file_name: &str,
        kept: &str,
        expected: &str,
    ) -> Result<Option<OpenedFile>, NoReading> {
        if can_name_folder_exactly(expected) && !is_project_folder_of(expected, kept) {
            match self.open_in_folder(projects, expected, file_name) {
                Ok(opened) => {
                    self.cursors.insert(
                        cli_session_id.to_owned(),
                        RecordCursor::new(expected.to_owned(), opened.identity),
                    );
                    return Ok(Some(opened));
                }
                Err(BeneathRefusal::NotFound) => {}
                Err(refusal) => return Err(reason_of(refusal)),
            }
        }
        match self.open_in_folder(projects, kept, file_name) {
            Ok(opened) => Ok(Some(opened)),
            Err(BeneathRefusal::NotFound) => {
                // The record may come back in another folder.
                self.cursors.remove(cli_session_id);
                Ok(None)
            }
            Err(refusal) => Err(reason_of(refusal)),
        }
    }

    fn open_in_folder(
        &mut self,
        projects: &Path,
        folder: &str,
        file_name: &str,
    ) -> Result<OpenedFile, BeneathRefusal> {
        let opened = open_beneath(
            projects,
            self.projects_identity,
            &[folder, file_name],
            READ_WINDOW_BYTES,
        )?;
        if self.projects_identity.is_none() {
            self.projects_identity = opened.root_identity;
        }
        Ok(opened)
    }

    /// The record of the id in whichever project folder holds it. An id in no
    /// folder is not there yet; in two folders it is read from the folder of
    /// the session's working folder, else it fails the check. A folder that is
    /// not the working folder's own and that is refused is not there; only a
    /// refusal of the pinned location, of the matching folder, or of any
    /// folder when no name rule can decide fails the check.
    fn find_record(
        &mut self,
        projects: &Path,
        file_name: &str,
        expected: &str,
    ) -> Result<(String, OpenedFile), NoReading> {
        let (folders, root) =
            list_folders_beneath(projects, self.projects_identity).map_err(reason_of)?;
        self.projects_identity.get_or_insert(root);
        let mut found = Vec::new();
        for folder in folders {
            match self.open_in_folder(projects, &folder, file_name) {
                Ok(opened) => found.push((folder, opened)),
                Err(BeneathRefusal::NotFound) => {}
                Err(refusal) if is_unrelated_refusal(refusal, expected, &folder) => {}
                Err(refusal) => return Err(reason_of(refusal)),
            }
        }
        if found.len() > 1 {
            return choose_by_working_folder(found, expected);
        }
        found.pop().ok_or(NoReading::NotYet)
    }
}

/// An id in two project folders is read from the folder that the CLI names
/// after the session's working folder; with none or both matching, it fails
/// the check, because a copy of a record could carry forged calls.
fn choose_by_working_folder(
    mut found: Vec<(String, OpenedFile)>,
    expected: &str,
) -> Result<(String, OpenedFile), NoReading> {
    found.retain(|(folder, _)| is_project_folder_of(expected, folder));
    match (found.pop(), found.is_empty()) {
        (Some(only), true) => Ok(only),
        _ => Err(NoReading::RecordCheckFailed),
    }
}

/// An empty name cannot be matched, and a name over the limit is only known
/// by its first part, so the exact folder cannot be opened.
fn can_name_folder_exactly(expected: &str) -> bool {
    !expected.is_empty() && expected.len() <= PROJECT_NAME_LIMIT
}

/// Whether a refusal of `folder` says nothing about the session's record: the
/// folder is not the working folder's own and a name rule can decide. A
/// changed pinned location always counts, and so does any refusal when the
/// rule cannot decide.
fn is_unrelated_refusal(refusal: BeneathRefusal, expected: &str, folder: &str) -> bool {
    refusal != BeneathRefusal::RootChanged
        && !expected.is_empty()
        && !is_project_folder_of(expected, folder)
}

fn reason_of(refusal: BeneathRefusal) -> NoReading {
    match refusal {
        BeneathRefusal::NotFound => NoReading::NotYet,
        BeneathRefusal::Io(_) => NoReading::RecordUnreadable,
        _ => NoReading::RecordCheckFailed,
    }
}

fn len_u64(length: usize) -> u64 {
    u64::try_from(length).unwrap_or(u64::MAX)
}

impl RecordCursor {
    fn new(folder: String, identity: FileIdentity) -> Self {
        Self {
            folder,
            identity,
            position: 0,
            skipping_long_line: false,
        }
    }

    /// Counts the whole lines of `bytes` and moves the position past them. A
    /// last piece without a line feed stays for the next read, unless it
    /// fills the whole read: that line is too long, and it is skipped to its
    /// line feed without keeping a byte.
    fn advance(&mut self, bytes: &[u8], counter: &mut LineCounter<'_, '_>) {
        let mut rest = bytes;
        if self.skipping_long_line {
            let Some(end) = position_of_line_feed(rest) else {
                self.position += len_u64(rest.len());
                return;
            };
            self.position += len_u64(end + 1);
            self.skipping_long_line = false;
            rest = &rest[end + 1..];
        }
        while let Some(end) = position_of_line_feed(rest) {
            counter.count_line(&rest[..end]);
            self.position += len_u64(end + 1);
            rest = &rest[end + 1..];
        }
        if len_u64(rest.len()) > MAX_READ_BYTES {
            counter.lines_read = true;
            counter.unknown_form = true;
            self.position += len_u64(rest.len());
            self.skipping_long_line = true;
        }
    }
}

fn position_of_line_feed(bytes: &[u8]) -> Option<usize> {
    bytes.iter().position(|byte| *byte == LINE_FEED)
}

struct LineCounter<'request, 'state> {
    request: &'request RecordRequest<'request>,
    calls: &'state mut HashMap<String, CountedCall>,
    excluded: &'state mut HashSet<String>,
    changes: Vec<CallChange>,
    /// A whole line was consumed, or a long line was noted.
    lines_read: bool,
    unknown_form: bool,
}

impl LineCounter<'_, '_> {
    /// No verdict when nothing was read, so an earlier verdict stays.
    fn state(&self) -> Option<RecordReadState> {
        if self.unknown_form {
            Some(RecordReadState::Stale(NoReading::UnknownForm))
        } else {
            self.lines_read.then_some(RecordReadState::Counting)
        }
    }

    fn count_line(&mut self, line: &[u8]) {
        self.lines_read = true;
        if line.iter().all(u8::is_ascii_whitespace) {
            return;
        }
        match parse_line(line) {
            ParsedLine::Skipped => {}
            ParsedLine::UnknownForm => self.unknown_form = true,
            ParsedLine::Call(entry) => self.count_call(entry),
        }
    }

    fn count_call(&mut self, entry: CallEntry) {
        let latest_known = self
            .request
            .read_at
            .as_unix_millis()
            .saturating_add(MAX_CALL_TIME_LEAD_MILLIS);
        if entry.at.as_unix_millis() > latest_known {
            self.unknown_form = true;
            return;
        }
        let counted = entry.counted;
        let cache_read = entry.cache_read;
        if self.excluded.contains(&entry.id) {
            return;
        }
        if let Some(call) = self.calls.get_mut(&entry.id) {
            let change = CallChange {
                at: call.at,
                hour: call.hour,
                counted_delta: delta(call.counted, counted),
                cache_read_delta: delta(call.cache_read, cache_read),
            };
            call.counted = counted;
            call.cache_read = cache_read;
            if change.counted_delta != 0 || change.cache_read_delta != 0 {
                self.changes.push(change);
            }
            return;
        }
        if !self.is_in_session(entry.at) {
            self.excluded.insert(entry.id);
            return;
        }
        let Some(hour) = hour_start(entry.at, self.request.zone) else {
            self.unknown_form = true;
            return;
        };
        self.changes.push(CallChange {
            at: entry.at,
            hour,
            counted_delta: delta(0, counted),
            cache_read_delta: delta(0, cache_read),
        });
        self.calls.insert(
            entry.id,
            CountedCall {
                at: entry.at,
                hour,
                counted,
                cache_read,
            },
        );
    }

    fn is_in_session(&self, at: Timestamp) -> bool {
        at >= self.request.started_at && self.request.ended_at.is_none_or(|end| at < end)
    }
}

/// The change from `before` to `after`. Both are never negative, so the
/// difference always fits.
const fn delta(before: i64, after: i64) -> i64 {
    after - before
}

enum ParsedLine {
    Skipped,
    UnknownForm,
    Call(CallEntry),
}

struct CallEntry {
    id: String,
    at: Timestamp,
    /// Input, output, and cache write tokens; at most three times
    /// `MAX_CALL_TOKENS`.
    counted: i64,
    cache_read: i64,
}

#[derive(Deserialize)]
struct LineKind {
    #[serde(rename = "type")]
    kind: Option<String>,
}

#[derive(Deserialize)]
struct AssistantLine {
    timestamp: Option<String>,
    #[serde(rename = "isSidechain")]
    is_sidechain: Option<bool>,
    message: Option<ObjectOnly<Message>>,
}

#[derive(Deserialize)]
struct Message {
    id: Option<String>,
    usage: Option<ObjectOnly<Usage>>,
}

#[derive(Deserialize)]
struct Usage {
    #[serde(rename = "input_tokens")]
    input: i64,
    #[serde(rename = "output_tokens")]
    output: i64,
    #[serde(rename = "cache_creation_input_tokens")]
    cache_write: i64,
    #[serde(rename = "cache_read_input_tokens")]
    cache_read: i64,
}

fn parse_line(line: &[u8]) -> ParsedLine {
    let starts_object = line
        .iter()
        .find(|byte| !byte.is_ascii_whitespace())
        .is_some_and(|byte| *byte == OBJECT_START);
    if !starts_object {
        return ParsedLine::UnknownForm;
    }
    let Ok(kind) = serde_json::from_slice::<LineKind>(line) else {
        return ParsedLine::UnknownForm;
    };
    if kind.kind.as_deref() != Some(ASSISTANT_KIND) {
        return ParsedLine::Skipped;
    }
    let Ok(assistant) = serde_json::from_slice::<AssistantLine>(line) else {
        return ParsedLine::UnknownForm;
    };
    if assistant.is_sidechain == Some(true) {
        return ParsedLine::Skipped;
    }
    call_entry(assistant).map_or(ParsedLine::UnknownForm, ParsedLine::Call)
}

/// The CLI's call ids are ASCII letters, digits, `_`, and `-`; any other
/// form is not a call id the office knows.
fn is_call_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_CALL_ID_BYTES
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

fn call_entry(line: AssistantLine) -> Option<CallEntry> {
    let message = line.message?.0;
    let id = message.id.filter(|id| is_call_id(id))?;
    let usage = message.usage?.0;
    let at = line.timestamp?.parse::<jiff::Timestamp>().ok()?;
    let counts = TokenCounts {
        input: call_tokens(usage.input)?,
        output: call_tokens(usage.output)?,
        cache_write: call_tokens(usage.cache_write)?,
        cache_read: call_tokens(usage.cache_read)?,
    };
    Some(CallEntry {
        id,
        at: Timestamp::from_unix_millis(at.as_millisecond()),
        counted: i64::try_from(counts.counted()).ok()?,
        cache_read: usage.cache_read,
    })
}

/// One count of a call, when it is a count the office knows: not negative
/// and at most `MAX_CALL_TOKENS`.
fn call_tokens(count: i64) -> Option<u64> {
    u64::try_from(count)
        .ok()
        .filter(|tokens| *tokens <= MAX_CALL_TOKENS)
}

/// A value that must be a JSON object: serde would read an array of the
/// right length as a struct otherwise.
struct ObjectOnly<T>(T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for ObjectOnly<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ObjectVisitor<T>(PhantomData<T>);

        impl<'de, T: Deserialize<'de>> Visitor<'de> for ObjectVisitor<T> {
            type Value = ObjectOnly<T>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a JSON object")
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                T::deserialize(MapAccessDeserializer::new(map)).map(ObjectOnly)
            }
        }

        deserializer.deserialize_map(ObjectVisitor(PhantomData))
    }
}

#[cfg(test)]
#[path = "record_reader.tests.rs"]
mod tests;
