// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use serde_json::json;

use super::*;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_owned).collect()
}

fn configuration_with_model(configuration: Option<&str>, model: &str) -> Option<String> {
    let settings = RunSettings {
        model: Some(model),
        ..RunSettings::default()
    };
    configuration_with(configuration, &settings)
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
        Some(r#"{"permission":{"z":"ask","a":"allow"},"model":"old/one","model":"p/m"}"#)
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
        assert_eq!(configuration_with_model(Some(configuration), "p/m"), None);
    }
    assert!(unreadable().contains(INLINE_CONFIGURATION));
}

#[test]
fn the_instructions_file_comes_after_the_entries_of_the_person_and_beside_the_model() {
    let settings = RunSettings {
        model: Some("p/m"),
        instructions_file: Some("/office/instructions/s.md"),
    };
    for (configuration, entries) in [
        (None, json!(["/office/instructions/s.md"])),
        (
            Some(
                r#"{"instructions":["MINE.md", /* two */ "https://x.test/a.md"],"share":"manual"}"#,
            ),
            json!([
                "MINE.md",
                "https://x.test/a.md",
                "/office/instructions/s.md"
            ]),
        ),
    ] {
        let text = configuration_with(configuration, &settings).expect("configuration");
        let value: Value = serde_json::from_str(&text).expect("json");
        assert_eq!(value["instructions"], entries);
        assert_eq!(value["model"], "p/m");
        assert_eq!(value.get("share").is_some(), configuration.is_some());
    }
}

#[test]
fn a_windows_path_stays_whole_and_instructions_that_are_no_list_are_refused() {
    let path = r#"C:\Users\Ana "A"\instructions\s.md"#;
    let settings = RunSettings {
        instructions_file: Some(path),
        ..RunSettings::default()
    };

    let text = configuration_with(None, &settings).expect("configuration");

    let value: Value = serde_json::from_str(&text).expect("json");
    assert_eq!(value, json!({"instructions": [path]}));
    assert_eq!(
        configuration_with(Some(r#"{"instructions":"MINE.md"}"#), &settings),
        None
    );
}
