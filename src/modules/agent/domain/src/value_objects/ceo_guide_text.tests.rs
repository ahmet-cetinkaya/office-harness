// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn a_guide_of_the_limit_is_kept_and_one_character_more_is_refused() {
    let at_limit = "a".repeat(CEO_GUIDE_MAX_CHARS);
    assert_eq!(
        CeoGuideText::parse(&at_limit).expect("kept").as_str(),
        at_limit
    );
    assert_eq!(
        CeoGuideText::parse(&"a".repeat(CEO_GUIDE_MAX_CHARS + 1)),
        Err(AgentError::GuideTooLong)
    );
}

#[test]
fn the_limit_counts_characters_and_not_bytes() {
    let text = "é".repeat(CEO_GUIDE_MAX_CHARS);
    assert!(CeoGuideText::parse(&text).is_ok());
}

#[test]
fn a_control_character_other_than_a_line_break_is_refused() {
    for text in [
        "a\rb",
        "tab\there",
        "red \u{1b}[31m",
        "a\u{7f}",
        "a\u{85}b",
        "a\u{0}",
    ] {
        assert_eq!(
            CeoGuideText::parse(text),
            Err(AgentError::GuideControlCharacter),
            "{text:?}"
        );
    }
}

#[test]
fn a_blank_guide_is_refused() {
    for text in ["", "  ", "\n\n", " \r\n "] {
        assert_eq!(
            CeoGuideText::parse(text),
            Err(AgentError::GuideBlank),
            "{text:?}"
        );
    }
}

#[test]
fn a_guide_keeps_its_lines_and_turns_crlf_into_lf() {
    let guide = CeoGuideText::parse("One\r\nTwo\nThree").expect("kept");
    assert_eq!(guide.as_str(), "One\nTwo\nThree");
}
