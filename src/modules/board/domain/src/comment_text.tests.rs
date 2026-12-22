// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn comment_rule(text: &str) -> Option<TextRule> {
    CommentText::parse(text).err()
}

#[test]
fn the_length_limit_is_4000_characters() {
    assert_eq!(COMMENT_MAX_CHARS, 4000);
    assert_eq!(comment_rule(&"a".repeat(COMMENT_MAX_CHARS)), None);
    assert_eq!(
        comment_rule(&"a".repeat(COMMENT_MAX_CHARS + 1)),
        Some(TextRule::TooLong {
            max: COMMENT_MAX_CHARS
        })
    );
}

#[test]
fn it_counts_characters_not_bytes() {
    assert_eq!(comment_rule(&"\u{e9}".repeat(COMMENT_MAX_CHARS)), None);
}

#[test]
fn blank_text_is_refused() {
    for blank in ["", "   ", " \n\t "] {
        assert_eq!(comment_rule(blank), Some(TextRule::Blank), "{blank:?}");
    }
}

#[test]
fn control_characters_are_refused_but_line_feed_and_tab_stay() {
    assert_eq!(comment_rule("a\u{7}b"), Some(TextRule::ControlCharacter));
    let kept = CommentText::parse("one\r\ntwo\rthree\tfour").expect("kept");
    assert_eq!(kept.as_str(), "one\ntwo\nthree\tfour");
}

#[test]
fn the_text_keeps_its_white_space_at_the_ends() {
    let kept = CommentText::parse("  indented\n").expect("kept");
    assert_eq!(kept.as_str(), "  indented\n");
}
