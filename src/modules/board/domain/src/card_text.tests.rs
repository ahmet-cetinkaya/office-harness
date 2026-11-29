// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

const ZERO_WIDTH_SPACE: &str = "\u{200B}";
const ZERO_WIDTH_JOINER: &str = "\u{200D}";
const RIGHT_TO_LEFT_OVERRIDE: &str = "\u{202E}";

fn title_rule(title: &str) -> Option<TextRule> {
    CardTitle::parse(title).err()
}

fn note_rule(note: &str) -> Option<TextRule> {
    CardNote::parse(note).err()
}

#[test]
fn title_table() {
    let cases: [(&str, String, Option<TextRule>); 11] = [
        ("empty", String::new(), Some(TextRule::Blank)),
        ("spaces", "   ".to_owned(), Some(TextRule::Blank)),
        ("line breaks", " \n\t ".to_owned(), Some(TextRule::Blank)),
        (
            "201 characters",
            "a".repeat(TITLE_MAX_CHARS + 1),
            Some(TextRule::TooLong {
                max: TITLE_MAX_CHARS,
            }),
        ),
        ("exactly 200", "a".repeat(TITLE_MAX_CHARS), None),
        (
            "control character",
            format!("{}\u{7}", "a".repeat(TITLE_MAX_CHARS - 1)),
            Some(TextRule::ControlCharacter),
        ),
        (
            "escape code",
            "\u{1B}[31mred".to_owned(),
            Some(TextRule::ControlCharacter),
        ),
        (
            "only zero-width",
            ZERO_WIDTH_SPACE.repeat(3),
            Some(TextRule::FormatCharacter),
        ),
        (
            "bidi override",
            format!("fix {RIGHT_TO_LEFT_OVERRIDE}gnp.exe"),
            Some(TextRule::FormatCharacter),
        ),
        (
            "emoji joined with a zero-width joiner",
            format!("\u{1F468}{ZERO_WIDTH_JOINER}\u{1F469}"),
            Some(TextRule::FormatCharacter),
        ),
        ("plain emoji", "ship \u{1F680}".to_owned(), None),
    ];
    for (name, title, expected) in cases {
        assert_eq!(title_rule(&title), expected, "{name}");
    }
}

#[test]
fn title_is_trimmed_before_it_is_counted_and_kept() {
    let padded = format!("  {}\n", "a".repeat(TITLE_MAX_CHARS));
    let title = CardTitle::parse(&padded).expect("title");
    assert_eq!(title.as_str(), "a".repeat(TITLE_MAX_CHARS));
}

#[test]
fn note_table() {
    let cases: [(&str, String, Option<TextRule>); 8] = [
        ("empty is allowed", String::new(), None),
        ("exactly 8192", "a".repeat(NOTE_MAX_CHARS), None),
        (
            "8193",
            "a".repeat(NOTE_MAX_CHARS + 1),
            Some(TextRule::TooLong {
                max: NOTE_MAX_CHARS,
            }),
        ),
        (
            "escape",
            "see \u{1B}[2J".to_owned(),
            Some(TextRule::ControlCharacter),
        ),
        ("line feed and tab kept", "a\n\tb".to_owned(), None),
        (
            "null",
            "a\u{0}b".to_owned(),
            Some(TextRule::ControlCharacter),
        ),
        (
            "joiner allowed in a note",
            format!("\u{1F468}{ZERO_WIDTH_JOINER}\u{1F469}"),
            None,
        ),
        (
            "8192 with CRLF counts each pair once",
            "a\r\n".repeat(NOTE_MAX_CHARS / 2),
            None,
        ),
    ];
    for (name, note, expected) in cases {
        assert_eq!(note_rule(&note), expected, "{name}");
    }
}

#[test]
fn note_line_ends_become_line_feeds() {
    let note = CardNote::parse("a\r\nb\rc\nd").expect("note");
    assert_eq!(note.as_str(), "a\nb\nc\nd");
}

#[test]
fn validate_returns_every_failing_field_in_order() {
    let errors = validate_card_text("", &"a".repeat(NOTE_MAX_CHARS + 1)).expect_err("invalid");
    assert_eq!(
        errors,
        vec![
            BoardRule {
                field: TITLE_FIELD,
                rule: TextRule::Blank
            },
            BoardRule {
                field: NOTE_FIELD,
                rule: TextRule::TooLong {
                    max: NOTE_MAX_CHARS
                }
            },
        ]
    );
}

#[test]
fn validate_returns_the_normalized_texts() {
    let (title, note) = validate_card_text(" task ", "a\r\nb").expect("valid");
    assert_eq!((title.as_str(), note.as_str()), ("task", "a\nb"));
}

#[test]
fn an_optional_text_that_is_not_sent_is_not_checked() {
    let (title, note) = validate_optional_card_text(None, Some("fine")).expect("valid");
    assert_eq!(title, None);
    assert_eq!(note.expect("note").as_str(), "fine");
}

#[test]
fn every_failing_optional_text_is_named_title_first() {
    let rules = validate_optional_card_text(Some("  "), Some("\u{7}")).expect_err("invalid");
    let fields: Vec<&str> = rules.iter().map(|rule| rule.field).collect();
    assert_eq!(fields, [TITLE_FIELD, NOTE_FIELD]);
}
