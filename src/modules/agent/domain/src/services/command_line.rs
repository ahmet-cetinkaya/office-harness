// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;

use crate::errors::AgentError;
use crate::value_objects::AgentCommand;

const QUOTE: char = '"';
const ESCAPE: char = '\\';

/// Splits the command text into the program and its fixed arguments, by the
/// rule of the Windows C runtime on every platform.
///
/// White space outside double quotes separates words, and a pair of double
/// quotes wraps text that holds white space (an empty pair is an empty
/// argument). A backslash is literal, unless a run of backslashes ends at a
/// double quote: then each pair of backslashes stands for one backslash, and
/// an odd one out makes the quote a literal quote. So paths like
/// `\\server\share\tool` and `C:\Program Files\x` need no escaping, and a
/// quoted path that ends in a backslash writes it twice, as in `"C:\dir\\"`.
/// Nothing else is interpreted: no variables, no globs.
///
/// # Errors
/// `UnreadableCommand` for a quote that is never closed, or a command whose first
/// word is empty.
pub fn split_command(command: &AgentCommand) -> Result<(String, Vec<String>), AgentError> {
    let mut words = split_words(command.as_str())?.into_iter();
    let program = words.next().filter(|program| !program.is_empty());
    let Some(program) = program else {
        return Err(AgentError::UnreadableCommand {
            reason: "command must start with a program name",
        });
    };
    Ok((program, words.collect()))
}

fn split_words(text: &str) -> Result<Vec<String>, AgentError> {
    let characters: Vec<char> = text.chars().collect();
    let mut words = Vec::new();
    let mut word = String::new();
    let mut in_word = false;
    let mut in_quotes = false;
    let mut index = 0;
    while let Some(&character) = characters.get(index) {
        match character {
            ESCAPE => {
                let run = characters[index..]
                    .iter()
                    .take_while(|&&next| next == ESCAPE)
                    .count();
                index += run;
                in_word = true;
                if characters.get(index) == Some(&QUOTE) {
                    word.extend(std::iter::repeat_n(ESCAPE, run / 2));
                    if run % 2 == 1 {
                        word.push(QUOTE);
                        index += 1;
                    }
                } else {
                    word.extend(std::iter::repeat_n(ESCAPE, run));
                }
            }
            QUOTE => {
                in_quotes = !in_quotes;
                in_word = true;
                index += 1;
            }
            space if space.is_whitespace() && !in_quotes => {
                if in_word {
                    words.push(std::mem::take(&mut word));
                    in_word = false;
                }
                index += 1;
            }
            other => {
                word.push(other);
                in_word = true;
                index += 1;
            }
        }
    }
    if in_quotes {
        return Err(AgentError::UnreadableCommand {
            reason: "command has a double quote that is never closed",
        });
    }
    if in_word {
        words.push(word);
    }
    Ok(words)
}

/// The lower-cased file stem of a program word: the name that picks the CLI
/// adapter and that a session keeps as its origin (0037). `None` when the
/// word has no stem.
#[must_use]
pub fn program_stem(program: &str) -> Option<String> {
    Path::new(program)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .map(str::to_ascii_lowercase)
}

/// The `program_stem` of the command's first word. `None` for a command that
/// cannot be split.
#[must_use]
pub fn command_program_stem(command: &AgentCommand) -> Option<String> {
    let (program, _) = split_command(command).ok()?;
    program_stem(&program)
}

/// Whether any argument is one of the options, alone (`--flag`) or with its
/// value attached (`--flag=value`).
#[must_use]
pub fn passes_option(arguments: &[String], names: &[&str]) -> bool {
    arguments.iter().any(|argument| {
        names.iter().any(|name| {
            argument == name
                || argument
                    .strip_prefix(name)
                    .is_some_and(|rest| rest.starts_with('='))
        })
    })
}

#[cfg(test)]
#[path = "command_line.tests.rs"]
mod tests;
