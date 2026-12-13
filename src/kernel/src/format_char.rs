// SPDX-License-Identifier: AGPL-3.0-or-later

/// The characters that show nothing or change the direction of the text around
/// them: the format characters (Unicode category Cf) except the variation
/// selectors, which emoji need, and the blanks that are no format characters
/// (the Hangul fillers, the combining grapheme joiner, the braille blank). A text with one
/// would look the same as another text, or reorder the text next to it. A
/// free text may hold them (an emoji sequence needs the zero-width joiner), so
/// only the names and titles are checked.
const FORMAT_RANGES: [(char, char); 26] = [
    ('\u{00AD}', '\u{00AD}'),
    ('\u{034F}', '\u{034F}'),
    ('\u{0600}', '\u{0605}'),
    ('\u{061C}', '\u{061C}'),
    ('\u{06DD}', '\u{06DD}'),
    ('\u{070F}', '\u{070F}'),
    ('\u{0890}', '\u{0891}'),
    ('\u{08E2}', '\u{08E2}'),
    ('\u{115F}', '\u{1160}'),
    ('\u{180E}', '\u{180E}'),
    ('\u{200B}', '\u{200F}'),
    ('\u{202A}', '\u{202E}'),
    ('\u{2060}', '\u{2064}'),
    ('\u{2066}', '\u{206F}'),
    ('\u{2800}', '\u{2800}'),
    ('\u{3164}', '\u{3164}'),
    ('\u{FEFF}', '\u{FEFF}'),
    ('\u{FFA0}', '\u{FFA0}'),
    ('\u{FFF9}', '\u{FFFB}'),
    ('\u{110BD}', '\u{110BD}'),
    ('\u{110CD}', '\u{110CD}'),
    ('\u{13430}', '\u{1343F}'),
    ('\u{1BCA0}', '\u{1BCA3}'),
    ('\u{1D173}', '\u{1D17A}'),
    ('\u{E0001}', '\u{E0001}'),
    ('\u{E0020}', '\u{E007F}'),
];

#[must_use]
pub fn is_format_char(character: char) -> bool {
    FORMAT_RANGES
        .iter()
        .any(|&(first, last)| (first..=last).contains(&character))
}

/// The characters besides the controls that end a line of text.
const LINE_SEPARATOR: char = '\u{2028}';
const PARAGRAPH_SEPARATOR: char = '\u{2029}';

/// True for a character that a name on one line may not hold: a control
/// character, a format character, or a line or paragraph separator. A task
/// name and the project part of a session name share this rule (0052/FR-001,
/// FR-003).
#[must_use]
pub fn is_forbidden_in_one_line_name(character: char) -> bool {
    character.is_control()
        || is_format_char(character)
        || matches!(character, LINE_SEPARATOR | PARAGRAPH_SEPARATOR)
}

#[cfg(test)]
#[path = "format_char.tests.rs"]
mod tests;
