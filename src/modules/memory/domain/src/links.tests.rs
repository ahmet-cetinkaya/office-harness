// SPDX-License-Identifier: AGPL-3.0-or-later

use serde_json::Value;

use super::*;

/// The window reads the same cases (0119).
const CASES: &str = include_str!("link_cases.json");

fn written(text: &str) -> Vec<&str> {
    counted_links(text)
        .into_iter()
        .map(|link| link.written)
        .collect()
}

#[test]
fn each_shared_case_has_the_links_that_it_names() {
    let cases: Vec<Value> = serde_json::from_str(CASES).expect("cases");
    assert_ne!(cases, Vec::<Value>::new());
    for case in cases {
        let text = case["text"].as_str().expect("text");
        assert_eq!(serde_json::json!(written(text)), case["written"], "{case}");
    }
}

#[test]
fn only_the_first_50_different_links_count() {
    let numbered: Vec<String> = (1..=60)
        .map(|number| format!("[[Note {number}]]"))
        .collect();
    let text = format!("{} [[NOTE 1]] [[Note 1]]", numbered.join(" "));
    let found = written(&text);
    assert_eq!(found.len(), COUNTED_LINK_CAP + 1);
    assert_eq!(found[COUNTED_LINK_CAP - 1], "Note 50");
    // Another form of a link that counts is no new link.
    assert_eq!(found[COUNTED_LINK_CAP], "NOTE 1");
}

#[test]
fn case_and_the_spaces_at_the_ends_make_no_other_link() {
    let keys: Vec<String> = counted_links("[[ÖLÇÜM Notu]] [[ ölçüm notu ]]")
        .into_iter()
        .map(|link| link.key)
        .collect();
    assert_eq!(keys, ["ölçüm notu", "ölçüm notu"]);
    for (capital, small) in [("İŞLEM", "işlem"), ("IŞIK", "ışık"), ("ISSUE", "issue")] {
        assert_eq!(link_key(capital), link_key(small));
    }
}
