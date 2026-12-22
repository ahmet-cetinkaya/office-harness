// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::visible_text;
use thiserror::Error;

use crate::services::program_stem;

/// The longest text a directive may carry. It repeats `DIRECTIVE_MAX_CHARS`
/// of the hierarchy domain, which this crate does not depend on; the host
/// bridge test pins the two together.
pub const MESSAGE_MAX_CHARS: usize = 8192;

const LEAD_IN: &str = "References:";
const REFERENCE_SEPARATOR: &str = "; ";
const NOTE_PREFIX: &str = " note: ";
const SHORT_COMMIT_CHARS: usize = 7;
const AT_FORM_PROGRAM: &str = "claude";
const MODE_SWITCH_CHARACTERS: [char; 3] = ['!', '/', '#'];
/// The characters that show nothing and that neither `trim` nor the visible
/// form handles: a CLI that drops them reads the character after them first.
const INVISIBLE_CHARACTERS: [char; 8] = [
    '\u{00AD}', '\u{180E}', '\u{200B}', '\u{200C}', '\u{200D}', '\u{2060}', '\u{3164}', '\u{FEFF}',
];
const QUOTE: char = '"';
const ESCAPE: char = '\\';

/// How the CLI of the agent reads a reference (0091/A5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReferenceForm {
    /// `@path#L10-20`: Claude Code attaches the lines.
    At,
    /// `path:10-20`: every other CLI reads it as text.
    Colon,
}

impl ReferenceForm {
    /// The form for the program word of an agent's command.
    #[must_use]
    pub fn for_program(program: &str) -> Self {
        if program_stem(program).as_deref() == Some(AT_FORM_PROGRAM) {
            Self::At
        } else {
            Self::Colon
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReferenceSide {
    New,
    Old,
}

/// Where the lines of a reference were read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReferenceSource {
    File,
    SinceLastCommit,
    AgainstBase,
}

/// One reference of the tray. It holds no line text (0091/A11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileReference {
    pub path: String,
    pub side: ReferenceSide,
    pub source: ReferenceSource,
    pub first: u32,
    pub last: u32,
    pub note: Option<String>,
    /// The full commit id, needed for an old-side reference.
    pub commit: Option<String>,
}

/// Why the message cannot be built. `index` is the place of the reference
/// in the tray, counted from 0.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum MessageRefusal {
    #[error("{}", too_long_text(*.over))]
    TooLong { over: usize },
    #[error("The message holds a control character.")]
    MessageHasControl,
    #[error("The message cannot start with !, / or #.")]
    MessageStartsWithModeSwitch,
    #[error("The tray holds no reference.")]
    NoReferences,
    #[error("The path of reference {} holds a control character.", .index + 1)]
    PathHasControl { index: usize },
    #[error("The note of reference {} holds a control character.", .index + 1)]
    NoteHasControl { index: usize },
    #[error("Reference {} has no lines or no commit to name.", .index + 1)]
    InvalidReference { index: usize },
}

fn too_long_text(over: usize) -> String {
    let unit = if over == 1 { "character" } else { "characters" };
    format!("The message is {over} {unit} too long.")
}

/// The one line that carries the references to the agent: the optional
/// message, then `References:`, then each reference with its note.
///
/// # Errors
/// A [`MessageRefusal`] when the tray is empty, a text holds a control
/// character, the message starts with `!`, `/` or `#`, a reference cannot be named, or the line passes
/// [`MESSAGE_MAX_CHARS`].
pub fn references_message(
    form: ReferenceForm,
    message: Option<&str>,
    references: &[FileReference],
    base: &str,
) -> Result<String, MessageRefusal> {
    if references.is_empty() {
        return Err(MessageRefusal::NoReferences);
    }
    let mut parts = Vec::with_capacity(references.len());
    for (index, reference) in references.iter().enumerate() {
        parts.push(reference_text(form, reference, base, index)?);
    }
    let list = format!("{LEAD_IN} {}", parts.join(REFERENCE_SEPARATOR));
    let line = match present_text(message) {
        Some(text) if has_control(text) => return Err(MessageRefusal::MessageHasControl),
        Some(text) => {
            let shown = visible_text(text);
            if starts_with_mode_switch(&shown) {
                return Err(MessageRefusal::MessageStartsWithModeSwitch);
            }
            format!("{shown} {list}")
        }
        None => list,
    };
    check_length(line)
}

/// The typed line begins with the message, and a CLI reads `!`, `/` or `#`
/// there as a shell command, a slash command or a memory note. Characters that
/// show nothing do not hide it.
fn starts_with_mode_switch(text: &str) -> bool {
    text.trim_start_matches(|character: char| {
        character.is_whitespace() || INVISIBLE_CHARACTERS.contains(&character)
    })
    .starts_with(MODE_SWITCH_CHARACTERS)
}

fn check_length(line: String) -> Result<String, MessageRefusal> {
    let length = line.chars().count();
    match length.checked_sub(MESSAGE_MAX_CHARS) {
        Some(over) if over > 0 => Err(MessageRefusal::TooLong { over }),
        _ => Ok(line),
    }
}

/// The text without its edge spaces, or `None` when nothing is left.
fn present_text(text: Option<&str>) -> Option<&str> {
    text.map(str::trim).filter(|text| !text.is_empty())
}

/// A control character other than a bidirectional format character, which
/// the visible form handles.
fn has_control(text: &str) -> bool {
    text.chars().any(char::is_control)
}

fn reference_text(
    form: ReferenceForm,
    reference: &FileReference,
    base: &str,
    index: usize,
) -> Result<String, MessageRefusal> {
    if has_control(&reference.path) {
        return Err(MessageRefusal::PathHasControl { index });
    }
    let invalid = MessageRefusal::InvalidReference { index };
    if reference.first == 0 || reference.last < reference.first {
        return Err(invalid);
    }
    let mut text = location(form, reference, base).ok_or(invalid)?;
    if let Some(note) = present_text(reference.note.as_deref()) {
        if has_control(note) {
            return Err(MessageRefusal::NoteHasControl { index });
        }
        text.push_str(NOTE_PREFIX);
        text.push_str(&visible_text(note));
    }
    Ok(text)
}

/// The path and lines of a reference in the form of the CLI. `None` for an
/// old-side reference that has no commit or no diff source to name.
fn location(form: ReferenceForm, reference: &FileReference, base: &str) -> Option<String> {
    let path = WrittenPath::new(&reference.path);
    let lines = line_range(reference.first, reference.last);
    match reference.side {
        ReferenceSide::New if form == ReferenceForm::At && !path.quoted => {
            Some(format!("@{}#L{lines}", path.text))
        }
        ReferenceSide::New => Some(format!("{}:{lines}", path.text)),
        ReferenceSide::Old => {
            let origin = old_side_origin(reference, base)?;
            Some(format!("{}:{lines} (old side, {origin})", path.text))
        }
    }
}

fn old_side_origin(reference: &FileReference, base: &str) -> Option<String> {
    let commit: String = reference
        .commit
        .as_deref()?
        .chars()
        .take(SHORT_COMMIT_CHARS)
        .collect();
    if commit.is_empty() {
        return None;
    }
    match reference.source {
        ReferenceSource::SinceLastCommit => Some(format!("last commit {commit}")),
        ReferenceSource::AgainstBase => {
            Some(format!("merge base of {} {commit}", visible_text(base)))
        }
        ReferenceSource::File => None,
    }
}

fn line_range(first: u32, last: u32) -> String {
    if first == last {
        first.to_string()
    } else {
        format!("{first}-{last}")
    }
}

/// A path as the message writes it: bare when every character is plain,
/// else in double quotes (the CLI would not read `@` before such a path).
struct WrittenPath {
    text: String,
    quoted: bool,
}

impl WrittenPath {
    fn new(path: &str) -> Self {
        if path.chars().all(is_plain_path_character) {
            return Self {
                text: path.to_owned(),
                quoted: false,
            };
        }
        let mut text = String::with_capacity(path.len() + 2);
        text.push(QUOTE);
        for character in path.chars() {
            if character == QUOTE || character == ESCAPE {
                text.push(ESCAPE);
            }
            text.push(character);
        }
        text.push(QUOTE);
        Self {
            text: visible_text(&text),
            quoted: true,
        }
    }
}

fn is_plain_path_character(character: char) -> bool {
    character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-' | '/')
}

#[cfg(test)]
#[path = "message.tests.rs"]
mod tests;
