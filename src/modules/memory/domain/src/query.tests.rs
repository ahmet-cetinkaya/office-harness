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
fn a_word_counts_once_and_more_words_come_before_more_in_the_title() {
    let query = Query::parse("port PORT server proxy").expect("query");
    let in_text = query.count_in(&content("Note", "the server and its port"));
    assert_eq!(
        in_text,
        WordMatch {
            words: 2,
            in_title: 0
        }
    );
    let in_title = query.count_in(&content("Server", "its port"));
    let one_word = query.count_in(&content("Port", "x"));
    assert!(in_title > in_text && in_text > one_word);
    assert_eq!(query.count_in(&content("Note", "x")).words, 0);
}

#[test]
fn a_query_has_at_most_200_characters() {
    assert!(Query::parse(&"ü".repeat(QUERY_MAX_CHARS)).is_ok());
    assert!(Query::parse(&"ü".repeat(QUERY_MAX_CHARS + 1)).is_err());
}
