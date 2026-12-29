// SPDX-License-Identifier: AGPL-3.0-or-later

use super::open_question::{BOX_DRAWING, QUESTION_ROWS, YES_NO_CHOICES, text_after_selection_mark};
use crate::value_objects::ScreenView;

/// The answers of an approval that stand side by side on one row.
const APPROVAL_ANSWERS: [&str; 3] = ["allow once", "always allow", "reject"];

/// The fewest of those answers that make the row an approval.
const LEAST_APPROVAL_ANSWERS: usize = 2;

/// How a key hint names what a dialog never offers: these are hints of the
/// input line, or of work that runs, such as "Enter to send, Esc to
/// interrupt".
const ACTIONS_OUTSIDE_A_DIALOG: [&str; 3] = ["send", "stop", "interrupt"];

/// Selection marks that a CLI also draws before the person's own text.
const PROMPT_MARKS: [char; 2] = ['>', '›'];

/// The mark that `claude` draws at the first column before the person's own
/// text, unsent and sent. It indents the same mark in its dialogs.
const PROMPT_MARK_AT_FIRST_COLUMN: char = '❯';

/// The rows of a live dialog among the bottom rows, top first, without their
/// frame and the spaces around them (0093 Terms, "question line"). They are
/// narrower than the words of 0012: text that only names a question, and a
/// question that got its answer, are not among them.
#[must_use]
pub fn question_lines(screen: &ScreenView) -> Vec<String> {
    let framed_rows = screen.bottom_rows(QUESTION_ROWS);
    let rows: Vec<&str> = framed_rows.iter().copied().map(without_frame).collect();
    let numbers: Vec<u32> = rows.iter().copied().filter_map(choice_number).collect();
    let is_question = |framed_row: &&str| {
        let row = without_frame(framed_row);
        offers_answers(row)
            || (is_marked_choice(row, &numbers) && !may_be_text_of_the_person(framed_row))
    };
    if !framed_rows.iter().any(is_question) {
        return Vec::new();
    }
    rows.into_iter()
        .filter(|row| offers_answers(row) || is_marked_choice(row, &numbers))
        .map(str::to_owned)
        .collect()
}

/// Whether a CLI draws the mark of this row before the person's own text.
pub(super) fn may_be_text_of_the_person(framed_row: &str) -> bool {
    framed_row.starts_with(PROMPT_MARK_AT_FIRST_COLUMN)
        || without_frame(framed_row).starts_with(PROMPT_MARKS)
}

fn without_frame(row: &str) -> &str {
    row.trim_matches(|character: char| {
        character.is_whitespace() || BOX_DRAWING.contains(&character)
    })
}

fn offers_answers(row: &str) -> bool {
    let lowered = row.to_lowercase();
    is_approval_row(&lowered) || is_dialog_key_hint(&lowered) || ends_with_yes_or_no(&lowered)
}

fn is_approval_row(lowered: &str) -> bool {
    APPROVAL_ANSWERS
        .iter()
        .filter(|answer| lowered.contains(**answer))
        .count()
        >= LEAST_APPROVAL_ANSWERS
}

/// A hint that gives Enter and Esc an action each. One action for both keys,
/// as in "Thinking... (Enter/Esc to cancel)", offers no choice.
fn is_dialog_key_hint(lowered: &str) -> bool {
    let names_enter = |text: &str| words(text).any(|word| word == "enter");
    let names_escape = |text: &str| words(text).any(|word| word == "esc" || word == "escape");
    let keys_share_an_action = lowered
        .split_whitespace()
        .any(|text| names_enter(text) && names_escape(text));
    let is_outside_a_dialog = words(lowered).any(|word| {
        ACTIONS_OUTSIDE_A_DIALOG
            .iter()
            .any(|action| word.starts_with(action))
    });
    names_enter(lowered) && names_escape(lowered) && !keys_share_an_action && !is_outside_a_dialog
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|character: char| !character.is_alphanumeric())
}

/// Text after the choice, such as a typed answer, means that it was answered.
fn ends_with_yes_or_no(lowered: &str) -> bool {
    let end = lowered.trim_end_matches([':', '?', ' ']);
    YES_NO_CHOICES.iter().any(|choice| end.ends_with(choice))
}

/// A marked number with its neighbour on another row, as `● 1. Allow once`
/// over `2. Reject`.
fn is_marked_choice(row: &str, numbers: &[u32]) -> bool {
    text_after_selection_mark(row)
        .and_then(choice_number)
        .is_some_and(|number| numbers.iter().any(|other| other.abs_diff(number) == 1))
}

/// The number of a choice, marked or not, as 2 in `2. Reject` and `● 2) No`.
fn choice_number(row: &str) -> Option<u32> {
    let text = text_after_selection_mark(row).unwrap_or(row);
    let (digits, _) = text.split_once(['.', ')'])?;
    digits.parse().ok()
}

#[cfg(test)]
#[path = "question_lines.tests.rs"]
mod tests;
