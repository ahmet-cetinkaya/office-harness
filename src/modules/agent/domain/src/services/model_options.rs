// SPDX-License-Identifier: AGPL-3.0-or-later

//! Reads the options that choose the model and the thinking level in the
//! arguments of a known CLI (0103/FR-003). The form of the app has the same
//! reader in `model-options.ts`; `model_options.cases.json` tests both.

use std::ops::Range;

const END_OF_OPTIONS: &str = "--";
const SHORT_OPTION_LENGTH: usize = 2;
const CODEX_CONFIG_OPTIONS: [&str; 2] = ["-c", "--config"];
const CODEX_MODEL_KEY: &str = "model";
const CODEX_LEVEL_KEY: &str = "model_reasoning_effort";
const CLAUDE_LONG_CONTEXT_MARK: &str = "[1m]";
const CLAUDE_MODEL_ALIASES: [&str; 7] = [
    "default", "best", "fable", "opus", "sonnet", "haiku", "opusplan",
];
const PI_LEVELS: [&str; 7] = ["off", "minimal", "low", "medium", "high", "xhigh", "max"];

/// The value of the option that counts, and how many options of its kind the
/// arguments hold. No value means that the option is there without one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChosenOption {
    pub value: Option<String>,
    pub count: usize,
}

/// What the arguments of a CLI choose. `None` leaves the choice to the CLI.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModelChoice {
    pub model: Option<ChosenOption>,
    pub level: Option<ChosenOption>,
}

/// The spellings of one CLI (the option table of 0103).
struct OptionRules {
    model_options: &'static [&'static str],
    level_options: &'static [&'static str],
    /// `-c key=value` can set the model and the level too.
    has_config_values: bool,
    level_in_name: Option<LevelInName>,
}

/// A level that is the last part of the model name.
struct LevelInName {
    separator: char,
    /// The words that are a level, or none when any word is one.
    known_levels: Option<&'static [&'static str]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OptionKind {
    Model,
    Level,
}

/// How strongly the CLI takes an option: a dedicated option wins over
/// another way to set the same, in any order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Rank {
    Other,
    Dedicated,
}

struct FoundOption {
    kind: OptionKind,
    rank: Rank,
    words: Range<usize>,
    value: Option<String>,
}

fn rules_of(program_stem: &str) -> Option<OptionRules> {
    let effort = OptionRules {
        model_options: &["--model"],
        level_options: &["--effort"],
        has_config_values: false,
        level_in_name: None,
    };
    match program_stem {
        "claude" | "agy" => Some(effort),
        "codex" => Some(OptionRules {
            model_options: &["-m", "--model"],
            level_options: &[],
            has_config_values: true,
            ..effort
        }),
        "opencode" => Some(OptionRules {
            level_options: &[],
            level_in_name: Some(LevelInName {
                separator: '#',
                known_levels: None,
            }),
            ..effort
        }),
        "pi" => Some(OptionRules {
            level_options: &["--thinking"],
            level_in_name: Some(LevelInName {
                separator: ':',
                known_levels: Some(&PI_LEVELS),
            }),
            ..effort
        }),
        _ => None,
    }
}

/// The model and the level that `arguments` choose for the CLI that
/// `program_stem` names. An unknown CLI chooses nothing.
#[must_use]
pub fn read_model_choice(program_stem: &str, arguments: &[String]) -> ModelChoice {
    let Some(rules) = rules_of(program_stem) else {
        return ModelChoice::default();
    };
    let found = find_options(&rules, arguments);
    let mut model = chosen(&found, OptionKind::Model);
    let mut level = chosen(&found, OptionKind::Level);
    if let (Some(in_name), Some(model)) = (&rules.level_in_name, &mut model)
        && let Some((name, name_level)) = model
            .value
            .as_deref()
            .and_then(|value| in_name.split(value))
    {
        let name_level = non_empty(name_level);
        let count = 1 + level.as_ref().map_or(0, |option| option.count);
        level = Some(ChosenOption {
            value: level.map_or(name_level, |option| option.value),
            count,
        });
        model.value = non_empty(name);
    }
    ModelChoice { model, level }
}

/// `arguments` without the options that choose the model or the level.
#[must_use]
pub fn without_model_options(program_stem: &str, arguments: &[String]) -> Vec<String> {
    let found = known_options(program_stem, arguments);
    arguments
        .iter()
        .enumerate()
        .filter(|(index, _)| !found.iter().any(|option| option.words.contains(index)))
        .map(|(_, word)| word.clone())
        .collect()
}

/// Whether every argument belongs to an option that chooses a model of the
/// program's own service, or a level, so the arguments do not change the
/// sign-in (0019/FR-010). Another model name can belong to a gateway, which
/// the status command does not know. True without arguments.
#[must_use]
pub fn has_only_neutral_options(program_stem: &str, arguments: &[String]) -> bool {
    let found = known_options(program_stem, arguments);
    let covered: usize = found.iter().map(|option| option.words.len()).sum();
    covered == arguments.len()
        && found
            .iter()
            .all(|option| is_neutral_option(program_stem, option))
}

fn is_neutral_option(program_stem: &str, option: &FoundOption) -> bool {
    option
        .value
        .as_deref()
        .is_some_and(|value| match option.kind {
            OptionKind::Model => is_own_model_name(program_stem, value),
            OptionKind::Level => value.chars().all(|letter| letter.is_ascii_alphabetic()),
        })
}

/// Whether `name` is a model of the program's own service (0103 Terms). A
/// program without a status command has no such names here.
fn is_own_model_name(program_stem: &str, name: &str) -> bool {
    let (name, is_known) = match program_stem {
        "claude" => {
            let name = name.strip_suffix(CLAUDE_LONG_CONTEXT_MARK).unwrap_or(name);
            let is_known = CLAUDE_MODEL_ALIASES.contains(&name) || name.starts_with("claude-");
            (name, is_known)
        }
        "codex" => (name, name.starts_with("gpt-") || name.starts_with("codex-")),
        _ => return false,
    };
    is_known
        && name
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || matches!(letter, '-' | '.'))
}

fn known_options(program_stem: &str, arguments: &[String]) -> Vec<FoundOption> {
    rules_of(program_stem).map_or_else(Vec::new, |rules| find_options(&rules, arguments))
}

/// The last option of the highest rank.
fn chosen(found: &[FoundOption], kind: OptionKind) -> Option<ChosenOption> {
    let of_kind = || found.iter().filter(|option| option.kind == kind);
    let counts = of_kind().max_by_key(|option| option.rank)?;
    Some(ChosenOption {
        value: counts.value.clone(),
        count: of_kind().count(),
    })
}

fn find_options(rules: &OptionRules, arguments: &[String]) -> Vec<FoundOption> {
    let mut found = Vec::new();
    let mut index = 0;
    while let Some(word) = arguments.get(index) {
        if word == END_OF_OPTIONS {
            break;
        }
        if let Some(option) = dedicated_option(rules, arguments, index) {
            index = option.words.end;
            found.push(option);
        } else if let Some((assignment, words)) = config_value(rules, arguments, index) {
            index = words.end;
            found.extend(config_option(assignment, words));
        } else {
            index += 1;
        }
    }
    found
}

fn dedicated_option(
    rules: &OptionRules,
    arguments: &[String],
    index: usize,
) -> Option<FoundOption> {
    let word = &arguments[index];
    let options = [
        (OptionKind::Model, rules.model_options),
        (OptionKind::Level, rules.level_options),
    ];
    options.into_iter().find_map(|(kind, names)| {
        let (value, words) = names
            .iter()
            .find_map(|name| option_value(name, word, arguments, index))?;
        Some(FoundOption {
            kind,
            rank: Rank::Dedicated,
            words,
            value: non_empty(value),
        })
    })
}

/// The value of the option `name` at `index` and the words it takes. The next
/// word is no value when it starts another option.
fn option_value<'a>(
    name: &str,
    word: &'a str,
    arguments: &'a [String],
    index: usize,
) -> Option<(&'a str, Range<usize>)> {
    if word != name {
        return Some((attached_value(name, word)?, index..index + 1));
    }
    Some(
        match arguments
            .get(index + 1)
            .filter(|next| !next.starts_with('-'))
        {
            Some(next) => (next, index..index + 2),
            None => ("", index..index + 1),
        },
    )
}

/// The value written in the same word: `--name=value`, and for a short option
/// `-xvalue` too.
fn attached_value<'a>(name: &str, word: &'a str) -> Option<&'a str> {
    let rest = word.strip_prefix(name)?;
    match rest.strip_prefix('=') {
        Some(value) => Some(value),
        None => (name.len() == SHORT_OPTION_LENGTH).then_some(rest),
    }
}

/// The `key=value` of a configuration option at `index` and its words.
fn config_value<'a>(
    rules: &OptionRules,
    arguments: &'a [String],
    index: usize,
) -> Option<(&'a str, Range<usize>)> {
    if !rules.has_config_values {
        return None;
    }
    let word = &arguments[index];
    CODEX_CONFIG_OPTIONS.iter().find_map(|name| {
        if word == name {
            let assignment = arguments.get(index + 1)?;
            return Some((assignment.as_str(), index..index + 2));
        }
        Some((attached_value(name, word)?, index..index + 1))
    })
}

fn config_option(assignment: &str, words: Range<usize>) -> Option<FoundOption> {
    let (key, value) = assignment.split_once('=')?;
    let kind = match key.trim() {
        CODEX_MODEL_KEY => OptionKind::Model,
        CODEX_LEVEL_KEY => OptionKind::Level,
        _ => return None,
    };
    Some(FoundOption {
        kind,
        rank: Rank::Other,
        words,
        value: non_empty(without_quotes(value.trim())),
    })
}

/// The text inside a pair of double or single quotation marks.
fn without_quotes(value: &str) -> &str {
    ['"', '\'']
        .into_iter()
        .find_map(|quote| value.strip_prefix(quote)?.strip_suffix(quote))
        .unwrap_or(value)
}

fn non_empty(value: &str) -> Option<String> {
    (!value.is_empty()).then(|| value.to_owned())
}

impl LevelInName {
    /// The name and the level of a model value, or `None` when the value
    /// holds no level.
    fn split<'a>(&self, value: &'a str) -> Option<(&'a str, &'a str)> {
        value.rsplit_once(self.separator).filter(|(_, level)| {
            self.known_levels
                .is_none_or(|known_levels| known_levels.contains(level))
        })
    }
}

#[cfg(test)]
#[path = "model_options.tests.rs"]
mod tests;
