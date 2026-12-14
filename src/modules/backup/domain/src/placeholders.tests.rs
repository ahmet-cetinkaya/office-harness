// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;
use crate::test_support::sample;

#[test]
fn named_placeholder_is_recognized() {
    assert!(is_named_placeholder("use [secret ABC] here"));
    assert!(is_named_placeholder("[secret A_1]"));
}

#[test]
fn nameless_and_multi_word_forms_are_not_named() {
    assert!(!is_named_placeholder("[secret]"));
    assert!(!is_named_placeholder("[secret two words]"));
    assert!(!is_named_placeholder("[secret abc]"));
    assert!(!is_named_placeholder("[secret ABC"));
}

#[test]
fn name_rule_is_one_to_sixty_four_characters_starting_with_a_capital() {
    assert!(is_secret_name("A"));
    assert!(is_secret_name(&format!("A{}", "9".repeat(63))));
    assert!(!is_secret_name(&format!("A{}", "9".repeat(64))));
    assert!(!is_secret_name(""));
    assert!(!is_secret_name("1A"));
    assert!(!is_secret_name("A-B"));
}

#[test]
fn a_name_over_the_limit_is_not_a_placeholder() {
    let name = format!("A{}", "B".repeat(64));
    assert!(!is_named_placeholder(&format!("[secret {name}]")));
}

#[test]
fn make_nameless_counts_and_keeps_the_text_around() {
    let mut document = sample();
    document.agents[0].startup_prompt =
        Some("use [secret TOKEN] and [secret DB_URL] ok".to_owned());
    document.cards[0].note = "see [secret NOTE_KEY]\nnext".to_owned();
    document.settings.quiet_period_ms = Some("[secret X]".to_owned());

    let replaced = make_nameless(&mut document).expect("rebuilt");

    assert_eq!(replaced, 4);
    assert_eq!(
        document.agents[0].startup_prompt.as_deref(),
        Some("use [secret] and [secret] ok")
    );
    assert_eq!(document.cards[0].note, "see [secret]\nnext");
    assert_eq!(
        document.settings.quiet_period_ms.as_deref(),
        Some("[secret]")
    );
}

#[test]
fn make_nameless_reaches_strings_inside_a_template_body() {
    let mut document = sample();
    document.templates[0].body["additions"]["startup_prompt"] =
        serde_json::json!("ask [secret KEY]");

    assert_eq!(make_nameless(&mut document).expect("rebuilt"), 1);
    assert_eq!(
        document.templates[0].body["additions"]["startup_prompt"],
        "ask [secret]"
    );
}

#[test]
fn make_nameless_leaves_a_clean_document_alone() {
    let mut document = sample();
    let before = document.clone();
    assert_eq!(make_nameless(&mut document).expect("rebuilt"), 0);
    assert_eq!(document, before);
}

#[test]
fn count_nameless_counts_every_nameless_placeholder_of_every_string() {
    let mut document = sample();
    document.agents[0].startup_prompt = Some("plain".to_owned());
    document.cards[0].note = "plain".to_owned();
    let before = count_nameless(&document).expect("counted");

    document.agents[0].startup_prompt = Some("use [secret] and [secret] ok".to_owned());
    document.cards[0].note = "see [secret]".to_owned();

    assert_eq!(count_nameless(&document).expect("counted"), before + 3);
}
