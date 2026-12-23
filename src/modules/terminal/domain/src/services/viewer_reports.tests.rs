// SPDX-License-Identifier: AGPL-3.0-or-later

use super::{is_typing, without_viewer_reports};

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
    assert!(without_viewer_reports(b"\x1b[?2004;2$y").is_empty());
}
