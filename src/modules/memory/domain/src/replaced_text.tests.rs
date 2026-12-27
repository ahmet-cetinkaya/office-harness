// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::EntryKind;

use super::*;

const VALUE: &str = "12345678";
const PLACEHOLDER: &str = "[secret A_LONG_NAME]";

fn replace(text: &str) -> String {
    text.replace(VALUE, PLACEHOLDER)
}

#[test]
fn a_text_that_grew_is_cut_at_its_end_and_stays_within_its_limit() {
    let content = Content {
        title: format!("{VALUE} {}", "t".repeat(TITLE_MAX_CHARS - 9)),
        text: format!("{VALUE}{}", "ü".repeat(TEXT_MAX_CHARS - 8)),
        kind: EntryKind::Fact,
        source: Some(format!("{}{VALUE}", "s".repeat(SOURCE_MAX_CHARS - 8))),
    };
    let replaced = replaced_content(&content, &replace);
    assert_eq!(replaced.title.chars().count(), TITLE_MAX_CHARS);
    assert_eq!(replaced.text.chars().count(), TEXT_MAX_CHARS);
    assert!(replaced.text.starts_with(PLACEHOLDER));
    // The placeholder at the end has no room, so it goes as a whole.
    assert_eq!(replaced.source, Some("s".repeat(SOURCE_MAX_CHARS - 8)));
}

#[test]
fn no_cut_stands_inside_a_placeholder() {
    let text = format!("abc {PLACEHOLDER} def");
    for max in 0..text.len() {
        let cut = cut_to(&text, max);
        assert!(cut.chars().count() <= max);
        assert!(
            cut == "abc" || !cut.contains('[') || cut.contains(PLACEHOLDER),
            "{cut:?}"
        );
    }
    assert_eq!(cut_to(&text, text.len()), text);
}

#[test]
fn an_open_bracket_of_the_writer_takes_no_text_along() {
    let written = format!("[secret {}", "w".repeat(TEXT_MAX_CHARS));
    let cut = cut_to(&written, TEXT_MAX_CHARS);
    assert_eq!(cut, written[..TEXT_MAX_CHARS]);

    let longest = format!("[secret {}]", "A".repeat(64));
    assert_eq!(longest.len(), PLACEHOLDER_MAX_CHARS);
    let text = format!("{}{longest}", "t".repeat(100));
    assert_eq!(cut_to(&text, text.len() - 1), "t".repeat(100));
}

#[test]
fn a_full_title_takes_a_number_within_its_limit() {
    let full = "t".repeat(TITLE_MAX_CHARS);
    let numbered = numbered_title(&full, 12);
    assert_eq!(numbered.chars().count(), TITLE_MAX_CHARS);
    assert!(numbered.ends_with("t 12"));
    assert_eq!(numbered_title("Port", 2), "Port 2");
}

#[test]
fn a_joiner_that_lost_its_letter_to_a_placeholder_or_a_cut_goes_too() {
    let letters = "\u{06A9}\u{200C}";
    let content = Content {
        title: format!("{letters}{VALUE}"),
        text: format!("{letters}{VALUE}"),
        kind: EntryKind::Fact,
        source: None,
    };
    assert_eq!(
        replaced_content(&content, &replace).title,
        format!("\u{06A9}{PLACEHOLDER}")
    );
    let cut = cut_to(&letters.repeat(3), 4);
    assert!(!crate::invisible_characters::holds_invisible_character(
        &cut
    ));
}

#[test]
fn a_taken_title_gets_the_first_free_number() {
    let taken = ["port", "port 2"];
    let free = free_title("Port", |key| taken.contains(&key));
    assert_eq!(free, "Port 3");
    assert_eq!(free_title("Branch", |key| taken.contains(&key)), "Branch");
}
