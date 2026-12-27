// SPDX-License-Identifier: AGPL-3.0-or-later

use std::time::{Duration, Instant};

use super::*;
use crate::services::{QuestionChange, StandingQuestion, shows_open_question};

/// The bottom rows of a screen of a real CLI, with invented commands, files,
/// and answers.
macro_rules! recorded_screen {
    ($name:literal) => {
        screen(include_str!(concat!(
            "../../tests/fixtures/questions/",
            $name,
            ".txt"
        )))
    };
}

fn screen(text: &str) -> ScreenView {
    let rows: Vec<String> = text.lines().map(str::to_owned).collect();
    ScreenView {
        cursor_row: rows.len().saturating_sub(1),
        rows,
        cursor_column: 0,
    }
}

const QUIET: Duration = Duration::from_secs(5);

/// What the office reads in 3 quiet periods of `screen` while a sign above
/// it moves every 0.1 s, as in the recordings.
fn asks_beside_a_moving_sign(mut screen: ScreenView) -> Vec<(Duration, QuestionChange)> {
    let start = Instant::now();
    let mut question = StandingQuestion::new(QUIET);
    screen.rows.insert(0, String::new());
    (0..150)
        .filter_map(|tick: u32| {
            screen.rows[0] = format!("sign {}", tick % 8);
            let passed = Duration::from_millis(100) * tick;
            let now = start + passed;
            let change = question.observe(question_lines(&screen), now, now)?;
            Some((passed, change))
        })
        .collect()
}

#[test]
fn the_dialogs_of_gemini_and_opencode_are_questions_before_the_office_types() {
    let dialogs = [
        (
            recorded_screen!("gemini-approve-command"),
            vec!["● 1. Allow once"],
        ),
        (
            recorded_screen!("gemini-approve-file"),
            vec!["● 1. Allow once"],
        ),
        (
            recorded_screen!("gemini-choice"),
            vec![
                "● 1.  First",
                "Enter to select · ↑/↓ to navigate · Esc to cancel",
            ],
        ),
        (
            recorded_screen!("gemini-folder-trust"),
            vec!["● 1. Trust folder (work)"],
        ),
        (
            recorded_screen!("gemini-sign-in"),
            vec!["● 1. Sign in with Google"],
        ),
        (
            recorded_screen!("gemini-command-asks-yes-or-no"),
            vec!["Overwrite a.txt? [y/N]"],
        ),
        (
            recorded_screen!("opencode-approve-command"),
            vec![
                "Allow once   Always allow   Reject        ctrl+f fullscreen  ⇆ select  enter confirm",
            ],
        ),
        (
            recorded_screen!("opencode-approve-file"),
            vec![
                "Allow once   Always allow   Reject        ctrl+f fullscreen  ⇆ select  enter confirm",
            ],
        ),
        (
            recorded_screen!("opencode-question"),
            vec!["↑↓ select  enter submit  esc dismiss"],
        ),
    ];
    for (dialog, lines) in dialogs {
        assert_eq!(question_lines(&dialog), lines);
        assert!(shows_open_question(&dialog), "{lines:?}");
        assert_eq!(
            asks_beside_a_moving_sign(dialog),
            [(QUIET, QuestionChange::Shown)],
            "{lines:?}"
        );
    }
}

#[test]
fn work_and_finished_turns_of_gemini_and_opencode_have_no_question_line() {
    for (name, quiet) in [
        (
            "gemini-command-asked-and-ended",
            recorded_screen!("gemini-command-asked-and-ended"),
        ),
        (
            "gemini-silent-command",
            recorded_screen!("gemini-silent-command"),
        ),
        (
            "opencode-silent-command",
            recorded_screen!("opencode-silent-command"),
        ),
        ("opencode-finished", recorded_screen!("opencode-finished")),
    ] {
        assert_eq!(question_lines(&quiet), Vec::<String>::new(), "{name}");
        assert_eq!(asks_beside_a_moving_sign(quiet), [], "{name}");
    }
}

/// A known gap (0093/A2): it looks like normal output of a quiet command.
#[test]
fn a_command_that_asks_for_a_password_has_no_question_line() {
    let password = recorded_screen!("gemini-command-asks-password");
    assert_eq!(question_lines(&password), Vec::<String>::new());
}

#[test]
fn a_numbered_text_of_the_person_is_not_a_question_line() {
    for text in [
        "⠋ Working\n\n> 1. fix the test\n  2. run it",
        "• Working (3s • esc to interrupt)\n› 1. fix the test\n  2. run it\n  ? for shortcuts",
        "╭─────╮\n│ > 1. fix the test │\n│   2. run it       │\n╰─────╯",
        "─────\n❯ 1. fix the test\n  2. run it\n─────\n  ⏸ manual mode on",
        "❯ 1. fix the test\n  2. run it\n\n● OK\n\n─────\n❯ use main\n─────",
    ] {
        assert_eq!(question_lines(&screen(text)), Vec::<String>::new());
    }
}

#[test]
fn a_prompt_mark_counts_beside_another_row_of_the_dialog() {
    let approval =
        screen("› 1. Yes, proceed (y)\n  2. No (esc)\n\n  Press enter to confirm or esc to cancel");
    assert_eq!(
        question_lines(&approval),
        [
            "› 1. Yes, proceed (y)",
            "Press enter to confirm or esc to cancel"
        ]
    );
}

/// Both forms of `claude`: a mark at the first column with a key hint, and an
/// indented mark without one.
#[test]
fn a_dialog_with_the_prompt_mark_of_claude_is_a_question() {
    let with_hint = screen("❯ 1. main\n  2. develop\n\nEnter to select · Esc to cancel");
    assert_eq!(
        question_lines(&with_hint),
        ["❯ 1. main", "Enter to select · Esc to cancel"]
    );
    let indented = screen(" Do you want to proceed?\n ❯ 1. Yes\n   2. No\n\n Esc to cancel");
    assert_eq!(question_lines(&indented), ["❯ 1. Yes"]);
}

#[test]
fn a_moved_mark_and_the_other_number_form_are_question_lines() {
    let moved = screen("   1) Yes\n ❯ 2) No");
    assert_eq!(question_lines(&moved), ["❯ 2) No"]);
}

#[test]
fn a_mark_with_no_neighbour_or_no_number_is_not_a_question_line() {
    for text in ["● 1. Done", "● 1. One\n\n  7. Seven", "● Done.\n● More."] {
        assert_eq!(question_lines(&screen(text)), Vec::<String>::new());
    }
}

#[test]
fn hints_of_the_input_line_and_of_running_work_are_not_question_lines() {
    for hint in [
        "Enter to send, Esc to interrupt",
        "enter send · esc clear",
        "enter queue · escape stops",
        "Thinking... (Enter/Esc to cancel)",
        "enter/q/esc close",
        "Thinking... (esc to cancel, 3s)",
    ] {
        assert_eq!(question_lines(&screen(hint)), Vec::<String>::new());
        assert!(!shows_open_question(&screen(hint)), "{hint}");
    }
}

#[test]
fn a_yes_or_no_choice_counts_only_at_the_end_of_its_row() {
    for question in ["Continue? [Y/n]", "Delete it (yes/no)?", "Sure (y/n): "] {
        assert_eq!(question_lines(&screen(question)), [question.trim()]);
    }
    for answered in ["Continue? [Y/n] y", "printf 'Sure? (y/n)'; read answer"] {
        assert_eq!(question_lines(&screen(answered)), Vec::<String>::new());
    }
}

#[test]
fn words_of_a_question_in_an_answer_are_not_a_question_line() {
    let answer = "Permission required for that. Do you want to go on?\nReject it if not.";
    assert_eq!(question_lines(&screen(answer)), Vec::<String>::new());
}

/// A known false match (0093/A3): `claude` draws `●` before each answer, so
/// a numbered answer reads like a marked choice.
#[test]
fn an_answer_that_starts_with_a_filled_circle_and_a_number_reads_as_a_choice() {
    let answer = screen("● 1. Add the test\n  2. Run it\n\n> ");
    assert_eq!(question_lines(&answer), ["● 1. Add the test"]);
}

/// A known false match (0093/A3): prose can name both keys or two answers.
#[test]
fn a_sentence_that_names_both_keys_or_two_answers_reads_as_a_dialog() {
    for sentence in [
        "Enter saves, Escape cancels.",
        "Pick always allow or reject.",
    ] {
        assert_eq!(question_lines(&screen(sentence)), [sentence]);
    }
}
