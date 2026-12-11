// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn emulator(columns: u16, rows: u16) -> ScreenEmulator {
    ScreenEmulator::new(TerminalSize::new(columns, rows).expect("valid size"), 1000)
}

#[test]
fn answers_a_cursor_query_with_the_cursor_after_the_text_before_it() {
    let mut screen = emulator(80, 24);
    let replies = screen.process(b"abc\x1b[6ndef");
    assert_eq!(replies, b"\x1b[1;4R");
}

#[test]
fn a_query_split_across_two_reads_gets_exactly_one_answer() {
    let mut screen = emulator(80, 24);
    assert_eq!(screen.process(b"\x1b["), Vec::new());
    assert_eq!(screen.process(b"6n"), b"\x1b[1;1R");
    assert_eq!(screen.process(b"more"), Vec::new());
}

#[test]
fn the_last_line_is_the_last_non_empty_line_without_codes() {
    let mut screen = emulator(80, 24);
    screen.process(b"first\r\n\x1b[31mred plain\x1b[0m\r\n");
    assert_eq!(screen.last_line().as_deref(), Some("red plain"));
}

#[test]
fn a_carriage_return_redraw_counts_once_in_the_last_line() {
    let mut screen = emulator(80, 24);
    screen.process(b"0%\r50%\r100%\r\n");
    assert_eq!(screen.last_line().as_deref(), Some("100%"));
}

#[test]
fn a_line_wrapped_across_rows_reads_as_one_line() {
    let mut screen = emulator(10, 24);
    screen.process(b"0123456789ABCDEFGHIJ\r\n");
    assert_eq!(screen.last_line().as_deref(), Some("0123456789ABCDEFGHIJ"));
}

#[test]
fn an_empty_screen_has_no_last_line() {
    let mut screen = emulator(80, 24);
    assert_eq!(screen.last_line(), None);
    screen.process(b"\r\n\r\n");
    assert_eq!(screen.last_line(), None);
}

#[test]
fn the_last_line_follows_the_alternate_screen() {
    let mut screen = emulator(80, 24);
    screen.process(b"main line\r\n");
    screen.process(b"\x1b[?1049h\x1b[2J\x1b[1;1Hprogress: 40%");
    assert_eq!(screen.last_line().as_deref(), Some("progress: 40%"));
    screen.process(b"\x1b[?1049l");
    assert_eq!(screen.last_line().as_deref(), Some("main line"));
}

#[test]
fn a_bell_outside_an_osc_string_is_counted_and_taken_once() {
    let mut screen = emulator(80, 24);
    screen.process(b"ready\x07");
    assert_eq!(screen.last_line().as_deref(), Some("ready"));
    assert_eq!(screen.take_bells(), 1);
    assert_eq!(screen.take_bells(), 0);
}

#[test]
fn every_bell_of_a_repeated_ring_is_counted() {
    let mut screen = emulator(80, 24);
    screen.process(b"\x07\x07\x07");
    assert_eq!(screen.take_bells(), 3);
}

#[test]
fn a_bell_that_ends_a_window_title_is_not_a_bell() {
    let mut screen = emulator(80, 24);
    screen.process(b"\x1b]2;window title\x07after\x07");
    assert_eq!(screen.last_line().as_deref(), Some("after"));
    assert_eq!(screen.take_bells(), 1);
}

#[test]
fn a_bell_split_across_reads_is_counted_once_when_it_completes() {
    let mut screen = emulator(80, 24);
    screen.process(b"\x07");
    assert_eq!(screen.take_bells(), 1);
    screen.process(b"\x1b]2;ti");
    assert_eq!(screen.take_bells(), 0);
    screen.process(b"tle\x07");
    assert_eq!(screen.take_bells(), 0);
}

#[test]
fn a_snapshot_redraws_the_alternate_screen_and_the_input_modes() {
    let mut original = emulator(40, 10);
    original.process(b"\x1b[?1049h\x1b[2J\x1b[3;5HFULL-SCREEN\x1b[?2004h\x1b[?1h");
    let snapshot = original.snapshot();

    let mut replica = emulator(40, 10);
    replica.process(&snapshot);
    assert_eq!(
        replica.parser.screen().contents(),
        original.parser.screen().contents()
    );
    assert!(replica.parser.screen().alternate_screen());
    assert!(replica.bracketed_paste());
    assert!(replica.parser.screen().application_cursor());
}

#[test]
fn a_snapshot_carries_the_scrollback_rows() {
    let mut original = emulator(20, 4);
    for number in 0..30 {
        original.process(format!("row{number:02}\r\n").as_bytes());
    }
    let text = String::from_utf8(original.snapshot()).expect("snapshot is text");
    for number in 0..30 {
        assert_eq!(
            text.matches(&format!("row{number:02}")).count(),
            1,
            "row {number}"
        );
    }
}

#[test]
fn a_resize_changes_the_snapshot_size() {
    let mut screen = emulator(80, 24);
    screen.resize(TerminalSize::new(100, 30).expect("valid size"));
    screen.process(b"x");
    assert_eq!(screen.size, TerminalSize::new(100, 30).expect("valid size"));
}

#[test]
fn the_cursor_line_is_the_row_where_the_cursor_stands() {
    let mut screen = emulator(40, 5);
    screen.process(b"first\r\nTerminate batch job (Y/N)? ");
    assert!(
        screen
            .cursor_line()
            .starts_with("Terminate batch job (Y/N)?")
    );
}

#[test]
fn the_screen_view_holds_the_visible_rows_and_the_cursor_row() {
    let mut screen = emulator(20, 3);
    screen.process(b"old\r\nquestion? (y/n)\r\n> typed");
    let view = screen.screen_view();
    assert_eq!(view.rows.len(), 3);
    assert_eq!(view.rows[1], "question? (y/n)");
    assert_eq!(view.cursor_row, 2);
    assert_eq!(view.rows[view.cursor_row], "> typed");
}

/// One read of a recorded output stream, or a resize the viewer made.
enum Recorded {
    Output(Vec<u8>),
    Resize(TerminalSize),
}

fn recorded_stream(text: &str) -> Vec<Recorded> {
    text.lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| match line.split(' ').collect::<Vec<_>>()[..] {
            ["output", hex] => Recorded::Output(
                (0..hex.len())
                    .step_by(2)
                    .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).expect("hex"))
                    .collect(),
            ),
            ["resize", rows, columns] => Recorded::Resize(
                TerminalSize::new(
                    columns.parse().expect("columns"),
                    rows.parse().expect("rows"),
                )
                .expect("valid size"),
            ),
            _ => panic!("unknown recorded line: {line}"),
        })
        .collect()
}

/// Whether each read of the stream changed a cell, in order.
fn cell_changes_of(stream: Vec<Recorded>) -> Vec<bool> {
    let mut screen = emulator(120, 40);
    let mut changes = Vec::new();
    for item in stream {
        match item {
            Recorded::Output(bytes) => {
                screen.process(&bytes);
                changes.push(screen.take_cell_change());
            }
            Recorded::Resize(size) => screen.resize(size),
        }
    }
    changes
}

#[test]
fn an_idle_claude_answers_focus_and_pointer_without_a_change_and_a_resize_with_one() {
    let changes = cell_changes_of(recorded_stream(include_str!(
        "../../tests/fixtures/idle-claude.stream"
    )));
    // Reads 0 to 9 draw the prompt and, ten seconds after the start, clear a
    // hint line once. Then the viewer sends focus out, focus in, and pointer
    // moves (reads 10 to 12), resizes to 41 rows (reads 13 and 14) and back
    // (reads 15 and 16), and sends focus out again (read 17). A resize makes
    // the CLI lay its screen out anew: one change, which alone never makes a
    // run of visible output (0050/FR-002).
    let after_drawing = &changes[10..];
    assert_eq!(
        after_drawing,
        [false, false, false, false, true, false, true, false],
        "{changes:?}"
    );
}

#[test]
fn modes_cursor_moves_and_a_title_change_no_cell() {
    let mut screen = emulator(80, 24);
    screen.process(b"prompt> ");
    assert!(screen.take_cell_change());
    screen.process(b"\x1b[?2004h\x1b[?1004h\x1b[?25l\x1b[5;5H\x1b]0;title\x07\x1b[?25h");
    assert!(!screen.take_cell_change());
}

#[test]
fn drawing_the_same_text_again_changes_no_cell_but_a_new_colour_does() {
    let mut screen = emulator(80, 24);
    screen.process(b"\x1b[2J\x1b[Hworking");
    assert!(screen.take_cell_change());
    screen.process(b"\x1b[2J\x1b[Hworking");
    assert!(!screen.take_cell_change());
    screen.process(b"\x1b[H\x1b[31mworking\x1b[0m");
    assert!(screen.take_cell_change());
}
