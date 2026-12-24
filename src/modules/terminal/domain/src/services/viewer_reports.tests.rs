// SPDX-License-Identifier: AGPL-3.0-or-later

use super::{is_typing, query_answer_length, viewer_report_length, without_reports};

fn without_viewer_reports(input: &[u8]) -> Vec<u8> {
    without_reports(input, viewer_report_length)
}

#[test]
fn focus_changes_and_pointer_moves_are_not_typing() {
    assert!(!is_typing(b"\x1b[I"));
    assert!(!is_typing(
        b"\x1b[O\x1b[<35;10;10M\x1b[<35;30;12M\x1b[<0;3;4m"
    ));
    assert!(!is_typing(b"\x1b[M #!"));
    assert!(!is_typing(b""));
}

#[test]
fn keys_and_text_are_typing() {
    assert!(is_typing(b"hi\r"));
    assert!(is_typing(b"\x1b"));
    assert!(is_typing(b"\x1b[A"));
    assert!(is_typing(b"\x1b[200~text\x1b[201~"));
}

#[test]
fn a_key_after_a_report_is_typing() {
    assert!(is_typing(b"\x1b[I\r"));
    assert!(is_typing(b"\x1b[<35;10;10Mx"));
}

#[test]
fn query_answers_are_not_typing() {
    assert!(!is_typing(b"\x1b]10;rgb:ffff/ffff/ffff\x1b\\"));
    assert!(!is_typing(b"\x1b]11;rgb:1e1e/1e1e/1e1e\x07"));
    assert!(!is_typing(b"\x1b]4;1;rgb:cdcd/0000/0000\x1b\\"));
    assert!(!is_typing(b"\x1b[?1;2c\x1b[>0;276;0c"));
    assert!(!is_typing(b"\x1b[?2004;1$y\x1b[4;2$y"));
    assert!(!is_typing(b"\x1b[I\x1b]11;rgb:0000/0000/0000\x07"));
}

#[test]
fn a_report_that_a_person_causes_is_no_query_answer() {
    for report in [&b"\x1b[I"[..], b"\x1b[O", b"\x1b[<0;3;4M", b"\x1b[M #!"] {
        assert_eq!(query_answer_length(report), None, "{report:?}");
    }
    let answer = b"\x1b]11;rgb:1e1e/1e1e/1e1e\x07";
    assert_eq!(query_answer_length(answer), Some(answer.len()));
}

#[test]
fn cut_or_unknown_answers_are_typing() {
    assert!(is_typing(b"\x1b]11;rgb:0000/0000/0000"));
    assert!(is_typing(b"\x1b]0;title\x07"));
    assert!(is_typing(b"\x1b]"));
    assert!(is_typing(b"\x1b[1;5R"));
    assert!(is_typing(b"\x1b[c"));
    assert!(is_typing(b"\x1b[>1$y"));
    assert!(is_typing(b"\x1b[?1;2cx"));
}

#[test]
fn only_the_typed_bytes_are_left_without_the_reports() {
    assert_eq!(
        without_viewer_reports(b"\x1b]11;rgb:0000/0000/0000\x07a\x1b[I\r"),
        b"a\r"
    );
    assert_eq!(without_viewer_reports(b"\x1b[?2004;2$y"), b"");
}

#[test]
fn a_status_string_answer_is_not_typing() {
    assert!(!is_typing(b"\x1bP1$r0m\x1b\\"));
    assert!(!is_typing(b"\x1bP1$r61;1\"p\x1b\\\x1bP1$r2 q\x1b\\"));
    assert!(!is_typing(b"\x1bP0$r\x1b\\"));
    assert!(is_typing(b"\x1bP1$rsome words\x1b\\"));
    assert!(is_typing(b"\x1bP1$r0m"));
}

#[test]
fn a_colour_answer_holds_only_a_colour_value() {
    assert!(is_typing(b"\x1b]11;rgb:delete the folder\x07"));
    assert!(is_typing(b"\x1b];rgb:ffff\x07"));
}
