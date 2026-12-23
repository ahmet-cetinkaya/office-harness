// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

const ESCAPE_KEY: &[u8] = b"\x1b";
const UP: &[u8] = b"\x1b[A";

fn are_an_answer_key(inputs: &[&[u8]]) -> bool {
    let mut keys = QuestionKeys::default();
    for input in inputs {
        keys.feed(input);
    }
    keys.are_an_answer_key()
}

#[test]
fn one_printable_character_or_a_lone_escape_is_an_answer_key() {
    for key in [&b"1"[..], b"y", "é".as_bytes(), ESCAPE_KEY] {
        assert!(are_an_answer_key(&[key]), "{key:?}");
    }
}

#[test]
fn any_other_single_input_is_no_answer_key() {
    for input in [
        UP,
        b"\x1b[B",
        b"\x1b[C",
        b"\x1b[D",
        b"\x1bOA",
        b"\x1bOB",
        b"\x1bOC",
        b"\x1bOD",
        b"\t",
        b"\x1b[Z",
        b"12",
        b"\x1b[200~1\x1b[201~",
        b"\r",
        b"1\r",
        b"\x7f",
        b"\x08",
        b"\x03",
        b"\x1by",
        b"\xff",
        b"",
    ] {
        assert!(!are_an_answer_key(&[input]), "{input:?}");
    }
}

#[test]
fn a_second_key_ends_the_answer() {
    let runs: [&[&[u8]]; 7] = [
        &[b"1", b"2"],
        &[UP, b"1"],
        &[b"\t", b"1"],
        &[b"1", UP],
        &[ESCAPE_KEY, UP],
        &[b"1", b"\r"],
        &[b"1", b"\x7f"],
    ];
    for run in runs {
        assert!(!are_an_answer_key(run), "{run:?}");
    }
}

#[test]
fn no_key_is_no_answer_key() {
    assert!(!are_an_answer_key(&[]));
}
