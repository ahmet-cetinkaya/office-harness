// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::{AttachmentId, AttachmentKind, AttachmentRule};

pub const NAME_MAX_CHARS: usize = 255;

/// The longest file name that the common file systems take, in bytes.
const FILE_NAME_MAX_BYTES: usize = 255;
/// The longest extension (with its dot) that a cut name keeps.
const KEPT_EXTENSION_MAX_BYTES: usize = 16;

/// The name that a file had when it was added. It is a label for the person
/// to read and is kept as sent: it may hold path parts or control characters,
/// so it never becomes part of a path (the file is kept under its id).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachmentName(String);

impl AttachmentName {
    /// # Errors
    /// `NameBlank` or `NameTooLong`.
    pub fn parse(text: &str) -> Result<Self, AttachmentRule> {
        if text.trim().is_empty() {
            return Err(AttachmentRule::NameBlank);
        }
        if text.chars().count() > NAME_MAX_CHARS {
            return Err(AttachmentRule::NameTooLong {
                max: NAME_MAX_CHARS,
            });
        }
        Ok(Self(text.to_owned()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The kind that the extension of the last path part allows, with `/` and
    /// `\` both read as separators; `None` when the part has no extension
    /// after a name, or the extension is not allowed.
    #[must_use]
    pub fn kind(&self) -> Option<AttachmentKind> {
        let last_part = self.0.rsplit(['/', '\\']).next().unwrap_or_default();
        let (stem, extension) = last_part.rsplit_once('.')?;
        if stem.is_empty() {
            return None;
        }
        AttachmentKind::from_extension(extension)
    }

    /// The name of a copy that an agent gets in its working folder: the id,
    /// a dash, and this name with every `/`, `\\`, and leading `.` replaced by
    /// `_`, so the copy is one file name with no folder part and no hidden
    /// start, whatever the name held. A name that would make the whole copy
    /// name longer than `FILE_NAME_MAX_BYTES` is cut in its stem, on a
    /// character boundary, and keeps a short extension.
    #[must_use]
    pub fn copy_file_name(&self, id: AttachmentId) -> String {
        let mut is_leading = true;
        let visible: String = self
            .0
            .chars()
            .map(|character| {
                let is_dot = character == '.';
                let is_replaced = matches!(character, '/' | '\\') || (is_leading && is_dot);
                is_leading &= is_dot;
                if is_replaced { '_' } else { character }
            })
            .collect();
        let prefix = format!("{id}-");
        let budget = FILE_NAME_MAX_BYTES.saturating_sub(prefix.len());
        format!("{prefix}{}", fit_bytes(&visible, budget))
    }
}

/// The text cut to at most `budget` bytes in its stem, on a character
/// boundary, with a short extension kept whole.
fn fit_bytes(text: &str, budget: usize) -> String {
    if text.len() <= budget {
        return text.to_owned();
    }
    let extension = text
        .rfind('.')
        .map(|dot| &text[dot..])
        .filter(|extension| extension.len() <= KEPT_EXTENSION_MAX_BYTES)
        .unwrap_or_default();
    let stem = &text[..text.len() - extension.len()];
    let mut end = budget.saturating_sub(extension.len()).min(stem.len());
    while !stem.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}{extension}", &stem[..end])
}

#[cfg(test)]
#[path = "attachment_name.tests.rs"]
mod tests;
