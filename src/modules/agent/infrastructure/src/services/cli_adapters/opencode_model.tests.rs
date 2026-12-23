// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use serde_json::json;

use super::*;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_owned).collect()
}

fn configured(configuration: &str) -> Value {
    let text = configuration_with_model(Some(configuration), "p/m#high").expect("configuration");
    serde_json::from_str(&text).expect("json")
}

#[test]
fn the_model_leaves_the_arguments_with_its_level() {
    for (typed, model, kept) in [
        ("--model p/m#high --x", Some("p/m#high"), "--x"),
        ("--x --model=p/m ./folder", Some("p/m"), "--x ./folder"),
        ("--model a --model b#low", Some("b#low"), ""),
        ("--model p/m#", Some("p/m"), ""),
        ("--model #high --x", None, "--x"),
        ("--model --x", None, "--x"),
        ("--session run --model p/m", Some("p/m"), "--session run"),
        ("--x", None, "--x"),
    ] {
        let run = ModelRun::of(&words(typed));

        assert_eq!(run.model.as_deref(), model, "{typed}");
        assert_eq!(run.arguments, words(kept), "{typed}");
    }
}

#[test]
fn a_subcommand_keeps_its_arguments_as_typed() {
    for typed in [
        "run --model p/m hi",
        "--model p/m run hi",
        "mini --model p/m",
    ] {
        let run = ModelRun::of(&words(typed));

        assert_eq!(run.model, None, "{typed}");
        assert_eq!(run.arguments, words(typed), "{typed}");
        assert!(!needs_own_server(&words(typed), &[]), "{typed}");
    }
}

#[test]
fn the_office_adds_an_own_server_only_for_a_model_and_never_a_second_time() {
    for (typed, flags, adds, is_own) in [
        ("--model p/m", "", true, true),
        ("--model p/m --standalone", "", false, true),
        ("--model p/m", "--standalone", false, true),
        ("--model p/m --server http://x", "", false, false),
        ("--model p/m", "--server=http://x", false, false),
        ("--x", "", false, false),
        ("--x", "--standalone", false, true),
        ("--model #high", "", false, false),
    ] {
        let label = format!("{typed} | {flags}");
        let (typed, flags) = (words(typed), words(flags));

        assert_eq!(needs_own_server(&typed, &flags), adds, "{label}");
        assert_eq!(runs_own_server(&typed, &flags), is_own, "{label}");
    }
}

#[test]
fn without_a_configuration_only_the_model_is_set() {
    for configuration in [
        None,
        Some(""),
        Some(" \n"),
        Some("{}"),
        Some("{ /* none */ }"),
    ] {
        let text = configuration_with_model(configuration, "p/m").expect("configuration");
        let value: Value = serde_json::from_str(&text).expect("json");
        assert_eq!(value, json!({"model": "p/m"}), "{configuration:?}");
    }
}

#[test]
fn every_other_part_of_a_configuration_stays_in_its_order() {
    let text = configuration_with_model(
        Some(r#"{"permission":{"z":"ask","a":"allow"},"model":"old/one"}"#),
        "p/m",
    );

    assert_eq!(
        text.as_deref(),
        Ok(r#"{"permission":{"z":"ask","a":"allow"},"model":"old/one","model":"p/m"}"#)
    );
}

#[test]
fn comments_and_trailing_commas_are_read_as_opencode_reads_them() {
    assert_eq!(
        configured(
            "{ // a comment, with a comma\n \"share\": \"a // b, } \\\" /* c */\", /* two\n lines */\n \"list\": [1, 2, /* end */ ], }\n// last"
        ),
        json!({"share": "a // b, } \" /* c */", "list": [1, 2], "model": "p/m#high"})
    );
}

#[test]
fn a_value_that_is_no_object_is_refused_by_the_name_of_the_variable_only() {
    for configuration in [
        "secret-value",
        "[\"secret-value\"]",
        "\"secret-value\"",
        "{\"a\": \"secret-value}",
        "{\"a\": \"secret-value\",,}",
        "{,}",
        "{} /* secret-value",
    ] {
        let reason = configuration_with_model(Some(configuration), "p/m").expect_err("refused");
        assert!(reason.contains(INLINE_CONFIGURATION), "{reason}");
        assert!(!reason.contains("secret-value"), "{reason}");
    }
}
