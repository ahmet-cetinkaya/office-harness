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

/// The rows of a terminal of `columns` that shows the kept lines.
fn shown_at(columns: u16, lines: &[u8]) -> Vec<String> {
    let mut later = emulator(columns, 12);
    later.process(lines);
    let mut rows = later.screen_view().rows;
    rows.truncate(
        rows.iter()
            .rposition(|row| !row.is_empty())
            .map_or(0, |last| last + 1),
    );
    rows
}

#[test]
fn finished_lines_of_a_wide_drawing_read_right_in_a_narrow_terminal() {
    let mut screen = emulator(20, 6);
    let rule = "-".repeat(20);
    // As a CLI draws its input box, and draws it again over itself.
    screen.process(format!("{rule}\r\n> \r\n{rule}\x1b[1A\r> hello\x1b[K").as_bytes());

    let lines = screen.finished_lines();

    assert_eq!(
        shown_at(20, &lines),
        [rule.as_str(), "> hello", rule.as_str()]
    );
    assert_eq!(
        shown_at(12, &lines),
        [
            "------------",
            "--------",
            "> hello",
            "------------",
            "--------"
        ]
    );
}

#[test]
fn a_finished_line_that_the_width_broke_is_one_line_again() {
    let mut screen = emulator(10, 3);
    let words = "one two three four five six seven";
    screen.process(format!("{words}\r\n{words}\r\nend").as_bytes());

    let shown = shown_at(40, &screen.finished_lines());

    assert_eq!(shown, [words, words, "end"]);
}

#[test]
fn the_look_of_a_finished_line_ends_with_it() {
    let mut screen = emulator(20, 3);
    screen.process(b"\x1b[41mred\r\nstill red\r\n\x1b[mplain");

    let lines = String::from_utf8(screen.finished_lines()).expect("text");

    let last = lines.lines().last().expect("a line");
    assert_eq!(last, "plain");
    assert_eq!(lines.matches("41m").count(), 2, "{lines:?}");
}

#[test]
fn the_screen_of_a_full_screen_program_comes_after_the_lines_before_it() {
    let mut screen = emulator(20, 3);
    screen.process(b"a\r\nb\r\nc\r\nd\x1b[?1049h\x1b[Hprogram\x1b[3;1Hfooter");

    let shown = shown_at(20, &screen.finished_lines());

    assert_eq!(shown, ["a", "b", "c", "d", "program", "", "footer"]);
}

#[test]
fn an_empty_screen_has_no_finished_line() {
    assert_eq!(emulator(20, 3).finished_lines(), b"");
}

/// Ten lines of ninety letters at 100 columns; at the end most have scrolled
/// away and the terminal is 40 columns wide.
fn narrowed_after_wide_lines() -> (ScreenEmulator, Vec<String>) {
    let lines: Vec<String> = (0..10)
        .map(|number| format!("start-{number} {} end-{number}", "x".repeat(75)))
        .collect();
    let mut screen = emulator(100, 3);
    screen.process(lines.join("\r\n").as_bytes());
    screen.resize(TerminalSize::new(40, 3).expect("size"));
    let scrolled_away = lines[..7].to_vec();
    (screen, scrolled_away)
}

#[test]
fn a_line_that_scrolled_away_stays_whole_when_the_terminal_gets_narrower() {
    let (mut screen, scrolled_away) = narrowed_after_wide_lines();

    let finished = String::from_utf8(screen.finished_lines()).expect("text");

    let kept: Vec<&str> = finished.lines().take(scrolled_away.len()).collect();
    assert_eq!(kept, scrolled_away);
}

#[test]
fn a_client_that_attaches_after_the_terminal_got_narrower_gets_the_whole_lines() {
    let (mut screen, scrolled_away) = narrowed_after_wide_lines();

    let snapshot = String::from_utf8(screen.snapshot()).expect("text");

    for line in scrolled_away {
        assert!(snapshot.contains(&line), "{line} is not in {snapshot:?}");
    }
}

#[test]
fn a_long_line_broken_at_the_old_width_is_whole_after_the_terminal_got_narrower() {
    let line = "0123456789".repeat(15);
    let mut screen = emulator(100, 3);
    screen.process(format!("{line}\r\na\r\nb\r\nc\r\nd").as_bytes());
    screen.resize(TerminalSize::new(40, 3).expect("size"));

    let finished = String::from_utf8(screen.finished_lines()).expect("text");

    assert_eq!(finished.lines().next(), Some(line.as_str()));
}
