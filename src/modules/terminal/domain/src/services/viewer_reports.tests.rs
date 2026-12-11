// SPDX-License-Identifier: AGPL-3.0-or-later

use super::is_typing;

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
