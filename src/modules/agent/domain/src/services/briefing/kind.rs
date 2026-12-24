// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt::Write as _;

use crate::services::command_line::{passes_option, program_stem};

const NOT_A_KNOWN_CLI: &str = "The program is not a CLI that the office knows";
const BATCH_ROUTE: &str = "The CLI starts through a batch file on this machine";
const OWN_START_INSTRUCTIONS: &str =
    "The agent's command already passes its own start instructions";
const OWN_FIRST_PROMPT: &str = "The agent's command already passes its own first prompt";

const CLAUDE_START_OPTIONS: &[&str] = &[
    APPENDED_INSTRUCTIONS_OPTION,
    "--append-system-prompt-file",
    "--system-prompt",
    "--system-prompt-file",
];
const PI_START_OPTIONS: &[&str] = &[APPENDED_INSTRUCTIONS_OPTION, "--system-prompt"];
const GEMINI_FIRST_PROMPT_OPTIONS: &[&str] = &["-i", "--prompt-interactive", "-p", "--prompt"];
const CODEX_CONFIG_OPTIONS: &[&str] = &["-c", "--config"];
/// The config key that carries the briefing into a `codex` start.
pub const CODEX_INSTRUCTIONS_KEY: &str = "developer_instructions";

/// The option of `claude` and of `pi` that adds to their own instructions.
const APPENDED_INSTRUCTIONS_OPTION: &str = "--append-system-prompt";
/// With the value `off`, a continued `claude` session takes the instructions
/// of this start in place of those of its first one.
const CLAUDE_SNAPSHOT_OPTION: &str = "--system-prompt-snapshot";
const CLAUDE_SNAPSHOT_OFF: &str = "off";

/// A CLI that the office knows how to brief.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BriefingKind {
    Claude,
    Codex,
    Gemini,
    Opencode,
    Agy,
    Pi,
}

/// How a briefing reaches the CLI, in the order of 0068/FR-002.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BriefingWay {
    StartInstructions,
    FirstPrompt,
    Typed,
    None,
}

impl BriefingWay {
    /// The word that the given-briefing table keeps.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::StartInstructions => "start_instructions",
            Self::FirstPrompt => "first_prompt",
            Self::Typed => "typed",
            Self::None => "none",
        }
    }

    /// The way that a stored word names, or `None` for a word this build
    /// does not know.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        [
            Self::StartInstructions,
            Self::FirstPrompt,
            Self::Typed,
            Self::None,
        ]
        .into_iter()
        .find(|way| way.as_str() == word)
    }
}

/// The way that a start uses and, when an earlier way was skipped, why.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WayChoice {
    pub way: BriefingWay,
    pub reason: Option<&'static str>,
}

/// The kind of CLI that a program word names, on the same stem as the CLI
/// adapters. `None` for every other program, a shell or a script included.
#[must_use]
pub fn briefing_kind(program: &str) -> Option<BriefingKind> {
    match program_stem(program)?.as_str() {
        "claude" => Some(BriefingKind::Claude),
        "codex" => Some(BriefingKind::Codex),
        "gemini" => Some(BriefingKind::Gemini),
        "opencode" => Some(BriefingKind::Opencode),
        "agy" => Some(BriefingKind::Agy),
        "pi" => Some(BriefingKind::Pi),
        _ => None,
    }
}

/// The first way, in the order of 0068/FR-002, that the kind takes and that
/// the user's arguments leave free. `setting_refusal` says why this start
/// cannot take start instructions. A launch through a batch file passes no
/// briefing argument, because that route cannot carry a multi-line argument
/// and no shell may be used; a way that names a file still works there.
#[must_use]
pub fn choose_way(
    kind: Option<BriefingKind>,
    arguments: &[String],
    is_batch_script: bool,
    setting_refusal: Option<&'static str>,
) -> WayChoice {
    let Some(kind) = kind else {
        return WayChoice {
            way: BriefingWay::None,
            reason: Some(NOT_A_KNOWN_CLI),
        };
    };
    let mut skipped_reason = None;
    for way in argument_ways(kind) {
        let refusal = way.reason_to_skip(arguments, is_batch_script, setting_refusal);
        if refusal.is_none() {
            return WayChoice {
                way: way.way,
                reason: skipped_reason,
            };
        }
        skipped_reason = skipped_reason.or(refusal);
    }
    WayChoice {
        way: BriefingWay::Typed,
        reason: skipped_reason,
    }
}

/// A way that a start itself uses, and how to tell that the user's arguments
/// already use it.
struct ArgumentWay {
    way: BriefingWay,
    /// The start names a file that holds the text, not the text.
    names_a_file: bool,
    reason_when_passed: &'static str,
    is_passed: fn(&[String]) -> bool,
}

impl ArgumentWay {
    fn reason_to_skip(
        &self,
        arguments: &[String],
        is_batch_script: bool,
        setting_refusal: Option<&'static str>,
    ) -> Option<&'static str> {
        if is_batch_script && !self.names_a_file {
            return Some(BATCH_ROUTE);
        }
        if (self.is_passed)(arguments) {
            return Some(self.reason_when_passed);
        }
        setting_refusal.filter(|_| self.way == BriefingWay::StartInstructions)
    }
}

fn argument_ways(kind: BriefingKind) -> &'static [ArgumentWay] {
    match kind {
        BriefingKind::Claude => &[ArgumentWay {
            way: BriefingWay::StartInstructions,
            names_a_file: false,
            reason_when_passed: OWN_START_INSTRUCTIONS,
            is_passed: |arguments| passes_option(arguments, CLAUDE_START_OPTIONS),
        }],
        BriefingKind::Pi => &[ArgumentWay {
            way: BriefingWay::StartInstructions,
            names_a_file: false,
            reason_when_passed: OWN_START_INSTRUCTIONS,
            is_passed: |arguments| passes_option(arguments, PI_START_OPTIONS),
        }],
        BriefingKind::Codex => &[
            ArgumentWay {
                way: BriefingWay::StartInstructions,
                names_a_file: false,
                reason_when_passed: OWN_START_INSTRUCTIONS,
                is_passed: passes_codex_instructions,
            },
            ArgumentWay {
                way: BriefingWay::FirstPrompt,
                names_a_file: false,
                reason_when_passed: OWN_FIRST_PROMPT,
                is_passed: passes_positional_prompt,
            },
        ],
        BriefingKind::Gemini | BriefingKind::Agy => &[ArgumentWay {
            way: BriefingWay::FirstPrompt,
            names_a_file: false,
            reason_when_passed: OWN_FIRST_PROMPT,
            is_passed: |arguments| passes_option(arguments, GEMINI_FIRST_PROMPT_OPTIONS),
        }],
        // `opencode` can submit the prompt of its start before it knows the
        // chosen model, and the text then goes to a model of another provider.
        // So a start that takes no file gets the briefing typed.
        BriefingKind::Opencode => &[ArgumentWay {
            way: BriefingWay::StartInstructions,
            names_a_file: true,
            reason_when_passed: OWN_START_INSTRUCTIONS,
            // The file is one more entry beside those of the person.
            is_passed: |_| false,
        }],
    }
}

/// A `-c` or `--config` whose key is `developer_instructions`, in the forms
/// `-c key=value`, `-c=key=value`, `-ckey=value`, `--config key=value`, and
/// `--config=key=value`.
fn passes_codex_instructions(arguments: &[String]) -> bool {
    arguments.iter().enumerate().any(|(index, argument)| {
        let setting = if CODEX_CONFIG_OPTIONS.contains(&argument.as_str()) {
            arguments.get(index + 1).map(String::as_str)
        } else {
            attached_config_setting(argument)
        };
        setting.is_some_and(|setting| {
            setting
                .split_once('=')
                .is_some_and(|(key, _)| key.trim() == CODEX_INSTRUCTIONS_KEY)
        })
    })
}

fn attached_config_setting(argument: &str) -> Option<&str> {
    if let Some(setting) = argument.strip_prefix("--config=") {
        return Some(setting);
    }
    let setting = argument.strip_prefix("-c")?;
    Some(setting.strip_prefix('=').unwrap_or(setting))
}

/// The CLI's grammar is not known here, so any argument that is not an
/// option counts as a prompt, even the value of an option other than the
/// config option: the briefing then goes the next way, which never breaks
/// the user's command.
fn passes_positional_prompt(arguments: &[String]) -> bool {
    arguments.iter().enumerate().any(|(index, argument)| {
        let follows_config_option =
            index > 0 && CODEX_CONFIG_OPTIONS.contains(&arguments[index - 1].as_str());
        !argument.starts_with('-') && !follows_config_option
    })
}

/// The arguments that give `text` to a CLI of `kind` the way `way` says: the
/// option and the one argument that holds the whole text. The text is never
/// split into words. The ways `Typed` and `None` pass no argument.
#[must_use]
pub fn briefing_arguments(kind: BriefingKind, way: BriefingWay, text: &str) -> Vec<String> {
    let option_and_text = |option: &str, value: String| vec![option.to_owned(), value];
    match (kind, way) {
        (BriefingKind::Claude | BriefingKind::Pi, BriefingWay::StartInstructions) => {
            option_and_text(APPENDED_INSTRUCTIONS_OPTION, text.to_owned())
        }
        (BriefingKind::Codex, BriefingWay::StartInstructions) => option_and_text(
            "-c",
            format!("{CODEX_INSTRUCTIONS_KEY}={}", toml_basic_string(text)),
        ),
        (BriefingKind::Codex, BriefingWay::FirstPrompt) => vec![text.to_owned()],
        (BriefingKind::Gemini | BriefingKind::Agy, BriefingWay::FirstPrompt) => {
            option_and_text("-i", text.to_owned())
        }
        _ => Vec::new(),
    }
}

/// The words by which a CLI of `kind` names the settings of a start that
/// passes the briefing as start instructions, when it refuses one of them.
/// `opencode` names the file of the run, which only the start knows.
#[must_use]
pub const fn start_setting_names(kind: BriefingKind) -> &'static [&'static str] {
    match kind {
        BriefingKind::Claude => &["append-system-prompt", "system-prompt-snapshot"],
        BriefingKind::Codex => &[CODEX_INSTRUCTIONS_KEY],
        BriefingKind::Pi => &["append-system-prompt"],
        BriefingKind::Gemini | BriefingKind::Opencode | BriefingKind::Agy => &[],
    }
}

/// The arguments that make a continued `claude` session take the start
/// instructions of this start.
#[must_use]
pub fn snapshot_off_arguments() -> Vec<String> {
    vec![
        CLAUDE_SNAPSHOT_OPTION.to_owned(),
        CLAUDE_SNAPSHOT_OFF.to_owned(),
    ]
}

/// Whether the user's arguments already set what a continued `claude`
/// session does with its instructions.
#[must_use]
pub fn passes_snapshot_option(arguments: &[String]) -> bool {
    passes_option(arguments, &[CLAUDE_SNAPSHOT_OPTION])
}

/// The text as a TOML basic string, quotes included. It escapes on its own
/// terms: the quote and the backslash, and every control character but tab
/// as `\uXXXX`, so no text can end the string or start another value.
#[must_use]
pub fn toml_basic_string(text: &str) -> String {
    let mut quoted = String::with_capacity(text.len() + 2);
    quoted.push('"');
    for character in text.chars() {
        match character {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\t' => quoted.push('\t'),
            control if is_toml_control(control) => {
                // Writing into a String cannot fail.
                let _ = write!(quoted, "\\u{:04X}", u32::from(control));
            }
            other => quoted.push(other),
        }
    }
    quoted.push('"');
    quoted
}

/// The characters that a TOML basic string must not hold as themselves.
fn is_toml_control(character: char) -> bool {
    character <= '\u{1f}' || character == '\u{7f}'
}

#[cfg(test)]
#[path = "kind.tests.rs"]
mod tests;
