// SPDX-License-Identifier: AGPL-3.0-or-later

use serde_json::Value;

use super::*;
use crate::test_support::{FIXTURE, sample, text_of};

fn refusal_of_text(text: &str) -> Refusal {
    read(text.as_bytes()).expect_err("the file is refused")
}

fn fixture_with(edit: impl FnOnce(&mut Value)) -> String {
    let mut tree: Value = serde_json::from_str(FIXTURE).expect("fixture is JSON");
    edit(&mut tree);
    serde_json::to_string_pretty(&tree).expect("written")
}

#[test]
fn round_trip_is_equal_and_byte_stable() {
    let document = sample();
    let text = write(&document).expect("written");
    let again = read(text.as_bytes()).expect("read back");
    assert_eq!(again, document);
    assert_eq!(write(&again).expect("written"), text);
}

#[test]
fn keys_come_in_the_fixed_order() {
    let text = text_of(sample());
    let positions: Vec<usize> = [
        "format", "version", "counts", "settings", "projects", "agents",
    ]
    .iter()
    .map(|key| text.find(&format!("\n  \"{key}\": ")).expect("key"))
    .collect();
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
}

#[test]
fn newer_version_is_refused_as_a_version_not_a_field() {
    let refusal =
        refusal_of_text(r#"{"format":"office-harness-office","version":4,"something_new":1}"#);
    assert_eq!(refusal.field(), "version");
    assert_eq!(
        refusal.reason(),
        "format version 4; this build reads 1, 2, and 3"
    );
}

#[test]
fn another_format_is_refused() {
    let refusal = refusal_of_text(r#"{"format":"other","version":1}"#);
    assert_eq!(refusal.field(), "format");
}

#[test]
fn cut_file_is_refused_without_a_value() {
    let cut = &FIXTURE[..FIXTURE.len() / 2];
    let refusal = refusal_of_text(cut);
    assert_eq!(refusal.record(), "document");
    assert_eq!(refusal.reason(), "the file ends before the document does");
}

#[test]
fn file_over_the_limit_is_refused_by_size_alone() {
    let bytes = vec![b' '; MAX_FILE_BYTES + 1];
    let refusal = read(&bytes).expect_err("too large");
    assert_eq!(refusal.field(), "size");
    assert!(read(&vec![b' '; MAX_FILE_BYTES]).is_err());
}

#[test]
fn file_that_is_not_text_is_refused() {
    let refusal = read(&[0xff, 0xfe, 0x00, 0x9f]).expect_err("not text");
    assert_eq!(refusal.reason(), "the file is not text");
}

#[test]
fn unknown_top_level_key_is_refused_by_name_only() {
    let text = fixture_with(|tree| tree["extra_section"] = Value::from("secret-looking value"));
    let refusal = refusal_of_text(&text);
    assert_eq!(refusal.field(), "extra_section");
    assert_eq!(refusal.reason(), "unknown field");
}

#[test]
fn unknown_record_key_names_the_record_and_never_the_value() {
    let text = fixture_with(|tree| tree["agents"][1]["env"] = Value::from("SUPERSECRETVALUE"));
    let refusal = refusal_of_text(&text);
    assert_eq!(refusal.record(), "agents[1]");
    assert_eq!(refusal.field(), "env");
    assert_eq!(refusal.reason(), "unknown field");
    assert!(!refusal.to_string().contains("SUPERSECRETVALUE"));
}

#[test]
fn wrong_type_never_quotes_the_value() {
    let text = fixture_with(|tree| tree["agents"][0]["created_at"] = Value::from("LEAKEDVALUE"));
    let refusal = refusal_of_text(&text);
    assert_eq!(refusal.record(), "agents[0]");
    assert!(!refusal.to_string().contains("LEAKEDVALUE"));
}

#[test]
fn count_mismatch_names_the_count() {
    let text = fixture_with(|tree| tree["counts"]["cards"] = Value::from(99));
    let refusal = refusal_of_text(&text);
    assert_eq!(refusal.record(), "counts");
    assert_eq!(refusal.field(), "cards");
}

#[test]
fn a_file_that_is_not_an_object_is_refused() {
    assert_eq!(refusal_of_text("[1,2]").field(), "-");
    assert_eq!(refusal_of_text("not json at all").field(), "-");
}

#[test]
fn missing_section_is_refused() {
    let text = fixture_with(|tree| {
        tree.as_object_mut().expect("object").remove("cards");
    });
    let refusal = refusal_of_text(&text);
    assert_eq!(refusal.field(), "cards");
    assert_eq!(refusal.reason(), "missing field");
}

#[test]
fn an_unknown_key_with_a_hidden_character_is_escaped() {
    let text = fixture_with(|tree| {
        tree["\u{202e}note"] = Value::Null;
    });

    let refusal = refusal_of_text(&text);

    assert_eq!(refusal.field(), "\\u{202e}note");
}

#[test]
fn a_refusal_keeps_each_part_short() {
    let long = "x".repeat(1 << 20);

    let refusal = Refusal::new(&long, &long, &long);

    for part in [refusal.record(), refusal.field(), refusal.reason()] {
        assert!(
            part.chars().count() <= 512,
            "{} chars",
            part.chars().count()
        );
    }
}
