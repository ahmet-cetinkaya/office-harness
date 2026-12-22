// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn a_text_of_the_limit_is_kept_and_one_more_is_refused() {
    let at_limit = "a".repeat(SYSTEM_PROMPT_MAX_CHARS);
    assert_eq!(
        SystemPrompt::parse(&at_limit).expect("kept").as_str(),
        at_limit
    );
    let over = "a".repeat(SYSTEM_PROMPT_MAX_CHARS + 1);
    assert_eq!(
        SystemPrompt::parse(&over),
        Err(AgentError::SystemPromptTooLong)
    );
}

#[test]
fn the_limit_counts_characters_not_bytes() {
    let at_limit = "é".repeat(SYSTEM_PROMPT_MAX_CHARS);
    assert!(SystemPrompt::parse(&at_limit).is_ok());
}

#[test]
fn lines_are_kept_and_crlf_turns_into_lf() {
    assert_eq!(
        SystemPrompt::parse("One\r\nTwo\nThree")
            .expect("kept")
            .as_str(),
        "One\nTwo\nThree"
    );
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
            SystemPrompt::parse(text),
            Err(AgentError::SystemPromptControlCharacter),
            "{text:?}"
        );
    }
}

#[test]
fn a_blank_text_is_refused() {
    for text in ["", "  ", "\n\n", " \r\n "] {
        assert_eq!(
            SystemPrompt::parse(text),
            Err(AgentError::SystemPromptBlank),
            "{text:?}"
        );
    }
}
