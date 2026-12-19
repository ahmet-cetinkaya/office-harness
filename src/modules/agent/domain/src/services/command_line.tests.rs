// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn stem_of(text: &str) -> Option<String> {
    command_program_stem(&AgentCommand::parse(text).expect("command"))
}

#[test]
fn the_stem_is_the_lower_cased_file_stem_of_the_first_word() {
    assert_eq!(stem_of("Claude --verbose").as_deref(), Some("claude"));
    assert_eq!(stem_of("/usr/bin/Codex.EXE -x").as_deref(), Some("codex"));
    assert_eq!(program_stem("gemini").as_deref(), Some("gemini"));
}

#[test]
fn a_flags_only_change_keeps_the_stem() {
    assert_eq!(stem_of("claude"), stem_of("claude --model opus"));
}

#[test]
fn a_command_that_cannot_be_split_has_no_stem() {
    assert_eq!(stem_of("claude \"open"), None);
}

fn split(text: &str) -> Result<(String, Vec<String>), AgentError> {
    split_command(&AgentCommand::parse(text).expect("command"))
}

#[test]
fn the_first_word_is_the_program_and_the_rest_are_arguments() {
    let (program, arguments) = split("  claude --model  opus ").expect("split");

    assert_eq!(program, "claude");
    assert_eq!(arguments, ["--model", "opus"]);
}

#[test]
fn double_quotes_hold_white_space_and_an_empty_pair_is_an_argument() {
    let (program, arguments) = split(r#""/opt/my tools/cli" "be brief" "" x"#).expect("split");

    assert_eq!(program, "/opt/my tools/cli");
    assert_eq!(arguments, ["be brief", "", "x"]);
}

#[test]
fn a_backslash_before_a_quote_escapes_it_and_pairs_collapse() {
    let (_, arguments) = split(r#"cli "say \"hi\"" "end\\\\" x"#).expect("split");

    assert_eq!(arguments, [r#"say "hi""#, r"end\\", "x"]);
}

#[test]
fn nothing_is_expanded() {
    let (_, arguments) = split("cli $HOME *.rs ~").expect("split");

    assert_eq!(arguments, ["$HOME", "*.rs", "~"]);
}

#[test]
fn a_quote_that_is_never_closed_is_unreadable() {
    let error = split(r#"cli "unfinished"#).expect_err("open quote");

    assert!(
        matches!(error, AgentError::UnreadableCommand { reason } if reason.contains("never closed"))
    );
}

#[test]
fn an_empty_program_is_unreadable() {
    let error = split(r#""" arg"#).expect_err("empty program");

    assert!(
        matches!(error, AgentError::UnreadableCommand { reason } if reason.contains("program"))
    );
}

fn words(text: &[&str]) -> Vec<String> {
    text.iter().map(|word| (*word).to_owned()).collect()
}

#[test]
fn an_option_is_passed_alone_or_with_its_value_attached() {
    let names = ["--settings", "-s"];

    assert!(passes_option(&words(&["--settings", "x.json"]), &names));
    assert!(passes_option(&words(&["--settings=x.json"]), &names));
    assert!(passes_option(&words(&["--model", "m", "-s"]), &names));
}

#[test]
fn a_longer_option_or_a_value_that_looks_like_one_is_not_the_option() {
    let names = ["--settings"];

    assert!(!passes_option(&words(&["--settings-file", "x"]), &names));
    assert!(!passes_option(&words(&["--settingsx=1"]), &names));
    assert!(!passes_option(&[], &names));
}
