// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn a_name_is_kept_as_given() {
    for text in ["Fix login", "@docs/a.md", "/help", "$HOME \"x\" #1", "a"] {
        assert_eq!(
            GivenSessionName::parse(text).expect("a name").as_str(),
            text
        );
    }
    assert!(GivenSessionName::parse(&"ü".repeat(80)).is_ok());
}

#[test]
fn each_bad_name_is_refused_with_its_rule_and_without_its_text() {
    let too_long = "x".repeat(81);
    for (text, rule) in [
        ("", "session name must not be empty"),
        (&*too_long, "session name must be at most 80 characters"),
        (
            "a\nb",
            "session name must not contain control, format, or line break characters",
        ),
        (
            "a\u{202e}b",
            "session name must not contain control, format, or line break characters",
        ),
        (" a", "session name must not start or end with a space"),
        ("a ", "session name must not start or end with a space"),
    ] {
        let refused = GivenSessionName::parse(text).expect_err("refused");
        assert_eq!(refused.to_string(), rule);
    }
}
