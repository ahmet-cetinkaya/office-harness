// SPDX-License-Identifier: AGPL-3.0-or-later

use super::open_question::BOX_DRAWING;
use crate::value_objects::ScreenView;

/// The placeholder in the empty input box of the start screen.
const INPUT_PLACEHOLDER: &str = "Ask anything";
/// How many rows below the placeholder the input box ends: a blank row, the
/// row with the agent and the model, and the lower frame.
const INPUT_BOX_ROWS: usize = 3;
/// What separates the agent from the model in the input box.
const MODEL_SEPARATOR: &str = " · ";

/// What the screen of `opencode` says about its start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpencodeStartScreen {
    /// The program shows nothing yet, or an input box without a model: it has
    /// not read its models, and a text sent now goes to a model of its own
    /// choice.
    Loading,
    /// The input box names a model. For a moment this can still be the
    /// default of the program and not the chosen model.
    NamesAModel,
    /// Any other screen, such as an open session.
    Left,
}

impl OpencodeStartScreen {
    #[must_use]
    pub fn read(screen: &ScreenView) -> Self {
        if screen.rows.iter().all(|row| row.trim().is_empty()) {
            return Self::Loading;
        }
        let Some(input_row) = screen
            .rows
            .iter()
            .position(|row| starts_with_the_placeholder(row))
        else {
            return Self::Left;
        };
        let names_a_model = screen
            .rows
            .iter()
            .skip(input_row + 1)
            .take(INPUT_BOX_ROWS)
            .any(|row| row.contains(MODEL_SEPARATOR));
        if names_a_model {
            Self::NamesAModel
        } else {
            Self::Loading
        }
    }
}

/// True for the input row, and false for a line of output that only quotes the
/// placeholder.
fn starts_with_the_placeholder(row: &str) -> bool {
    row.trim_start_matches(|character: char| {
        character.is_whitespace() || BOX_DRAWING.contains(&character)
    })
    .starts_with(INPUT_PLACEHOLDER)
}

#[cfg(test)]
#[path = "opencode_start_screen.tests.rs"]
mod tests;
