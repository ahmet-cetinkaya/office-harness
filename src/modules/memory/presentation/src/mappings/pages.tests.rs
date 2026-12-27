// SPDX-License-Identifier: AGPL-3.0-or-later

use serde_json::{Value, json};
use wire::PAGE_BYTES;

use super::{Part, page};

const PART_BYTES: usize = 100_000;

fn parts(count: usize) -> Vec<Part> {
    (0..count)
        .map(|number| Part {
            key: number.to_string(),
            value: json!({"number": number, "text": "x".repeat(PART_BYTES)}),
        })
        .collect()
}

#[test]
fn every_part_comes_once_and_no_page_is_too_large() {
    let mut numbers = Vec::new();
    let mut after: Option<String> = None;
    loop {
        let answer = page(json!({"revision": 3}), "items", parts(12), after.as_deref());
        assert!(answer.to_string().len() <= PAGE_BYTES + 32);
        assert_eq!(answer["revision"], 3);
        let items = answer["items"].as_array().cloned().unwrap_or_default();
        numbers.extend(items.iter().map(|item| item["number"].clone()));
        match answer["next"].as_str() {
            Some(next) => after = Some(next.to_owned()),
            None => break,
        }
    }
    assert_eq!(json!(numbers), json!((0..12).collect::<Vec<_>>()));
}

#[test]
fn a_part_that_is_gone_ends_the_reading() {
    let answer = page(json!({}), "items", parts(2), Some("gone"));

    assert_eq!(answer, json!({"items": [], "next": Value::Null}));
}
