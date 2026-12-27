// SPDX-License-Identifier: AGPL-3.0-or-later

use serde_json::Value;

use crate::EntryKind;

use super::*;

/// The window reads the same cases (0100/SC-003, 0101).
const CASES: &str = include_str!("query_cases.json");

fn content(title: &str, text: &str) -> Content {
    Content {
        title: title.to_owned(),
        text: text.to_owned(),
        kind: EntryKind::Fact,
        source: None,
    }
}

#[test]
fn each_shared_case_matches_as_it_says() {
    let cases: Vec<Value> = serde_json::from_str(CASES).expect("cases");
    assert_ne!(cases, Vec::<Value>::new());
    for case in cases {
        let word = |field: &str| case[field].as_str().expect(field).to_owned();
        let query = Query::parse(&word("query")).expect("query");
        let entry = content(&word("title"), &word("text"));
        assert_eq!(query.matches(&entry), case["matches"], "{case}");
        assert_eq!(query.is_in_title(&entry), case["is_in_title"], "{case}");
    }
}

#[test]
fn a_query_has_at_most_200_characters() {
    assert!(Query::parse(&"ü".repeat(QUERY_MAX_CHARS)).is_ok());
    assert!(Query::parse(&"ü".repeat(QUERY_MAX_CHARS + 1)).is_err());
}
