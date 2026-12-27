// SPDX-License-Identifier: AGPL-3.0-or-later

use super::holds_invisible_character;

#[test]
fn hidden_characters_are_found() {
    for text in [
        "a\u{200B}b",
        "tag\u{E0041}",
        "a\u{200D}b",
        "\u{200C}\u{0645}",
        "word\u{FE0F}",
        "1\u{FE0F}",
        "\u{202E}abc",
        "\u{4E00}\u{E0100}",
    ] {
        assert!(holds_invisible_character(text), "{text:?}");
    }
}

#[test]
fn joiners_of_a_script_and_selectors_of_emoji_are_allowed() {
    for text in [
        "\u{0645}\u{06CC}\u{200C}\u{062E}\u{0648}\u{0627}\u{0647}\u{0645}",
        "\u{0915}\u{094D}\u{200D}\u{0937}",
        "ok \u{2764}\u{FE0F}",
        "\u{26A0}\u{FE0F} warning",
        "step 1\u{FE0F}\u{20E3}",
        "plain text",
    ] {
        assert!(!holds_invisible_character(text), "{text:?}");
    }
}
