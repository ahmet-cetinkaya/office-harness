// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn screen(rows: &[&str]) -> ScreenView {
    ScreenView {
        rows: rows.iter().map(|row| (*row).to_owned()).collect(),
        cursor_row: rows.len().saturating_sub(1),
        cursor_column: 0,
    }
}

#[test]
fn a_yes_or_no_choice_is_a_question() {
    assert!(shows_open_question(&screen(&["Overwrite the file? (y/n)"])));
    assert!(shows_open_question(&screen(&["Continue? [Y/n]"])));
    assert!(shows_open_question(&screen(&["Delete it (yes/no)?"])));
}

#[test]
fn a_choice_list_with_a_selection_mark_is_a_question() {
    let dialog = [
        "Run this command?",
        "❯ 1. Yes",
        "  2. Yes, and remember",
        "  3. No",
    ];
    assert!(shows_open_question(&screen(&dialog)));
    assert!(shows_open_question(&screen(&["› 2) Allow"])));
    assert!(shows_open_question(&screen(&["● 1. Proceed"])));
}

#[test]
fn a_request_for_permission_is_a_question() {
    assert!(shows_open_question(&screen(&["Do you want to proceed?"])));
    assert!(shows_open_question(&screen(&[
        "Do you trust the files in this folder?"
    ])));
    assert!(shows_open_question(&screen(&[
        "  Allow once   Allow always   Reject"
    ])));
    assert!(shows_open_question(&screen(&[
        "Permission required: write file"
    ])));
}

#[test]
fn an_idle_prompt_is_not_a_question() {
    assert!(!shows_open_question(&screen(&[
        "Done. The tests pass.",
        "",
        "> "
    ])));
    assert!(!shows_open_question(&screen(&["user@host:~$ "])));
    assert!(!shows_open_question(&ScreenView::default()));
}

#[test]
fn a_numbered_list_without_a_selection_mark_is_not_a_question() {
    let output = ["Next steps:", "1. Add the test", "2. Run it", "> "];
    assert!(!shows_open_question(&screen(&output)));
}

#[test]
fn a_quoted_markdown_list_row_matches_and_only_delays() {
    // A `>` quote before a numbered item reads like a selected choice. The
    // match only holds the directive back (spec A3), so it stays a match
    // rather than a guess about which `>` rows quote, while the cursor does
    // not stand behind the mark of the prompt.
    assert!(shows_open_question(&screen(&["> 1. item", "> "])));
}

#[test]
fn a_question_above_the_bottom_rows_is_not_read() {
    let mut rows = vec!["Continue? (y/n)"];
    rows.extend(["line"; QUESTION_ROWS]);
    assert!(!shows_open_question(&screen(&rows)));
}

#[test]
fn blank_rows_do_not_push_a_question_out_of_the_bottom_rows() {
    let mut rows = vec!["Continue? (y/n)"];
    rows.extend([""; 40]);
    assert!(shows_open_question(&screen(&rows)));
}

#[test]
fn a_choice_list_without_numbers_at_the_bottom_is_a_question() {
    let dialog = [
        " Pick a mode for this folder.",
        "",
        " ❯ Leave",
        "   Stay and work here",
        "",
        " Enter to confirm · Esc to cancel",
        "",
        "",
    ];
    assert!(shows_open_question(&screen(&dialog)));
    assert!(shows_open_question(&screen(&[
        "Pick a fruit",
        "  Apple",
        "> Pear",
        "  Plum"
    ])));
}

#[test]
fn a_numbered_choice_list_with_a_hint_below_is_still_a_question() {
    let dialog = [
        " Pick a mode.",
        " ❯ 1. Leave",
        "   2. Stay",
        "",
        " Esc to cancel",
    ];
    assert!(shows_open_question(&screen(&dialog)));
}

#[test]
fn output_with_a_quote_row_is_not_a_question() {
    let output = [
        "The review says:",
        "> Keep the guard clause first.",
        "I agree with that.",
        "> ",
    ];
    assert!(!shows_open_question(&screen(&output)));
}

#[test]
fn a_marked_row_with_wrapped_text_above_more_output_is_not_a_question() {
    let output = [
        "● The answer wraps",
        "  onto a second row.",
        "",
        "────────",
        "❯ ",
        "────────",
    ];
    assert!(!shows_open_question(&screen(&output)));
}

#[test]
fn a_blank_row_ends_a_choice_list() {
    let idle = ["› Ask anything", "", "  ? for shortcuts"];
    assert!(!shows_open_question(&screen(&idle)));
}

/// A screen whose cursor sits at `cursor_row` and `cursor_column`.
fn screen_with_cursor(rows: &[&str], cursor_row: usize, cursor_column: usize) -> ScreenView {
    ScreenView {
        cursor_row,
        cursor_column,
        ..screen(rows)
    }
}

#[test]
fn an_idle_prompt_below_wrapped_output_is_not_a_question() {
    let idle = ["● The answer wraps", "  onto a second row.", "› "];
    assert!(!shows_open_question(&screen_with_cursor(&idle, 2, 2)));
}

#[test]
fn an_idle_prompt_with_a_hint_at_its_text_column_is_not_a_question() {
    let idle = ["Done.", "", "> draft text", "  ? for shortcuts"];
    assert!(!shows_open_question(&screen_with_cursor(&idle, 2, 12)));
}

#[test]
fn a_choice_list_with_the_cursor_below_it_is_still_a_question() {
    let dialog = [" ❯ Leave", "   Stay and work here", "", " Enter to confirm"];
    assert!(shows_open_question(&screen_with_cursor(&dialog, 3, 1)));
}

/// The folder trust question of `claude`, read from a real run: the cursor
/// is hidden and parked on the mark of the selected entry.
#[test]
fn a_choice_list_with_the_cursor_on_its_mark_is_still_a_question() {
    let dialog = [
        " Quick safety check: Is this a project you created or one you trust?",
        "",
        " \u{276f} No, exit",
        "   Yes, I trust this folder",
        "",
        " Enter to confirm \u{b7} Esc to cancel",
    ];
    assert!(shows_open_question(&screen_with_cursor(&dialog, 2, 1)));
}

// The screens below are the T1 hands-on screens of Pi 1.10.0, cut to the rows
// that matter: the first lines, the dialog or the answer, and the footer.

const BORDER: &str = "────────────────────────────────────────";
const PI_HEADER: [&str; 5] = [
    " ▀▀█  v1.10.0",
    " █▀ █ escape interrupt · ctrl+c/ctrl+d clear/exit · / commands · ! bash · ctrl+o more",
    " Press ctrl+o to show full startup help and loaded resources.",
    "",
    "[Extensions]",
];
const PI_FOOTER: [&str; 3] = [BORDER, "/tmp/work", "0.0%/8.0k (auto)"];
const SELECT_HINT: &str = " ↑↓ navigate  enter select  escape/ctrl+c cancel";

fn pi_screen(body: &[&str]) -> ScreenView {
    let rows: Vec<&str> = PI_HEADER
        .iter()
        .chain(body)
        .chain(PI_FOOTER.iter())
        .copied()
        .collect();
    screen(&rows)
}

fn pi_list_dialog_screens() -> Vec<(&'static str, ScreenView)> {
    let trust = [
        BORDER,
        "",
        " Trust project folder?",
        " /tmp/work",
        "",
        " → Trust",
        "   Trust parent folder (/tmp)",
        "   Do not trust",
        "",
        SELECT_HINT,
    ];
    let first_time_setup = [
        BORDER,
        "",
        " Welcome to pi, the minimal coding agent.",
        "",
        " Opt-in to anonymous usage data sharing?",
        "",
        " → Share anonymous usage data",
        "   Don't share",
        "",
        " ↑↓ navigate  enter finish  escape/ctrl+c skip setup",
    ];
    let missing_session_folder = [
        BORDER,
        "",
        " Session cwd does not exist: /tmp/gone",
        "",
        " → Continue in /tmp/work (asks again next time)",
        "   Fork into /tmp/work (new session ID, original kept)",
        "   Cancel",
        "",
        SELECT_HINT,
    ];
    let select = [
        BORDER,
        "",
        " Pick a flavor",
        "",
        " → Vanilla",
        "   Chocolate",
        "   Mint",
        "",
        SELECT_HINT,
    ];
    let confirm = [
        " select -> Chocolate",
        "",
        BORDER,
        "",
        " Delete everything?",
        " This cannot be undone",
        "",
        " → Yes",
        "   No",
        "",
        SELECT_HINT,
    ];
    vec![
        ("trust", pi_screen(&trust)),
        ("first-time-setup", pi_screen(&first_time_setup)),
        ("missing-session-folder", pi_screen(&missing_session_folder)),
        ("ext-select", pi_screen(&select)),
        ("ext-confirm", pi_screen(&confirm)),
    ]
}

/// A dialog of Pi's own select list: no title, no hint, no frame. Its footer
/// follows at once.
fn custom_select_list() -> ScreenView {
    let rows = [
        " ▀▀█  v1.10.0",
        " █▀ █ escape interrupt · ctrl+c/ctrl+d clear/exit",
        "[Extensions]",
        "  t1ext.ts",
        "",
        " input -> Ada",
        "",
        "Custom list dialog (t1)",
        "→ Alpha",
        "  Beta",
        "  Gamma",
        "/tmp/work",
        "0.0%/8.0k (auto)",
    ];
    ScreenView {
        // The cursor sits on the marked entry, past its mark.
        cursor_row: 8,
        cursor_column: 3,
        ..screen(&rows)
    }
}

fn pi_input_dialog_screens() -> Vec<(&'static str, ScreenView)> {
    let input = [
        " confirm -> true",
        "",
        BORDER,
        "",
        " Your name:",
        "",
        ">",
        "",
        " enter submit  escape/ctrl+c cancel",
    ];
    let sign_in_methods = [
        BORDER,
        "",
        " Select authentication method:",
        "",
        " → Sign in with an account",
        "   Sign in with an API key",
        "",
        SELECT_HINT,
    ];
    let sign_in_providers = [
        BORDER,
        "",
        " Select provider to configure:",
        "",
        ">",
        "",
        " → Radius ✦ • not configured",
        "   OpenRouter ✦ • not configured",
        "   Anthropic • not configured",
        "   (1/44)",
    ];
    let sign_in_api_key = [
        BORDER,
        " Login to Radius",
        "",
        " Enter Radius API key",
        ">",
        " (escape/ctrl+c to cancel, enter to submit)",
    ];
    vec![
        ("ext-input", pi_screen(&input)),
        ("ext-custom-select-list", custom_select_list()),
        ("signin-methods", pi_screen(&sign_in_methods)),
        ("signin-providers", pi_screen(&sign_in_providers)),
        ("signin-api-key", pi_screen(&sign_in_api_key)),
        (
            "fork-offer",
            screen(&[
                "Session found in different project: /tmp/other",
                "Fork this session into current directory? [y/N]",
            ]),
        ),
    ]
}

fn pi_dialog_screens() -> Vec<(&'static str, ScreenView)> {
    let mut screens = pi_list_dialog_screens();
    screens.extend(pi_input_dialog_screens());
    screens
}

fn pi_quiet_screens() -> Vec<(&'static str, ScreenView)> {
    let working = [
        " ✓ New session started",
        "",
        " STUBSLOW go",
        "",
        " slow answer word",
        "",
        "── ⠸ Working ─────────────────────────────────────",
    ];
    let finished = [" hello", "", " Stub answer one.", ""];
    let error = [
        " STUBERROR x",
        "",
        " Error: 400: {\"message\":\"stub forced error\"}",
        " If this looks like a pi bug, use /bug to send a report to the developers.",
        "",
    ];
    let after_escape = [
        " STUBSLOW go",
        "",
        " slow answer word",
        "",
        " Operation aborted",
        "",
    ];
    let resume_list = [
        BORDER,
        "",
        "Resume Session (Current Folder)        ◉ Current Folder | ○ All",
        "tab scope · re:<pattern> regex · \"phrase\" exact",
        "ctrl+s sort · ctrl+n named · ctrl+d delete · ctrl+p path (off) · ctrl+r rename",
        "",
        ">",
        "",
        "› a \"b\" c",
        "  /quit",
        "  -x",
        "  web fix login T-1",
        "  hello",
    ];
    vec![
        ("idle-editor", pi_screen(&[BORDER, ""])),
        ("working", pi_screen(&working)),
        ("finished-answer", pi_screen(&finished)),
        ("error", pi_screen(&error)),
        ("after-escape", pi_screen(&after_escape)),
        (
            "continue-history",
            pi_screen(&[" hello from A", "", " Stub answer one.", ""]),
        ),
        ("resume-list", pi_screen(&resume_list)),
    ]
}

#[test]
fn each_question_screen_of_pi_is_found_with_the_pi_markers() {
    for (name, screen) in pi_dialog_screens() {
        assert!(
            shows_open_question_with(&screen, QuestionMarkers::Pi),
            "{name} is a question"
        );
    }
}

#[test]
fn the_idle_working_finished_and_error_screens_of_pi_are_not_questions() {
    for (name, screen) in pi_quiet_screens() {
        assert!(
            !shows_open_question_with(&screen, QuestionMarkers::Pi),
            "{name} is no question"
        );
    }
}

#[test]
fn a_dialog_that_only_the_pi_markers_know_stays_open_for_the_standard_markers() {
    let (_, input) = pi_dialog_screens()
        .into_iter()
        .find(|(name, _)| *name == "signin-providers")
        .expect("the fixture exists");
    assert!(!shows_open_question_with(&input, QuestionMarkers::Standard));
    assert!(!shows_open_question(&input));
}

#[test]
fn rows_of_box_drawing_do_not_count_below_a_choice_list_for_pi() {
    let rows = [" → Yes", "   No", BORDER, " ──── ──── "];
    assert!(!shows_open_question_with(
        &screen(&rows),
        QuestionMarkers::Standard
    ));
    assert!(shows_open_question_with(
        &screen(&rows),
        QuestionMarkers::Pi
    ));
}

#[test]
fn the_standard_markers_judge_screens_of_other_clis_as_before() {
    let screens: [(&[&str], bool); 5] = [
        (&["Do you want to proceed?", "❯ 1. Yes", "  2. No"], true),
        (&["Allow once   Allow always   Reject"], true),
        (&["● Done.", "", "> "], false),
        (&["Esc to cancel", BORDER, "/tmp/work", "model"], false),
        (&["Continue? [Y/n]"], true),
    ];
    for (rows, expected) in screens {
        assert_eq!(
            shows_open_question_with(&screen(rows), QuestionMarkers::Standard),
            expected
        );
        assert_eq!(shows_open_question(&screen(rows)), expected);
    }
}

#[test]
fn the_held_screens_of_pi_without_a_dialog_have_no_question_line() {
    for (name, screen) in pi_quiet_screens() {
        assert_eq!(question_lines(&screen), Vec::<String>::new(), "{name}");
    }
}

// The screens below are whole screens of real CLIs (claude 2.1.358, codex
// 0.177.4, gemini 0.74.1, opencode 2.5.1, pi 1.10.0) with the place of the
// cursor. `claude`, `gemini`, and `pi` hide the cursor also at the prompt, so
// only its place tells a prompt from a dialog.
macro_rules! screen_at_cursor {
    ($name:literal, $row:literal, $column:literal) => {{
        let text = include_str!(concat!("../../tests/fixtures/cursors/", $name, ".txt"));
        let rows: Vec<&str> = text.lines().collect();
        ($name, screen_with_cursor(&rows, $row, $column))
    }};
}

fn markers_of(name: &str) -> QuestionMarkers {
    match name.split('-').next() {
        Some("pi") => QuestionMarkers::Pi,
        Some("opencode") => QuestionMarkers::Standard,
        _ => QuestionMarkers::MarkedSentText,
    }
}

#[test]
fn a_numbered_list_that_the_person_sent_is_no_question_at_the_prompt() {
    let screens = [
        screen_at_cursor!("claude-list-sent", 33, 2),
        screen_at_cursor!("claude-list-and-draft", 33, 9),
        screen_at_cursor!("codex-list-sent", 32, 2),
        screen_at_cursor!("codex-list-and-draft", 32, 9),
        screen_at_cursor!("gemini-list-sent", 23, 3),
        screen_at_cursor!("gemini-list-and-draft", 23, 10),
        screen_at_cursor!("opencode-list-sent", 30, 5),
        screen_at_cursor!("pi-list-sent", 32, 0),
        screen_at_cursor!("pi-list-and-draft", 32, 7),
    ];
    for (name, screen) in screens {
        assert!(
            !shows_open_question_with(&screen, markers_of(name)),
            "{name} is no question"
        );
    }
}

#[test]
fn a_dialog_below_a_sent_numbered_list_is_a_question() {
    let screens = [
        screen_at_cursor!("claude-approve-command", 30, 1),
        screen_at_cursor!("claude-approve-command-moved", 31, 1),
        screen_at_cursor!("claude-choose-model", 26, 2),
        screen_at_cursor!("codex-approve-command", 35, 100),
        screen_at_cursor!("codex-choose-model", 35, 100),
        screen_at_cursor!("gemini-approve-command", 33, 0),
        screen_at_cursor!("opencode-approve-command", 16, 6),
    ];
    for (name, screen) in screens {
        assert!(
            shows_open_question_with(&screen, markers_of(name)),
            "{name} is a question"
        );
    }
}

/// Doubt holds a text back: a list that is not sent yet, and a sent list with
/// a cursor anywhere but behind the mark of an empty or written prompt.
#[test]
fn a_numbered_row_stays_a_question_while_the_cursor_is_not_at_the_prompt() {
    for (name, screen) in [
        screen_at_cursor!("claude-list-unsent", 33, 10),
        screen_at_cursor!("codex-list-unsent", 32, 10),
        screen_at_cursor!("gemini-list-unsent", 19, 11),
    ] {
        assert!(
            shows_open_question_with(&screen, markers_of(name)),
            "{name}"
        );
    }
    let sent = ["\u{276f} 1. blue", "  2. green", "", "\u{276f} "];
    let asks = |screen| shows_open_question_with(&screen, QuestionMarkers::MarkedSentText);
    assert!(!asks(screen_with_cursor(&sent, 3, 2)));
    for (row, column) in [(3, 0), (2, 2), (0, 2), (9, 2)] {
        let elsewhere = screen_with_cursor(&sent, row, column);
        assert!(asks(elsewhere), "cursor at {row}, {column}");
    }
    let numbered_prompt = ["\u{276f} 1. Yes", "  2. No", "\u{276f} 3. Other"];
    assert!(asks(screen_with_cursor(&numbered_prompt, 2, 10)));
}

#[test]
fn an_indented_mark_of_claude_above_the_prompt_stays_a_question() {
    let dialog = [" \u{276f} 1. Yes", "   2. No", "", "\u{276f} "];
    assert!(shows_open_question_with(
        &screen_with_cursor(&dialog, 3, 2),
        QuestionMarkers::MarkedSentText
    ));
}

/// The questions that a CLI asks for its model, in a terminal of 45 columns.
/// The notes field of `codex` looks like a prompt below the choices, and its
/// key hint wraps there, so that no row names both keys.
#[test]
fn a_question_of_the_model_stays_a_question_with_the_cursor_in_its_text_field() {
    for (name, screen) in [
        screen_at_cursor!("claude-question", 27, 2),
        screen_at_cursor!("claude-question-own-answer", 32, 7),
        screen_at_cursor!("claude-question-many-choices", 26, 2),
        screen_at_cursor!("claude-question-many-own-answer", 31, 12),
        screen_at_cursor!("claude-question-many-next", 35, 0),
        screen_at_cursor!("codex-question", 34, 18),
        screen_at_cursor!("codex-question-notes", 31, 4),
        screen_at_cursor!("codex-question-notes-typed", 31, 11),
    ] {
        assert!(
            shows_open_question_with(&screen, markers_of(name)),
            "{name} is a question"
        );
    }
}

/// `claude` indents the mark of its dialogs and `gemini` draws another one, so
/// a cursor behind a mark in a field below the choices changes nothing.
#[test]
fn a_question_of_claude_or_gemini_with_a_field_below_stays_a_question() {
    let dialogs = [
        [" \u{276f} 1. Blue", "   2. Green", "", " \u{276f} my own"],
        [" \u{25cf} 1. Blue", "   2. Green", "", " > my own"],
    ];
    for dialog in dialogs {
        assert!(
            shows_open_question_with(
                &screen_with_cursor(&dialog, 3, 4),
                QuestionMarkers::MarkedSentText
            ),
            "{dialog:?}"
        );
    }
}

/// The prompt of `agy` could not be recorded without an account, and any
/// other program can draw what it likes, so their rows hold a text back.
#[test]
fn a_numbered_row_of_a_cli_without_a_recording_stays_a_question() {
    let sent = ["> 1. blue", "  2. green", "", "> "];
    assert!(shows_open_question(&screen_with_cursor(&sent, 3, 2)));
}
