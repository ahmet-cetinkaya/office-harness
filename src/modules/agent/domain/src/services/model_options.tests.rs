// SPDX-License-Identifier: AGPL-3.0-or-later

use serde::Deserialize;

use super::*;
use crate::services::split_command;
use crate::value_objects::AgentCommand;

/// The cases that the reader of the app also has to pass.
const SHARED_CASES: &str = include_str!("model_options.cases.json");

#[derive(Deserialize)]
struct SharedCase {
    program: String,
    arguments: String,
    model: Option<SharedOption>,
    level: Option<SharedOption>,
}

#[derive(Deserialize)]
struct SharedOption {
    value: Option<String>,
    count: usize,
}

impl From<SharedOption> for ChosenOption {
    fn from(option: SharedOption) -> Self {
        Self {
            value: option.value,
            count: option.count,
        }
    }
}

fn words_of(program: &str, arguments: &str) -> Vec<String> {
    let command = AgentCommand::parse(&format!("{program} {arguments}")).expect("command");
    split_command(&command).expect("words").1
}

#[test]
fn every_shared_case_gives_its_model_and_its_level() {
    let cases: Vec<SharedCase> = serde_json::from_str(SHARED_CASES).expect("cases");
    assert!(!cases.is_empty());
    for case in cases {
        let words = words_of(&case.program, &case.arguments);
        let label = format!("{} {}", case.program, case.arguments);
        let expected = ModelChoice {
            model: case.model.map(Into::into),
            level: case.level.map(Into::into),
        };
        assert_eq!(
            read_model_choice(&case.program, &words),
            expected,
            "{label}"
        );
    }
}

#[test]
fn an_unknown_program_has_no_model_options() {
    let words = words_of("my-cli", "--model a");
    assert_eq!(read_model_choice("my-cli", &words), ModelChoice::default());
    assert_eq!(without_model_options("my-cli", &words), words);
    assert!(!has_only_neutral_options("my-cli", &words));
    assert!(has_only_neutral_options("my-cli", &[]));
}

#[test]
fn the_words_that_stay_keep_their_order_and_the_text_after_the_options() {
    let words = words_of("opencode", "--x --model p/m#high y --model=q -- --model r");
    assert_eq!(
        without_model_options("opencode", &words),
        ["--x", "y", "--", "--model", "r"]
    );
}

#[test]
fn a_model_of_the_own_service_and_a_level_are_neutral_in_every_spelling() {
    for (program, arguments) in [
        ("claude", "--model opus"),
        ("claude", "--model=claude-opus-5-6"),
        ("claude", "--model claude-sonnet-5[1m]"),
        ("claude", "--model default --effort high"),
        ("claude", "--effort=high"),
        ("codex", "-m gpt-6.3-astra"),
        ("codex", "-mgpt-5.5"),
        ("codex", "-m=codex-mini"),
        ("codex", "--model gpt-5.5"),
        ("codex", "--model=gpt-5.5"),
        ("codex", "-c model=gpt-5.5"),
        ("codex", "-cmodel=gpt-5.5 -c=model_reasoning_effort=high"),
        ("codex", "--config model_reasoning_effort=\"high\""),
        ("codex", "--config=model_reasoning_effort=high"),
    ] {
        let words = words_of(program, arguments);
        assert!(
            has_only_neutral_options(program, &words),
            "{program} {arguments}"
        );
    }
}

#[test]
fn a_gateway_an_open_option_and_any_other_argument_are_not_neutral() {
    for (program, arguments) in [
        ("claude", "--model my-gateway-model"),
        ("claude", "--model us.anthropic.claude-opus-4-8"),
        ("claude", "--model claude-opus-5-6@20260101"),
        ("claude", "--model gw/claude-opus-5-6"),
        ("claude", "--model opus[2m]"),
        ("claude", "--model opus --model my-gateway-model"),
        ("claude", "--model opus --settings file"),
        ("claude", "--model opus text"),
        ("claude", "--model opus -- --effort high"),
        ("claude", "--model"),
        ("claude", "--model gpt-5.5"),
        ("claude", "--effort high1"),
        ("codex", "-m gw/model"),
        ("codex", "-c model=mine"),
        ("codex", "-c model_provider=gw"),
        ("codex", "-m gpt-5.5 -c model_provider=gw"),
        ("codex", "-m gpt-5.5 -p work"),
        ("codex", "-m gpt-5.5 --oss"),
        ("opencode", "--model p/m"),
    ] {
        let words = words_of(program, arguments);
        assert!(
            !has_only_neutral_options(program, &words),
            "{program} {arguments}"
        );
    }
}
