// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn draft(title: &str, text: &str) -> ContentDraft {
    ContentDraft {
        title: title.to_owned(),
        text: text.to_owned(),
        kind: "fact".to_owned(),
        source: None,
    }
}

#[test]
fn the_longest_fields_are_kept_and_one_character_more_is_refused() {
    let longest = ContentDraft {
        source: Some("s".repeat(SOURCE_MAX_CHARS)),
        ..draft(&"ü".repeat(TITLE_MAX_CHARS), &"ü".repeat(TEXT_MAX_CHARS))
    };
    assert!(Content::parse(&longest).is_ok());

    let too_long = [
        (
            draft(&"t".repeat(TITLE_MAX_CHARS + 1), "x"),
            MemoryField::Title,
            TITLE_MAX_CHARS,
        ),
        (
            draft("t", &"x".repeat(TEXT_MAX_CHARS + 1)),
            MemoryField::Text,
            TEXT_MAX_CHARS,
        ),
        (
            ContentDraft {
                source: Some("s".repeat(SOURCE_MAX_CHARS + 1)),
                ..draft("t", "x")
            },
            MemoryField::Source,
            SOURCE_MAX_CHARS,
        ),
    ];
    for (broken, field, max) in too_long {
        assert_eq!(
            Content::parse(&broken),
            Err(MemoryRule::TooLong { field, max })
        );
    }
}

#[test]
fn the_ends_are_trimmed_before_the_rules() {
    let padded = ContentDraft {
        source: Some("  ".to_owned()),
        ..draft("  Run the checks ", "\n one\ntwo \n")
    };
    let content = Content::parse(&padded).expect("content");
    assert_eq!(content.title, "Run the checks");
    assert_eq!(content.text, "one\ntwo");
    assert_eq!(content.source, None);
    assert_eq!(
        Content::parse(&draft(" ", "x")),
        Err(MemoryRule::Empty(MemoryField::Title))
    );
    assert_eq!(
        Content::parse(&draft("t", "\n")),
        Err(MemoryRule::Empty(MemoryField::Text))
    );
}

#[test]
fn a_control_or_invisible_character_and_an_unknown_kind_are_refused() {
    assert_eq!(
        Content::parse(&draft("one\ntwo", "x")),
        Err(MemoryRule::ControlCharacter(MemoryField::Title))
    );
    assert_eq!(
        Content::parse(&draft("t", "a\tb")),
        Err(MemoryRule::ControlCharacter(MemoryField::Text))
    );
    assert_eq!(
        Content::parse(&draft("t", "a\u{E0041}")),
        Err(MemoryRule::InvisibleCharacter(MemoryField::Text))
    );
    let unknown = ContentDraft {
        kind: "note".to_owned(),
        ..draft("t", "x")
    };
    assert_eq!(Content::parse(&unknown), Err(MemoryRule::UnknownKind));
}
