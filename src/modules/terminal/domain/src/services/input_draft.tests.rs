// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn after(inputs: &[&[u8]]) -> InputDraft {
    let mut draft = InputDraft::default();
    for input in inputs {
        let _ = draft.feed(input);
    }
    draft
}

fn sent_by(inputs: &[&[u8]]) -> SentLine {
    let mut draft = InputDraft::default();
    inputs
        .iter()
        .map(|input| draft.feed(input))
        .max()
        .unwrap_or_default()
}

#[test]
fn enter_tells_whether_the_line_it_sent_held_text() {
    assert_eq!(sent_by(&[b"fix login\r"]), SentLine::WithText);
    assert_eq!(sent_by(&[b"fix login", b"\r"]), SentLine::WithText);
    assert_eq!(sent_by(&[b"\r"]), SentLine::Empty);
    assert_eq!(sent_by(&[b"draft", b"\x15", b"\r"]), SentLine::Empty);
    assert_eq!(sent_by(&[b"half a line"]), SentLine::Nothing);
}

#[test]
fn enter_on_a_command_of_the_program_is_no_line_with_text() {
    assert_eq!(sent_by(&[b"/model\r"]), SentLine::Command);
    assert_eq!(sent_by(&[b"/", b"\x7f", b"yes", b"\r"]), SentLine::WithText);
    assert_eq!(sent_by(&[b"use src/main.rs\r"]), SentLine::WithText);
    assert_eq!(sent_by(&[b"/model\r", b"use main\r"]), SentLine::WithText);
}

#[test]
fn a_command_with_a_path_behind_its_name_is_a_command_and_a_path_is_text() {
    assert_eq!(sent_by(&[b"/review src/main.rs\r"]), SentLine::Command);
    assert_eq!(sent_by(&[b"/home/me/notes.md\r"]), SentLine::WithText);
    assert_eq!(
        sent_by(&[b"/home/me", b" is the folder\r"]),
        SentLine::WithText
    );
}

#[test]
fn enter_after_keys_that_show_no_text_is_a_line_with_unseen_text() {
    let keys: [&[u8]; 5] = [b"\x1b[B", b"\x1bOA", b"\x1b", b"\x17", b"  "];
    for key in keys {
        assert_eq!(sent_by(&[key, b"\r"]), SentLine::Unseen, "{key:?}");
    }
    assert_eq!(sent_by(&[b"\x1b[A", b" and test it\r"]), SentLine::WithText);
    assert_eq!(sent_by(&[b"x\x7f\x1b[B", b"\r"]), SentLine::Unseen);
}

#[test]
fn enter_on_a_line_that_a_word_erase_emptied_sends_unseen_text() {
    const CTRL_W: &[u8] = b"\x17";
    const ALT_BACKSPACE: &[u8] = b"\x1b\x7f";
    for erase in [CTRL_W, ALT_BACKSPACE] {
        assert_eq!(sent_by(&[b"yes", erase, b"\r"]), SentLine::Unseen);
        assert_eq!(sent_by(&[b"yes  ", erase, b"\r"]), SentLine::Unseen);
        assert_eq!(
            sent_by(&[b"use main", erase, erase, b"\r"]),
            SentLine::Unseen
        );
        assert_eq!(sent_by(&[b"use main", erase, b"\r"]), SentLine::WithText);
        assert_eq!(sent_by(&[b"yes", erase, b"no", b"\r"]), SentLine::WithText);
        assert_eq!(sent_by(&[b"/model opus", erase, b"\r"]), SentLine::Command);
        assert_eq!(
            sent_by(&[b"/model", erase, b"use main\r"]),
            SentLine::WithText
        );
    }
}

#[test]
fn enter_on_blanks_that_an_erase_left_sends_unseen_text() {
    assert_eq!(sent_by(&[b"  x", b"\x7f", b"\r"]), SentLine::Unseen);
}

#[test]
fn a_choice_changes_nothing_of_the_text_at_the_line() {
    let line_after_a_choice = |before: &[u8], choice: &[u8], next: &[u8]| {
        let mut draft = after(&[before]);
        let sent_by_choice = draft.feed_choice(choice);
        (sent_by_choice, draft.feed(next))
    };

    assert_eq!(
        line_after_a_choice(b"", b"3", b"\r"),
        (SentLine::Nothing, SentLine::Unseen)
    );
    assert_eq!(
        line_after_a_choice(b"", b"opus\r", b"\r"),
        (SentLine::Unseen, SentLine::Empty)
    );
    assert_eq!(
        line_after_a_choice(b"use main", b"3", b"\r"),
        (SentLine::Nothing, SentLine::WithText)
    );
    assert_eq!(
        line_after_a_choice(b"", b"3", b"use main\r"),
        (SentLine::Nothing, SentLine::WithText)
    );
}

#[test]
fn a_choice_still_holds_the_line() {
    let mut draft = InputDraft::default();
    let _ = draft.feed_choice(b"3");
    assert!(draft.is_unsent());
}

#[test]
fn a_line_break_in_a_message_sends_nothing_and_holds_the_line() {
    const CTRL_J: &[u8] = b"\n";
    let breaks: [&[&[u8]]; 3] = [&[CTRL_J], &[b"\\", b"\r"], &[b"\\\r"]];
    for keys in breaks {
        let mut draft = after(&[b"first line"]);
        for key in keys {
            assert_eq!(draft.feed(key), SentLine::Nothing, "{keys:?}");
        }
        assert!(draft.is_unsent(), "{keys:?}");
        assert_eq!(draft.line_ends(), 0, "{keys:?}");
        assert_eq!(draft.feed(b"\r"), SentLine::WithText, "{keys:?}");
        assert!(!draft.is_unsent(), "{keys:?}");
    }
}

#[test]
fn a_backslash_that_is_not_right_before_enter_breaks_no_line() {
    assert_eq!(sent_by(&[b"a\\b\r"]), SentLine::WithText);
    assert_eq!(sent_by(&[b"a\\", b"\x7f", b"\r"]), SentLine::WithText);
}

#[test]
fn enter_inside_a_paste_sends_nothing() {
    assert_eq!(
        sent_by(&[b"\x1b[200~two\rlines\x1b[201~"]),
        SentLine::Nothing
    );
    assert_eq!(
        sent_by(&[b"\x1b[200~two\rlines\x1b[201~", b"\r"]),
        SentLine::WithText
    );
}

#[test]
fn typed_text_is_unsent_until_enter() {
    assert!(after(&[b"half a line"]).is_unsent());
    assert!(!after(&[b"half a line", b"\r"]).is_unsent());
    assert!(!InputDraft::default().is_unsent());
}

#[test]
fn erasing_every_character_clears_the_line() {
    assert!(!after(&[b"ab", b"\x7f\x7f"]).is_unsent());
    assert!(after(&[b"abc", b"\x7f\x08"]).is_unsent());
    assert!(!after(&[b"\x7f\x7f"]).is_unsent());
}

#[test]
fn a_line_clearing_key_clears_the_line() {
    assert!(!after(&[b"draft", b"\x15"]).is_unsent());
    assert!(!after(&[b"draft", b"\x03"]).is_unsent());
}

#[test]
fn an_arrow_or_a_word_erase_keeps_the_line_held() {
    // Up may recall an earlier line; the count cannot see what it holds.
    assert!(after(&[b"\x1b[A"]).is_unsent());
    assert!(after(&[b"\x1bOA"]).is_unsent());
    assert!(after(&[b"\x17"]).is_unsent());
    assert!(after(&[b"\x1b"]).is_unsent());
    assert!(!after(&[b"\x1b[A", b"\r"]).is_unsent());
}

#[test]
fn a_line_break_inside_a_paste_does_not_send_it() {
    assert!(after(&[b"\x1b[200~one\rtwo\x1b[201~"]).is_unsent());
    assert!(!after(&[b"\x1b[200~one\x1b[201~", b"\r"]).is_unsent());
}

#[test]
fn focus_and_mouse_reports_edit_nothing() {
    assert!(!after(&[b"\x1b[I", b"\x1b[O", b"\x1b[<0;10;5M", b"\x1b[<0;10;5m"]).is_unsent());
}

#[test]
fn an_escape_sequence_split_across_inputs_is_read_once() {
    assert!(!after(&[b"\x1b[", b"I"]).is_unsent());
    assert!(!after(&[b"\x1b[", b"200~x\x1b[2", b"01~\x7f"]).is_unsent());
}

#[test]
fn a_lone_escape_holds_the_line_until_a_later_enter() {
    assert!(after(&[b"draft", b"\x1b"]).is_unsent());
    assert!(!after(&[b"draft", b"\x1b", b"\r"]).is_unsent());
    // An Alt chord comes in one input; its Enter does not send the line.
    assert!(after(&[b"draft", b"\x1b\r"]).is_unsent());
}

#[test]
fn only_a_key_that_sends_or_clears_the_line_ends_it() {
    let mut draft = InputDraft::default();
    let _ = draft.feed(b"a\x7f\x1b[I\x1b[200~x\r\x1b[201~");
    assert_eq!(draft.line_ends(), 0);
    let _ = draft.feed(b"\r");
    let _ = draft.feed(b"\x15");
    let _ = draft.feed(b"\x03");
    assert_eq!(draft.line_ends(), 3);
}
