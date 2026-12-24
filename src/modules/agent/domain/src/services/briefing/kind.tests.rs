// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn arguments(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_owned()).collect()
}

fn way_of(kind: BriefingKind, words: &[&str]) -> WayChoice {
    choose_way(Some(kind), &arguments(words), false, None)
}

#[test]
fn the_six_kinds_are_known_by_the_stem_of_the_program() {
    assert_eq!(briefing_kind("claude"), Some(BriefingKind::Claude));
    assert_eq!(
        briefing_kind("/usr/bin/Codex.EXE"),
        Some(BriefingKind::Codex)
    );
    assert_eq!(briefing_kind("gemini"), Some(BriefingKind::Gemini));
    assert_eq!(briefing_kind("opencode"), Some(BriefingKind::Opencode));
    assert_eq!(briefing_kind("agy"), Some(BriefingKind::Agy));
    assert_eq!(briefing_kind("/opt/pi"), Some(BriefingKind::Pi));
}

#[test]
fn a_script_or_a_shell_is_not_a_known_kind_and_gets_the_way_none() {
    assert_eq!(briefing_kind("./run.sh"), None);
    assert_eq!(briefing_kind("bash"), None);
    let choice = choose_way(None, &[], false, None);
    assert_eq!(choice.way, BriefingWay::None);
    assert_eq!(
        choice.reason,
        Some("The program is not a CLI that the office knows")
    );
}

#[test]
fn each_kind_takes_its_first_way_when_the_arguments_leave_it_free() {
    let free = &["--model", "x"];
    assert_eq!(
        way_of(BriefingKind::Claude, free).way,
        BriefingWay::StartInstructions
    );
    assert_eq!(
        way_of(BriefingKind::Codex, free).way,
        BriefingWay::StartInstructions
    );
    assert_eq!(
        way_of(BriefingKind::Gemini, free).way,
        BriefingWay::FirstPrompt
    );
    assert_eq!(
        way_of(BriefingKind::Opencode, free).way,
        BriefingWay::StartInstructions
    );
    assert_eq!(
        way_of(BriefingKind::Agy, free).way,
        BriefingWay::FirstPrompt
    );
    assert_eq!(
        way_of(BriefingKind::Pi, free).way,
        BriefingWay::StartInstructions
    );
    assert_eq!(way_of(BriefingKind::Claude, free).reason, None);
}

#[test]
fn a_pi_option_that_is_already_passed_moves_to_typed_with_its_reason() {
    for user in [
        &["--append-system-prompt", "x"][..],
        &["--system-prompt", "x"],
        &["--append-system-prompt=x"],
    ] {
        assert_eq!(
            way_of(BriefingKind::Pi, user),
            WayChoice {
                way: BriefingWay::Typed,
                reason: Some("The agent's command already passes its own start instructions"),
            },
            "{user:?}"
        );
    }
}

#[test]
fn a_claude_option_that_is_already_passed_moves_to_typed_with_its_reason() {
    for option in [
        "--append-system-prompt",
        "--append-system-prompt-file",
        "--system-prompt",
        "--system-prompt-file",
    ] {
        let choice = way_of(BriefingKind::Claude, &[option, "x"]);
        assert_eq!(choice.way, BriefingWay::Typed, "{option}");
        assert!(choice.reason.is_some(), "{option}");
    }
    let attached = way_of(BriefingKind::Claude, &["--system-prompt=be brief"]);
    assert_eq!(attached.way, BriefingWay::Typed);
}

#[test]
fn a_gemini_or_agy_option_that_is_already_passed_moves_to_typed() {
    for kind in [BriefingKind::Gemini, BriefingKind::Agy] {
        for option in ["-i", "--prompt-interactive", "-p", "--prompt"] {
            assert_eq!(
                way_of(kind, &[option, "x"]).way,
                BriefingWay::Typed,
                "{option}"
            );
        }
    }
}

#[test]
fn an_opencode_that_takes_no_instructions_file_gets_the_briefing_typed() {
    const REFUSAL: &str = "a reason of this start";
    let no_arguments: Vec<String> = Vec::new();

    for words in [&[][..], &["--prompt", "x"], &["--model", "x"]] {
        for is_batch_script in [false, true] {
            assert_eq!(
                choose_way(
                    Some(BriefingKind::Opencode),
                    &arguments(words),
                    is_batch_script,
                    Some(REFUSAL),
                ),
                WayChoice {
                    way: BriefingWay::Typed,
                    reason: Some(REFUSAL),
                },
                "{words:?}"
            );
        }
        assert_eq!(
            way_of(BriefingKind::Opencode, words).way,
            BriefingWay::StartInstructions,
            "{words:?}"
        );
    }
    for way in [BriefingWay::FirstPrompt, BriefingWay::Typed] {
        assert_eq!(
            briefing_arguments(BriefingKind::Opencode, way, "text"),
            no_arguments
        );
    }
}

/// A batch file cannot carry the text, but it can carry the name of a file.
#[test]
fn an_opencode_on_the_batch_route_keeps_its_instructions_file() {
    let choice = choose_way(Some(BriefingKind::Opencode), &[], true, None);

    assert_eq!(choice.way, BriefingWay::StartInstructions);
    assert_eq!(choice.reason, None);
}

#[test]
fn codex_moves_from_start_instructions_to_first_prompt_to_typed() {
    for words in [
        &["-c", "developer_instructions=\"x\""][..],
        &["--config", "developer_instructions=x"],
        &["--config=developer_instructions=x"],
        &["-c=developer_instructions=x"],
        &["-cdeveloper_instructions=x"],
        &["-c", " developer_instructions =x"],
    ] {
        let choice = way_of(BriefingKind::Codex, words);
        assert_eq!(choice.way, BriefingWay::FirstPrompt, "{words:?}");
        assert!(choice.reason.is_some(), "{words:?}");
    }
    let both = way_of(
        BriefingKind::Codex,
        &["-c", "developer_instructions=x", "fix the build"],
    );
    assert_eq!(both.way, BriefingWay::Typed);
    assert_eq!(
        both.reason,
        Some("The agent's command already passes its own start instructions")
    );
}

#[test]
fn a_codex_config_for_another_key_leaves_start_instructions_free() {
    let choice = way_of(
        BriefingKind::Codex,
        &["-c", "model=\"o3\"", "--config", "x=y"],
    );
    assert_eq!(choice.way, BriefingWay::StartInstructions);
}

#[test]
fn a_codex_positional_prompt_alone_still_leaves_start_instructions_free() {
    assert_eq!(
        way_of(BriefingKind::Codex, &["fix the build"]).way,
        BriefingWay::StartInstructions
    );
}

#[test]
fn the_batch_route_gives_typed_for_every_kind_that_takes_the_text_as_an_argument() {
    for kind in [
        BriefingKind::Claude,
        BriefingKind::Codex,
        BriefingKind::Gemini,
        BriefingKind::Agy,
        BriefingKind::Pi,
    ] {
        let choice = choose_way(Some(kind), &[], true, None);
        assert_eq!(choice.way, BriefingWay::Typed);
        assert_eq!(
            choice.reason,
            Some("The CLI starts through a batch file on this machine")
        );
    }
}

#[test]
fn a_way_has_one_stable_word_for_the_table() {
    assert_eq!(
        BriefingWay::StartInstructions.as_str(),
        "start_instructions"
    );
    assert_eq!(BriefingWay::FirstPrompt.as_str(), "first_prompt");
    assert_eq!(BriefingWay::Typed.as_str(), "typed");
    assert_eq!(BriefingWay::None.as_str(), "none");
}

fn parsed_value(text: &str) -> String {
    let document = format!("developer_instructions = {}", toml_basic_string(text));
    let table: toml::Table = document.parse().expect("one TOML string");
    assert_eq!(table.len(), 1, "no other key: {text:?}");
    table["developer_instructions"]
        .as_str()
        .expect("a string")
        .to_owned()
}

#[test]
fn the_escaped_text_parses_as_the_same_one_string() {
    for text in [
        "plain",
        r#"a "quoted" word"#,
        r#"""" triple """"#,
        "''' triple '''",
        r"back\slash and \n and A",
        "\n[x]\nmodel=\"y\"",
        "tab\there",
        "line\r\nbreak \u{7f} \u{0} \u{1b}[31m",
        "ünï ✓ 日本語 \u{202e}",
    ] {
        assert_eq!(parsed_value(text), text);
    }
}

#[test]
fn the_escaper_writes_controls_as_codes_and_keeps_the_text_on_one_line() {
    let escaped = toml_basic_string("a\nb\u{7f}c\td");
    assert_eq!(escaped, "\"a\\u000Ab\\u007Fc\td\"");
}

#[test]
fn a_way_reads_back_from_its_stored_word() {
    for way in [
        BriefingWay::StartInstructions,
        BriefingWay::FirstPrompt,
        BriefingWay::Typed,
        BriefingWay::None,
    ] {
        assert_eq!(BriefingWay::parse(way.as_str()), Some(way));
    }
    assert_eq!(BriefingWay::parse("shouted"), None);
}

#[test]
fn each_way_of_each_kind_passes_one_argument_that_holds_the_whole_text() {
    let text = "You are Ana.\nUse the office channel.";
    let cases = [
        (
            BriefingKind::Claude,
            BriefingWay::StartInstructions,
            vec!["--append-system-prompt", text],
        ),
        (
            BriefingKind::Pi,
            BriefingWay::StartInstructions,
            vec!["--append-system-prompt", text],
        ),
        (BriefingKind::Codex, BriefingWay::FirstPrompt, vec![text]),
        (
            BriefingKind::Gemini,
            BriefingWay::FirstPrompt,
            vec!["-i", text],
        ),
        (
            BriefingKind::Agy,
            BriefingWay::FirstPrompt,
            vec!["-i", text],
        ),
    ];
    for (kind, way, expected) in cases {
        assert_eq!(briefing_arguments(kind, way, text), expected, "{kind:?}");
    }
}

#[test]
fn codex_gets_its_start_instructions_as_one_escaped_toml_setting() {
    let arguments = briefing_arguments(
        BriefingKind::Codex,
        BriefingWay::StartInstructions,
        "Say \"hi\"\nnow",
    );

    assert_eq!(
        arguments,
        vec![
            "-c".to_owned(),
            "developer_instructions=\"Say \\\"hi\\\"\\u000Anow\"".to_owned()
        ]
    );
}

#[test]
fn the_typed_way_the_none_way_and_a_way_the_kind_lacks_pass_no_argument() {
    let none: Vec<String> = Vec::new();
    for way in [BriefingWay::Typed, BriefingWay::None] {
        assert_eq!(briefing_arguments(BriefingKind::Claude, way, "text"), none);
    }
    assert_eq!(
        briefing_arguments(BriefingKind::Gemini, BriefingWay::StartInstructions, "text"),
        none
    );
    assert_eq!(
        briefing_arguments(BriefingKind::Claude, BriefingWay::FirstPrompt, "text"),
        none
    );
}
