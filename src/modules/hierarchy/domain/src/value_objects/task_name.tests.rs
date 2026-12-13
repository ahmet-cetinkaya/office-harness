// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn refusal_of(text: &str) -> HierarchyError {
    TaskName::parse(text).expect_err(text)
}

#[test]
fn a_printable_name_on_one_line_is_kept_as_given() {
    for text in ["fix login", "x", "/clear", "say \"hi\"", "çalış 🚀"] {
        assert_eq!(TaskName::parse(text).expect(text).as_str(), text);
    }
    let longest = "x".repeat(TASK_NAME_MAX_CHARS);
    assert_eq!(TaskName::parse(&longest).expect("80").as_str(), longest);
}

#[test]
fn an_empty_name_is_refused() {
    assert_eq!(refusal_of(""), HierarchyError::Empty { field: "task name" });
}

#[test]
fn a_name_of_81_characters_is_refused() {
    assert_eq!(
        refusal_of(&"x".repeat(81)),
        HierarchyError::TooLong {
            field: "task name",
            max: 80
        }
    );
}

#[test]
fn a_line_break_a_control_or_a_format_character_is_refused() {
    for text in [
        "fix\nlogin",
        "fix\rlogin",
        "fix\u{2028}login",
        "a\u{7}b",
        "a\u{200B}b",
        "a\u{202E}b",
    ] {
        assert_eq!(
            refusal_of(text),
            HierarchyError::ForbiddenCharacter { field: "task name" },
            "{text:?}"
        );
    }
}

#[test]
fn a_leading_or_trailing_space_is_refused() {
    for text in [" fix", "fix ", " ", "fix\u{3000}"] {
        assert_eq!(
            refusal_of(text),
            HierarchyError::EdgeSpace { field: "task name" },
            "{text:?}"
        );
    }
}
