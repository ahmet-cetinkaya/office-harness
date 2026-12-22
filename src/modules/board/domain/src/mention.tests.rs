// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn reads_each_mentioned_id_once_in_the_order_of_the_text() {
    let text = "[@Ada](mention:b) and [@Bo](mention:a), again [@Ada](mention:b)";
    assert_eq!(mentioned_agent_ids(text), ["b", "a"]);
}

#[test]
fn reads_a_name_with_escaped_brackets_and_backslashes() {
    assert_eq!(
        mentioned_agent_ids(r"[@A\[1\] x](mention:a) [@B\\](mention:b)"),
        ["a", "b"]
    );
}

#[test]
fn a_text_that_only_looks_like_a_mention_names_no_one() {
    for text in [
        "",
        "@Ada",
        "[Ada](mention:a)",
        "[@Ada](https://a)",
        "@Ada](mention:a)",
        r"\[@Ada](mention:a)",
        r"[@Ada\](mention:a)",
        "[@Ada](mention:)",
        "[@Ada](mention:a",
        "[@Ada] (mention:a)",
    ] {
        assert_eq!(mentioned_agent_ids(text), Vec::<&str>::new(), "{text}");
    }
}
