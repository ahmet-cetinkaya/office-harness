// SPDX-License-Identifier: AGPL-3.0-or-later

use super::question_lines::{may_be_text_of_the_person, question_lines};
use crate::value_objects::ScreenView;

/// How many of the bottom rows that show anything are read: a question
/// dialog sits at the bottom, and older output above it must not hold a
/// directive back.
pub(super) const QUESTION_ROWS: usize = 15;

/// Answers that a single key gives, as a CLI prints them.
pub(super) const YES_NO_CHOICES: [&str; 4] = ["(y/n)", "[y/n]", "(yes/no)", "[yes/no]"];

/// Words of a question that asks the person to allow or approve something.
const PERMISSION_PHRASES: [&str; 10] = [
    "do you want to",
    "do you trust",
    "allow once",
    "allow always",
    "allow this",
    "approve this",
    "permission required",
    "requires permission",
    "press enter to confirm",
    "press enter to continue",
];

/// The marks a CLI puts before the selected entry of a choice list.
const SELECTION_MARKS: [char; 7] = ['❯', '›', '▶', '►', '→', '●', '>'];

/// The mark that `codex` puts before a sent text and before a selected choice.
const CODEX_MARK: char = '›';

/// The fewest entries a choice list without numbers has.
const LEAST_CHOICES: usize = 2;

/// The rows that may show below a choice list without numbers, such as a
/// key hint, for the list to still end the screen.
const ROWS_BELOW_A_CHOICE_LIST: usize = 1;

/// The rows that Pi draws under everything else: the working folder and the
/// usage line. A dialog of its own select list ends right above them, with no
/// frame and no hint.
const PI_FOOTER_ROWS: usize = 2;

/// The box-drawing block, which Pi frames its dialogs with.
pub(super) const BOX_DRAWING: std::ops::RangeInclusive<char> = '\u{2500}'..='\u{257f}';

/// The key hint that every dialog of Pi (select, confirm, input, sign-in,
/// first-time setup) shows under its choices or its input line.
const PI_KEY_HINT: &str = "escape/ctrl+c";

/// The titles of Pi's questions that may show no key hint: the one about
/// trusting the project folder, and the two pickers of its sign-in. The
/// provider picker has a search line, which parks the cursor on a prompt.
const PI_QUESTION_TITLES: [&str; 3] = [
    "trust project folder?",
    "select authentication method",
    "select provider to configure",
];

/// Which CLI's screens the check reads: the rules of 0012 for every CLI,
/// plus what Pi's dialogs show (0053 D9). Only an agent of kind `pi` gets
/// the Pi markers, so no other CLI is judged by them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestionMarkers {
    Standard,
    Pi,
    /// For a CLI whose recorded screens show its selection mark also before
    /// a text that the person sent.
    MarkedSentText,
}

impl QuestionMarkers {
    fn row_marks_a_question(self, lowered_row: &str) -> bool {
        self == Self::Pi
            && (lowered_row.contains(PI_KEY_HINT)
                || PI_QUESTION_TITLES
                    .iter()
                    .any(|title| lowered_row.contains(title)))
    }

    /// Whether the row counts as a row below a choice list. Pi frames its
    /// dialogs with rows of box-drawing characters, which show nothing.
    fn row_counts_below_a_list(self, row: &str) -> bool {
        !row.trim().is_empty() && (self != Self::Pi || !is_box_drawing_only(row))
    }

    /// Pi's footer rows do not count below a list when no frame row lies
    /// between the list and them: the list is a dialog, not output that a
    /// framed editor or a framed picker follows.
    fn leaves_footer_unframed(self, rows_after_the_list: &[String]) -> bool {
        self == Self::Pi
            && !rows_after_the_list
                .iter()
                .any(|row| !row.trim().is_empty() && is_box_drawing_only(row))
    }
}

fn is_box_drawing_only(row: &str) -> bool {
    row.chars()
        .all(|character| character.is_whitespace() || BOX_DRAWING.contains(&character))
}

/// True when the bottom of the screen shows a question that a key answers:
/// a yes-or-no choice, a choice list with a selection mark, a row of a live
/// dialog, also inside a frame (0093/FR-003), or words that ask for
/// permission or approval (0012/FR-002). A false match only delays
/// a directive, so the markers lean toward matching.
#[must_use]
pub fn shows_open_question(screen: &ScreenView) -> bool {
    shows_open_question_with(screen, QuestionMarkers::Standard)
}

/// As `shows_open_question`, with the markers of one CLI.
#[must_use]
pub fn shows_open_question_with(screen: &ScreenView, markers: QuestionMarkers) -> bool {
    screen
        .bottom_rows(QUESTION_ROWS)
        .into_iter()
        .any(|row| row_asks_a_question(row, markers))
        || shows_a_selected_choice(screen, markers)
        || ends_with_a_choice_list(screen, markers)
        || !question_lines(screen).is_empty()
}

fn row_asks_a_question(row: &str, markers: QuestionMarkers) -> bool {
    let lowered = row.to_lowercase();
    markers.row_marks_a_question(&lowered)
        || YES_NO_CHOICES.iter().any(|choice| lowered.contains(choice))
        || PERMISSION_PHRASES
            .iter()
            .any(|phrase| lowered.contains(phrase))
}

/// A numbered entry behind a selection mark on one of the bottom rows. Some
/// CLIs draw the same mark before a text that the person sent, and that text
/// can be a numbered list. Above the prompt where the cursor stands such a row
/// is no question: a dialog has the cursor on its mark, away from any prompt,
/// or in a notes field below its indented choices. For a CLI whose screens are
/// not known the row stays a question.
fn shows_a_selected_choice(screen: &ScreenView, markers: QuestionMarkers) -> bool {
    let bottom_rows = || {
        let shown = screen.rows.iter().enumerate().rev();
        shown
            .filter(|(_, row)| !row.trim().is_empty())
            .take(QUESTION_ROWS)
    };
    let prompt_row = bottom_rows()
        .find(|(index, _)| *index == screen.cursor_row)
        .filter(|(_, row)| cursor_is_on_a_prompt(screen) && !starts_a_selected_choice(row))
        .map(|(index, _)| index);
    let is_sent_text = |index: usize, row: &str| {
        markers == QuestionMarkers::MarkedSentText
            && prompt_row.is_some_and(|prompt| index < prompt)
            && may_be_text_of_the_person(row)
            && !is_indented_choice_of_codex(row)
    };
    bottom_rows().any(|(index, row)| starts_a_selected_choice(row) && !is_sent_text(index, row))
}

/// `codex` draws a text that the person sent at the first column, and indents
/// the choices of a question that has a notes field.
fn is_indented_choice_of_codex(row: &str) -> bool {
    row.starts_with(char::is_whitespace) && row.trim_start().starts_with(CODEX_MARK)
}

/// A selection mark, then a number with `.` or `)`, as in `❯ 1. Yes`.
fn starts_a_selected_choice(row: &str) -> bool {
    let Some(rest) = text_after_selection_mark(row) else {
        return false;
    };
    let after_digits = rest.trim_start_matches(|character: char| character.is_ascii_digit());
    after_digits.len() < rest.len() && after_digits.starts_with(['.', ')'])
}

/// The row's text after a leading selection mark, as `Yes` in `❯ Yes`.
pub(super) fn text_after_selection_mark(row: &str) -> Option<&str> {
    Some(row.trim_start().strip_prefix(SELECTION_MARKS)?.trim_start())
}

/// An input prompt has the terminal cursor behind a mark such as `›` or
/// `>`, in the text after it. A dialog parks the cursor on its marked entry,
/// at the mark itself or before it, as `claude` does on `❯ No, exit` of its
/// folder trust question. A list that shows beside a prompt, as a
/// `● answer` row with a `  more` row above the prompt, or a hint row under
/// it, is output or a hint, and does not hold a directive back.
fn cursor_is_on_a_prompt(screen: &ScreenView) -> bool {
    screen.rows.get(screen.cursor_row).is_some_and(|row| {
        text_after_selection_mark(row).is_some()
            && screen.cursor_column > selection_mark_column(row)
    })
}

/// The column of the row's leading selection mark: the count of the
/// characters before it. Every mark takes one column.
fn selection_mark_column(row: &str) -> usize {
    row.chars()
        .take_while(|character| character.is_whitespace())
        .count()
}

/// A choice list without numbers ends the screen, as `❯ No` over `  Yes`:
/// one entry behind a selection mark and more entries on the rows right
/// above or below it, each starting at the column where the marked entry's
/// text starts. A blank row ends the list, and only a key hint may follow
/// it, so a marked row with wrapped text in older output does not count.
fn ends_with_a_choice_list(screen: &ScreenView, markers: QuestionMarkers) -> bool {
    let rows = &screen.rows;
    let beside_a_prompt = cursor_is_on_a_prompt(screen);
    rows.iter().enumerate().any(|(index, row)| {
        // Pi parks the cursor on the marked entry of its own select list.
        let parked_on_the_entry = markers == QuestionMarkers::Pi && screen.cursor_row == index;
        (!beside_a_prompt || parked_on_the_entry)
            && selected_choice_column(row)
                .is_some_and(|column| choice_list_ends_the_screen(rows, index, column, markers))
    })
}

/// The column where the text of a marked entry starts, as 2 in `❯ No`.
fn selected_choice_column(row: &str) -> Option<usize> {
    let text = text_after_selection_mark(row).filter(|text| !text.is_empty())?;
    Some(row.chars().count() - text.chars().count())
}

fn choice_list_ends_the_screen(
    rows: &[String],
    marked: usize,
    column: usize,
    markers: QuestionMarkers,
) -> bool {
    let is_entry = |row: &&String| is_choice_at_column(row, column);
    let above = rows[..marked].iter().rev().take_while(is_entry).count();
    let below = rows[marked + 1..].iter().take_while(is_entry).count();
    let after = &rows[marked + below + 1..];
    let rows_after = after
        .iter()
        .filter(|row| markers.row_counts_below_a_list(row))
        .count();
    let rows_after = if markers.leaves_footer_unframed(after) {
        rows_after.saturating_sub(PI_FOOTER_ROWS)
    } else {
        rows_after
    };
    above + 1 + below >= LEAST_CHOICES && rows_after <= ROWS_BELOW_A_CHOICE_LIST
}

/// A row with text that starts at `column` after spaces only.
fn is_choice_at_column(row: &str, column: usize) -> bool {
    let text = row.trim_start_matches(' ');
    !text.trim().is_empty() && row.len() - text.len() == column
}

#[cfg(test)]
#[path = "open_question.tests.rs"]
mod tests;
