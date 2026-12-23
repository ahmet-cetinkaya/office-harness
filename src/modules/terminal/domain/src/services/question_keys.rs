// SPDX-License-Identifier: AGPL-3.0-or-later

const ESCAPE: char = '\u{1b}';

/// The keys that a person typed at one question (0094 Terms), read only to
/// tell whether they are an answer key: exactly one printable character, or
/// a lone Escape. An arrow or Tab is none, because it can bring back or
/// complete a whole line that nobody counts here.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QuestionKeys {
    inputs: usize,
    first_is_answer: bool,
}

impl QuestionKeys {
    /// Reads one input that the person typed or pasted at the question. The
    /// terminal's own replies are not that, and the caller leaves them out.
    pub fn feed(&mut self, input: &[u8]) {
        if self.inputs == 0 {
            self.first_is_answer = is_answer_key(input);
        }
        self.inputs += 1;
    }

    #[must_use]
    pub fn are_an_answer_key(&self) -> bool {
        self.inputs == 1 && self.first_is_answer
    }
}

fn is_answer_key(input: &[u8]) -> bool {
    let Ok(text) = std::str::from_utf8(input) else {
        return false;
    };
    let mut characters = text.chars();
    match (characters.next(), characters.next()) {
        (Some(key), None) => key == ESCAPE || !key.is_control(),
        _ => false,
    }
}

#[cfg(test)]
#[path = "question_keys.tests.rs"]
mod tests;
