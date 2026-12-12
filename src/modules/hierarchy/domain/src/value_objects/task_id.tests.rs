// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn ascii_letters_digits_dot_underscore_and_dash_are_kept() {
    for text in ["T-1", "issue-318", "a.b_c", "x"] {
        assert_eq!(TaskId::parse(text).expect(text).as_str(), text);
    }
    let longest = "a".repeat(TASK_ID_MAX_CHARS);
    assert_eq!(TaskId::parse(&longest).expect("32").as_str(), longest);
}

#[test]
fn a_space_a_slash_a_non_ascii_letter_or_33_characters_are_refused() {
    let too_long = "a".repeat(33);
    for text in ["", "T 1", "T/1", "görev", too_long.as_str(), "T-1\n"] {
        assert_eq!(
            TaskId::parse(text),
            Err(HierarchyError::TaskIdRule { max: 32 }),
            "{text:?}"
        );
    }
}

#[test]
fn only_t_dash_and_digits_have_the_office_form() {
    let has_office_form = |text: &str| TaskId::parse(text).expect(text).has_office_form();

    for text in ["T-1", "t-5000", "T-007"] {
        assert!(has_office_form(text), "{text}");
    }
    for text in ["T-", "T-1a", "T1", "TT-1", "issue-318", "T-1.2"] {
        assert!(!has_office_form(text), "{text}");
    }
}
