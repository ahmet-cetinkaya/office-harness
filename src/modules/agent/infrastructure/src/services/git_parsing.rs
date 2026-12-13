// SPDX-License-Identifier: AGPL-3.0-or-later

//! Reads the output of the git commands of the file view (0016 D6): status,
//! name-status, log, and diff text. Pure, so each form is tested without git.

use agent_application::common::models::ChangeKind;

const FIELD_SEPARATOR: char = '\u{1f}';
const RECORD_SEPARATOR: u8 = 0x1e;
const HUNK_START: &[u8] = b"@@ ";
const PATH_SEPARATOR: char = '/';
const BINARY_LINE: &[u8] = b"Binary files ";
const DIFF_HEADER: &[u8] = b"diff --git ";
/// A type change diffs as the old file removed, then the new one added.
const MAX_DIFF_HEADERS: usize = 2;
const QUOTE: u8 = b'"';
const BACKSLASH: u8 = b'\\';
const DELETE: u8 = 0x7f;
const NO_NEWLINE_NOTE: &str = "\\ No newline at end of file\n";
const SUBMODULE_MARK: u8 = b'S';
/// `1 XY sub mH mI mW hH hI path`: eight fields, then the path.
const ORDINARY_FIELDS: usize = 9;
/// `2 XY sub mH mI mW hH hI Xscore path`, then the old path in the next
/// record.
const RENAMED_FIELDS: usize = 10;
/// `u XY sub m1 m2 m3 mW h1 h2 h3 path`.
const UNMERGED_FIELDS: usize = 11;
const LOG_FIELDS: usize = 5;
/// `:old_mode new_mode old_id new_id status` of a raw record.
const RAW_FIELDS: usize = 5;
const RAW_MARK: u8 = b':';
/// The mode of a submodule's commit in a tree.
pub const SUBMODULE_MODE: &str = "160000";

/// One changed path of git's status or name-status output, as git names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeRecord {
    pub kind: ChangeKind,
    pub path: String,
    pub old_path: Option<String>,
}

/// One record of `diff-tree --raw -z --no-abbrev`: the change, and the mode
/// and the blob id of each side (all zeros for a missing side).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawRecord {
    pub change: ChangeRecord,
    pub old_mode: String,
    pub new_mode: String,
    pub old_blob: String,
    pub new_blob: String,
}

/// One commit of the history output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogRecord {
    pub id: String,
    pub short_id: String,
    pub author: String,
    pub author_seconds: i64,
    pub subject: String,
}

/// What a diff output holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffBody {
    /// No line of change.
    Empty,
    Binary,
    /// The change text starts at this byte.
    Text(usize),
}

/// The records of `status --porcelain=v2 -z`: changed, renamed, unmerged,
/// and untracked paths. Ignored paths and headers are skipped.
#[must_use]
pub fn parse_status(output: &[u8]) -> Vec<ChangeRecord> {
    let mut records = output
        .split(|byte| *byte == 0)
        .filter(|part| !part.is_empty());
    let mut changes = Vec::new();
    while let Some(record) = records.next() {
        let change = match record.first() {
            Some(b'1') => ordinary_record(record),
            Some(b'2') => renamed_record(record, records.next()),
            Some(b'u') => unmerged_record(record),
            Some(b'?') => Some(untracked_record(record)),
            _ => None,
        };
        changes.extend(change);
    }
    changes
}

/// The records of `diff-tree --name-status -z`.
#[must_use]
pub fn parse_name_status(output: &[u8]) -> Vec<ChangeRecord> {
    let mut parts = output
        .split(|byte| *byte == 0)
        .filter(|part| !part.is_empty());
    let mut changes = Vec::new();
    while let Some(status) = parts.next() {
        let Some(path) = parts.next() else { break };
        let kind = match status.first() {
            Some(b'A') => ChangeKind::Added,
            Some(b'D') => ChangeKind::Deleted,
            Some(b'T') => ChangeKind::TypeChanged,
            Some(b'R' | b'C') => ChangeKind::Renamed,
            _ => ChangeKind::Modified,
        };
        if kind == ChangeKind::Renamed {
            let Some(new_path) = parts.next() else { break };
            changes.push(ChangeRecord {
                kind,
                path: text(new_path),
                old_path: Some(text(path)),
            });
        } else {
            changes.push(ChangeRecord {
                kind,
                path: text(path),
                old_path: None,
            });
        }
    }
    changes
}

/// The records of `diff-tree -r -z --raw --no-abbrev`, in git's order. A
/// mode `160000` on either side is a submodule, unless the record is a
/// rename.
#[must_use]
pub fn parse_raw(output: &[u8]) -> Vec<RawRecord> {
    let mut parts = output
        .split(|byte| *byte == 0)
        .filter(|part| !part.is_empty());
    let mut records = Vec::new();
    while let Some(header) = parts.next() {
        let Some(header) = header.strip_prefix(&[RAW_MARK]) else {
            continue;
        };
        let header = text(header);
        let [old_mode, new_mode, old_blob, new_blob, status] =
            header.splitn(RAW_FIELDS, ' ').collect::<Vec<_>>()[..]
        else {
            continue;
        };
        let Some(path) = parts.next() else { break };
        let is_rename = status.starts_with(['R', 'C']);
        let (path, old_path) = if is_rename {
            let Some(new_path) = parts.next() else { break };
            (text(new_path), Some(text(path)))
        } else {
            (text(path), None)
        };
        let kind = raw_kind(status, old_mode, new_mode);
        records.push(RawRecord {
            change: ChangeRecord {
                kind,
                path,
                old_path,
            },
            old_mode: old_mode.to_owned(),
            new_mode: new_mode.to_owned(),
            old_blob: old_blob.to_owned(),
            new_blob: new_blob.to_owned(),
        });
    }
    records
}

fn raw_kind(status: &str, old_mode: &str, new_mode: &str) -> ChangeKind {
    match status.as_bytes().first() {
        Some(b'R' | b'C') => ChangeKind::Renamed,
        _ if old_mode == SUBMODULE_MODE || new_mode == SUBMODULE_MODE => ChangeKind::Submodule,
        Some(b'A') => ChangeKind::Added,
        Some(b'D') => ChangeKind::Deleted,
        Some(b'T') => ChangeKind::TypeChanged,
        _ => ChangeKind::Modified,
    }
}

/// The commits of `log --format=%H%x1f%h%x1f%an%x1f%at%x1f%s%x1e`.
#[must_use]
pub fn parse_log(output: &[u8]) -> Vec<LogRecord> {
    output
        .split(|byte| *byte == RECORD_SEPARATOR)
        .filter_map(|record| {
            let record = text(record.trim_ascii_start());
            let mut fields = record.splitn(LOG_FIELDS, FIELD_SEPARATOR);
            Some(LogRecord {
                id: fields.next().filter(|id| !id.is_empty())?.to_owned(),
                short_id: fields.next()?.to_owned(),
                author: fields.next()?.to_owned(),
                author_seconds: fields.next()?.parse().ok()?,
                subject: fields.next()?.to_owned(),
            })
        })
        .collect()
}

/// Where the change text of a diff starts, or that it is binary or empty:
/// git's header lines before the first `@@` are not part of it.
#[must_use]
pub fn diff_body(output: &[u8]) -> DiffBody {
    let mut start = 0;
    for line in output.split_inclusive(|byte| *byte == b'\n') {
        if line.starts_with(HUNK_START) {
            return DiffBody::Text(start);
        }
        if line.starts_with(BINARY_LINE) {
            return DiffBody::Binary;
        }
        start += line.len();
    }
    DiffBody::Empty
}

/// Whether every `diff --git` header of a diff names only `paths`, with
/// at most two headers. The headers must come from a run with the `a/`
/// and `b/` prefixes and `core.quotePath=true`.
#[must_use]
pub fn diff_names_only(output: &[u8], paths: &[&str]) -> bool {
    let expected: Vec<Vec<u8>> = paths
        .iter()
        .flat_map(|old| paths.iter().map(move |new| diff_header(old, new)))
        .collect();
    let headers: Vec<&[u8]> = output
        .split(|byte| *byte == b'\n')
        .filter(|line| line.starts_with(DIFF_HEADER))
        .collect();
    headers.len() <= MAX_DIFF_HEADERS
        && headers
            .iter()
            .all(|header| expected.iter().any(|line| line == header))
}

fn diff_header(old: &str, new: &str) -> Vec<u8> {
    let mut header = DIFF_HEADER.to_vec();
    header.extend(quoted_name(&format!("a/{old}")));
    header.push(b' ');
    header.extend(quoted_name(&format!("b/{new}")));
    header
}

/// A name as git writes it with `core.quotePath=true`.
fn quoted_name(name: &str) -> Vec<u8> {
    if !name.bytes().any(needs_quoting) {
        return name.as_bytes().to_vec();
    }
    let mut quoted = vec![QUOTE];
    for byte in name.bytes() {
        match quoting_escape(byte) {
            Some(letter) => quoted.extend([BACKSLASH, letter]),
            None if needs_quoting(byte) => quoted.extend(format!("\\{byte:03o}").bytes()),
            None => quoted.push(byte),
        }
    }
    quoted.push(QUOTE);
    quoted
}

fn needs_quoting(byte: u8) -> bool {
    !(b' '..DELETE).contains(&byte) || byte == QUOTE || byte == BACKSLASH
}

/// The letter of git's short escape for a byte, if it has one.
fn quoting_escape(byte: u8) -> Option<u8> {
    match byte {
        0x07 => Some(b'a'),
        0x08 => Some(b'b'),
        b'\t' => Some(b't'),
        b'\n' => Some(b'n'),
        0x0b => Some(b'v'),
        0x0c => Some(b'f'),
        b'\r' => Some(b'r'),
        QUOTE | BACKSLASH => Some(byte),
        _ => None,
    }
}

/// True when a record other than `own` has a new or an old path that a
/// pathspec of `own`'s paths also matches. Git reads each path of a
/// pathspec as a folder prefix too, so the diff of `own` would then carry
/// that record's content, which the secret rule of `own` does not cover.
/// Shared by every diff that names its paths.
pub fn names_other_changes<'a>(
    records: impl IntoIterator<Item = &'a ChangeRecord>,
    own: &ChangeRecord,
) -> bool {
    let own_paths = own.paths();
    let is_matched = |path: &str| {
        own_paths.iter().any(|own_path| {
            path.strip_prefix(own_path)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with(PATH_SEPARATOR))
        })
    };
    records
        .into_iter()
        .filter(|record| *record != own)
        .any(|record| record.paths().into_iter().any(is_matched))
}

impl ChangeRecord {
    /// The new path and, for a rename, the old path.
    fn paths(&self) -> Vec<&str> {
        std::iter::once(self.path.as_str())
            .chain(self.old_path.as_deref())
            .collect()
    }
}

/// The diff output with the header lines of its second file section taken
/// out (from its `diff --git` line to its first `@@`), so the change text
/// holds no header line. `None` when the output holds more file sections
/// than `allowed`: it then names more than the one file asked for.
#[must_use]
pub fn joined_file_sections(output: &[u8], allowed: usize) -> Option<Vec<u8>> {
    let mut sections = 0;
    let mut is_header = false;
    let mut joined = Vec::with_capacity(output.len());
    for line in output.split_inclusive(|byte| *byte == b'\n') {
        if line.starts_with(DIFF_HEADER) {
            sections += 1;
            if sections > allowed {
                return None;
            }
            is_header = sections > 1;
        } else if line.starts_with(HUNK_START) {
            is_header = false;
        }
        if !is_header {
            joined.extend_from_slice(line);
        }
    }
    Some(joined)
}

/// The diff of a file git does not track: every line added.
#[must_use]
pub fn added_file_diff(content: &[u8]) -> Vec<u8> {
    if content.is_empty() {
        return Vec::new();
    }
    let has_final_newline = content.ends_with(b"\n");
    let body = content.strip_suffix(b"\n").unwrap_or(content);
    let lines: Vec<&[u8]> = body.split(|byte| *byte == b'\n').collect();
    let count = match lines.len() {
        1 => "1".to_owned(),
        many => format!("1,{many}"),
    };
    let mut diff = format!("@@ -0,0 +{count} @@\n").into_bytes();
    for line in lines {
        diff.push(b'+');
        diff.extend_from_slice(line);
        diff.push(b'\n');
    }
    if !has_final_newline {
        diff.extend_from_slice(NO_NEWLINE_NOTE.as_bytes());
    }
    diff
}

/// A name that is not UTF-8 is decoded lossily, so it never equals the
/// requested path: the diff of such a file answers `none` and is never
/// read, which is the safe side of the secret rule.
fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn fields(record: &[u8], count: usize) -> Vec<&[u8]> {
    record.splitn(count, |byte| *byte == b' ').collect()
}

fn ordinary_record(record: &[u8]) -> Option<ChangeRecord> {
    let [_, status, submodule, .., path] = fields(record, ORDINARY_FIELDS)[..] else {
        return None;
    };
    let kind = if submodule.first() == Some(&SUBMODULE_MARK) {
        ChangeKind::Submodule
    } else {
        kind_of_status(status)
    };
    Some(ChangeRecord {
        kind,
        path: text(path),
        old_path: None,
    })
}

fn renamed_record(record: &[u8], old_path: Option<&[u8]>) -> Option<ChangeRecord> {
    let path = *fields(record, RENAMED_FIELDS).last()?;
    Some(ChangeRecord {
        kind: ChangeKind::Renamed,
        path: text(path),
        old_path: old_path.map(text),
    })
}

fn unmerged_record(record: &[u8]) -> Option<ChangeRecord> {
    let path = *fields(record, UNMERGED_FIELDS).last()?;
    Some(ChangeRecord {
        kind: ChangeKind::Conflicted,
        path: text(path),
        old_path: None,
    })
}

fn untracked_record(record: &[u8]) -> ChangeRecord {
    ChangeRecord {
        kind: ChangeKind::Untracked,
        path: text(record.get(2..).unwrap_or_default()),
        old_path: None,
    }
}

/// The kind of the two status letters (index, work tree) against HEAD.
fn kind_of_status(status: &[u8]) -> ChangeKind {
    match status {
        [b'D', _] | [_, b'D'] => ChangeKind::Deleted,
        [b'A', _] | [_, b'A'] => ChangeKind::Added,
        [b'T', _] | [_, b'T'] => ChangeKind::TypeChanged,
        _ => ChangeKind::Modified,
    }
}

#[cfg(test)]
#[path = "git_parsing.tests.rs"]
mod tests;
