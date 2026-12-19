// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn kept(text: &str) -> String {
    Persona::parse(text)
        .expect("accepted")
        .expect("a persona")
        .as_str()
        .to_owned()
}

#[test]
fn a_persona_keeps_its_lines_and_turns_crlf_into_lf() {
    assert_eq!(kept("Careful.\nAsk first."), "Careful.\nAsk first.");
    assert_eq!(kept("One\r\nTwo\r\n"), "One\nTwo\n");
}

#[test]
fn a_blank_persona_is_no_persona() {
    for text in ["", "  ", "\n\n", " \r\n "] {
        assert_eq!(Persona::parse(text), Ok(None), "{text:?}");
    }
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
            Persona::parse(text),
            Err(AgentError::PersonaControlCharacter),
            "{text:?}"
        );
    }
}

#[test]
fn the_limit_counts_characters_after_crlf_became_lf() {
    assert!(Persona::parse(&"é".repeat(PERSONA_MAX_CHARS)).is_ok());
    let at_limit = format!("{}\r\n", "x".repeat(PERSONA_MAX_CHARS - 1));
    assert!(Persona::parse(&at_limit).is_ok());
    assert_eq!(
        Persona::parse(&"x".repeat(PERSONA_MAX_CHARS + 1)),
        Err(AgentError::PersonaTooLong)
    );
}

#[test]
fn the_refusals_say_the_rule() {
    assert_eq!(
        AgentError::PersonaControlCharacter.to_string(),
        "A persona holds line breaks and no other control character"
    );
    assert_eq!(
        AgentError::PersonaTooLong.to_string(),
        "A persona has at most 2,000 characters"
    );
}
