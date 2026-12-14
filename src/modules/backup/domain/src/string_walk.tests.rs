// SPDX-License-Identifier: AGPL-3.0-or-later

use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::*;
use crate::structural_checks;
use crate::test_support::{NOW_MS, sample};

const SECRET_PLACEHOLDER: &str = "[secret A]";

fn with_template_body(body: Value) -> OfficeDocument {
    let mut document = sample();
    document.templates[0].body = body;
    document
}

#[test]
fn names_the_place_of_a_found_string() {
    let document = with_template_body(json!({"steps": ["plain", {"text": SECRET_PLACEHOLDER}]}));

    let found =
        first_string_where(&document, &mut |text| text == SECRET_PLACEHOLDER).expect("walked");

    assert_eq!(
        found,
        Some(Location {
            record: "templates[0]".to_owned(),
            field: "body.steps[1].text".to_owned(),
        })
    );
}

/// A key of the file is shortened and escaped in a refusal, so a long key or
/// a bidirectional character never reaches the answer or the action record.
#[test]
fn a_long_or_hidden_key_is_shortened_and_escaped() {
    let key = format!("\u{202e}{}", "k".repeat(1 << 20));
    let document = with_template_body(json!({ key: SECRET_PLACEHOLDER }));

    let refusal = structural_checks::check(&document, NOW_MS).expect_err("refused");

    assert!(
        refusal.field().len() < 100,
        "{} bytes",
        refusal.field().len()
    );
    assert!(
        !refusal.field().contains('\u{202e}'),
        "{:?}",
        refusal.field()
    );
    assert!(
        refusal.field().starts_with("body.\\u{202e}k"),
        "{:?}",
        refusal.field()
    );
}

/// Before, every item under a long key copied the key, so this body took
/// minutes; the place is now named only for the string that is found.
#[test]
fn many_items_under_a_long_key_are_walked_in_one_pass() {
    let items: Vec<&str> = vec!["plain"; 20_000];
    let document = with_template_body(json!({ "k".repeat(1 << 20): items }));

    let started = Instant::now();
    let found = first_string_where(&document, &mut |_| false).expect("walked");

    assert_eq!(found, None);
    assert!(
        started.elapsed() < Duration::from_secs(2),
        "{:?}",
        started.elapsed()
    );
}
