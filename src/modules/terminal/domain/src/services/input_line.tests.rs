// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

const LONG_TEXT: &str = "Please run the full test suite and report every failure you see";

fn screen(rows: &[&str], cursor_row: usize) -> ScreenView {
    ScreenView {
        rows: rows.iter().map(|row| (*row).to_owned()).collect(),
        cursor_row,
        cursor_column: 0,
    }
}

#[test]
fn an_echoed_text_shows() {
    let before = screen(&["ready", "> "], 1);
    let after = screen(&["ready", "> hello member"], 1);
    assert!(shows_typed_text(&before, &after, "hello member"));
}

#[test]
fn a_text_in_a_framed_input_box_shows() {
    let before = screen(&["╭──────────╮", "│ >        │", "╰──────────╯"], 1);
    let after = screen(&["╭──────────╮", "│ > hello  │", "╰──────────╯"], 1);
    assert!(shows_typed_text(&before, &after, "hello"));
}

#[test]
fn a_text_wrapped_over_two_rows_shows() {
    let before = screen(&["output", "> "], 1);
    let after = screen(
        &[
            "> Please run the full test suite and rep",
            "ort every failure you see",
        ],
        1,
    );
    assert!(shows_typed_text(&before, &after, LONG_TEXT));
}

#[test]
fn a_line_that_already_showed_the_text_does_not_count() {
    let same = screen(&["> hello member"], 0);
    assert!(!shows_typed_text(&same, &same, "hello member"));
}

#[test]
fn a_question_that_does_not_echo_shows_nothing() {
    let dialog = screen(&["Run it?", "  Yes", "  No"], 2);
    assert!(!shows_typed_text(&dialog, &dialog, "hello member"));
}

#[test]
fn a_new_paste_placeholder_shows() {
    let before = screen(&["> "], 0);
    let after = screen(&["> [Pasted text #1 +3 lines]"], 0);
    assert!(shows_typed_text(&before, &after, LONG_TEXT));
}

#[test]
fn a_placeholder_that_was_there_before_does_not_count() {
    let same = screen(&["> [Pasted text #1]"], 0);
    assert!(!shows_typed_text(&same, &same, LONG_TEXT));
}

#[test]
fn a_text_far_above_the_cursor_does_not_count() {
    let before = screen(&["", "", "", "> "], 3);
    let after = screen(&["hello member", "", "", "> "], 3);
    assert!(!shows_typed_text(&before, &after, "hello member"));
}

#[test]
fn a_blank_text_never_shows() {
    let after = screen(&["> "], 0);
    assert!(!shows_typed_text(&ScreenView::default(), &after, "   "));
}

const COMMAND: &str = "/rename Fix the login of the office";

#[test]
fn a_command_counts_only_as_a_whole() {
    let whole = screen(&["› /rename Fix the login of the office"], 0);
    let its_end = screen(&["› x Fix the login of the office"], 0);
    assert_eq!(times_command_shows(&whole, COMMAND), 1);
    assert_eq!(times_command_shows(&its_end, COMMAND), 0);
}

#[test]
fn a_command_that_wraps_over_many_narrow_rows_shows() {
    let narrow = screen(
        &[
            "output",
            "│› /rename│",
            "│ Fix the │",
            "│ login of│",
            "│ the offi│",
            "│ ce      │",
        ],
        5,
    );
    assert_eq!(times_command_shows(&narrow, COMMAND), 1);
}

/// As `claude` draws it: the sent command and its answer stay right over the
/// input line, and the border there names the session.
#[test]
fn a_sent_command_over_the_input_line_does_not_count() {
    let sent = screen(
        &[
            "❯ /rename Fix the login of the office",
            "  ⎿  Session renamed to: Fix the login of the office",
            "",
            "──────── Fix the login of the office ─",
            "❯ ",
            "──────────────────────────────────────",
        ],
        4,
    );
    assert_eq!(times_command_shows(&sent, COMMAND), 0);
}

#[test]
fn a_command_that_wraps_under_a_border_shows() {
    let typed = screen(
        &[
            "──────── The old name ─",
            "❯ /rename Fix the login",
            "  of the office",
            "───────────────────────",
        ],
        2,
    );
    assert_eq!(times_command_shows(&typed, COMMAND), 1);
}

#[test]
fn a_wrapped_name_with_box_lines_shows_whole() {
    let command = "/rename Fix the login of ── the ── office today";
    let typed = screen(
        &[
            "───────────────────────",
            "❯ /rename Fix the login",
            "  of ── the ── office",
            "  today",
            "───────────────────────",
        ],
        3,
    );
    assert_eq!(times_command_shows(&typed, command), 1);
}

#[test]
fn an_empty_command_never_shows() {
    assert_eq!(times_command_shows(&screen(&["› "], 0), " "), 0);
}
