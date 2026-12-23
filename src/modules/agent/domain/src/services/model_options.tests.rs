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
    #[serde(rename = "hasOnlyModelOptions")]
    has_only_model_options: bool,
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
        assert_eq!(
            has_only_model_options(&case.program, &words),
            case.has_only_model_options,
            "{label}"
        );
    }
}

#[test]
fn an_unknown_program_has_no_model_options() {
    let words = words_of("my-cli", "--model a");
    assert_eq!(read_model_choice("my-cli", &words), ModelChoice::default());
    assert_eq!(without_model_options("my-cli", &words), words);
    assert!(!has_only_model_options("my-cli", &words));
    assert!(has_only_model_options("my-cli", &[]));
}

#[test]
fn the_words_that_stay_keep_their_order_and_the_text_after_the_options() {
    let words = words_of("opencode", "--x --model p/m#high y --model=q -- --model r");
    assert_eq!(
        without_model_options("opencode", &words),
        ["--x", "y", "--", "--model", "r"]
    );
}
