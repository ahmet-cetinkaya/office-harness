// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::EntryKind;

use super::*;

fn content(title: &str, text: &str) -> Content {
    Content {
        title: title.to_owned(),
        text: text.to_owned(),
        kind: EntryKind::Fact,
        source: None,
    }
}

/// 0100/SC-003: words inside longer words, in five languages, two of them
/// written without spaces.
#[test]
fn a_word_is_found_inside_a_longer_word_in_any_language() {
    let cases = [
        ("Run the browsertests", "", "test"),
        ("Oturumları kapat", "", "TURUM"),
        ("Datenbankverbindung", "", "bank"),
        ("測試伺服器的連接埠", "", "伺服"),
        ("テストサーバーを再起動する", "", "再"),
        ("Port", "The server uses port 4100", "41"),
        ("Port", "The SERVER uses it", "server port"),
        ("Straße", "Prüfung", "ß prüf"),
    ];
    for (title, text, query) in cases {
        let query = Query::parse(query).expect("query");
        assert!(query.matches(&content(title, text)), "{title} {query:?}");
    }
}

#[test]
fn each_word_must_match_and_a_blank_query_matches_all() {
    let entry = content("Run the checks", "before a commit");
    assert!(!Query::parse("run push").expect("query").matches(&entry));
    assert!(Query::parse("  ").expect("query").matches(&entry));
    let across = Query::parse("run commit").expect("query");
    assert!(across.matches(&entry));
    assert!(!across.is_in_title(&entry));
    assert!(
        Query::parse("checks run")
            .expect("query")
            .is_in_title(&entry)
    );
}

#[test]
fn a_query_has_at_most_200_characters() {
    assert!(Query::parse(&"ü".repeat(QUERY_MAX_CHARS)).is_ok());
    assert!(Query::parse(&"ü".repeat(QUERY_MAX_CHARS + 1)).is_err());
}
