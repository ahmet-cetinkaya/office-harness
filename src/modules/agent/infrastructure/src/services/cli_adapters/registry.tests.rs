// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_application::common::models::{
    CliVersion, SessionCommand, SessionNaming, SessionPlan, StatusHookStyle,
};

use super::*;

fn registry() -> CliAdapterRegistry {
    CliAdapterRegistry::new(AttributionTiming::default())
}

fn new_session_arguments(program: &str, prompt: Option<&str>) -> Vec<String> {
    let flags = ["--flag".to_owned()];
    let plan = SessionPlan {
        fixed_arguments: &[],
        flags: &flags,
        startup_prompt: prompt,
        proposed_cli_session_id: "id-1",
        session_name: None,
        briefing_arguments: &[],
    };
    registry().for_program(program).new_session(&plan).arguments
}

fn continue_arguments(program: &str) -> Option<Vec<String>> {
    let plan = SessionPlan {
        fixed_arguments: &[],
        flags: &[],
        startup_prompt: Some("ignored"),
        proposed_cli_session_id: "id-2",
        session_name: None,
        briefing_arguments: &[],
    };
    registry()
        .for_program(program)
        .continue_session(&plan, "cli-9")
        .map(|command| command.arguments)
}

#[test]
fn each_adapter_builds_its_documented_new_session_command_line() {
    assert_eq!(
        new_session_arguments("claude", Some("say hi")),
        ["--flag", "--session-id", "id-1"]
    );
    assert_eq!(new_session_arguments("codex", Some("say hi")), ["--flag"]);
    assert_eq!(new_session_arguments("agy", Some("say hi")), ["--flag"]);
    assert_eq!(
        new_session_arguments("gemini", Some("say hi")),
        ["--flag", "--session-id", "id-1"]
    );
    let opencode = new_session_arguments("opencode", Some("say hi"));
    assert_eq!(opencode[..2], ["--flag", "--session"]);
    assert!(opencode[2].starts_with("ses_"), "{opencode:?}");
    assert_eq!(
        new_session_arguments("some-tool", Some("say hi")),
        ["--flag"]
    );
}

#[test]
fn opencode_starts_and_records_a_session_id_in_its_own_ses_shape() {
    // A plain UUID stops it with "Expected a string starting with \"ses\"", and
    // an id whose counter is not near the present time makes the free tier
    // answer "Free usage limit reached" (2.2.5).
    let plan = SessionPlan {
        fixed_arguments: &[],
        flags: &[],
        startup_prompt: None,
        proposed_cli_session_id: "c54938eb-c04e-4ff7-bd9c-06f1c9375f91",
        session_name: None,
        briefing_arguments: &[],
    };

    let command = registry().for_program("opencode").new_session(&plan);

    let recorded = command
        .cli_session_id
        .as_deref()
        .expect("an id is recorded");
    assert_eq!(command.arguments, ["--session", recorded, "--standalone"]);
    assert_eq!(recorded.len(), 4 + 26);
    assert!(recorded.starts_with("ses_"));
    assert!(recorded.ends_with("938ebc04e4ff7b"), "{recorded}");
}

#[test]
fn every_adapter_types_the_prompt_in() {
    for program in ["agy", "claude", "codex", "gemini", "opencode", "some-tool"] {
        let plan = SessionPlan {
            fixed_arguments: &[],
            flags: &[],
            startup_prompt: Some("say hi"),
            proposed_cli_session_id: "id-1",
            session_name: None,
            briefing_arguments: &[],
        };

        let command = registry().for_program(program).new_session(&plan);

        assert_eq!(command.typed_input.as_deref(), Some("say hi"), "{program}");
    }
}

#[test]
fn each_adapter_builds_its_documented_continue_command_line() {
    assert_eq!(
        continue_arguments("claude"),
        Some(vec!["--resume".into(), "cli-9".into()])
    );
    assert_eq!(
        continue_arguments("codex"),
        Some(vec!["resume".into(), "cli-9".into()])
    );
    assert_eq!(
        continue_arguments("gemini"),
        Some(vec!["--resume".into(), "cli-9".into()])
    );
    assert_eq!(
        continue_arguments("opencode"),
        Some(vec![
            "--session".into(),
            "cli-9".into(),
            "--standalone".into()
        ])
    );
    assert_eq!(
        continue_arguments("agy"),
        Some(vec!["--conversation".into(), "cli-9".into()])
    );
}

#[test]
fn the_generic_adapter_cannot_continue_and_types_the_prompt() {
    let generic = registry().for_program("some-tool");
    let plan = SessionPlan {
        fixed_arguments: &[],
        flags: &[],
        startup_prompt: Some("say hi"),
        proposed_cli_session_id: "id-1",
        session_name: None,
        briefing_arguments: &[],
    };

    assert!(!generic.supports_continue());
    assert_eq!(continue_arguments("some-tool"), None);
    assert_eq!(
        generic.new_session(&plan).typed_input.as_deref(),
        Some("say hi")
    );
}

#[test]
fn the_adapter_follows_the_program_name_without_folder_extension_or_case() {
    for program in ["/usr/bin/claude", "Claude.CMD", "claude.exe"] {
        assert!(
            new_session_arguments(program, None).contains(&"--session-id".to_owned()),
            "{program}"
        );
    }
    assert_eq!(new_session_arguments("claude-wrapper", None), ["--flag"]);
}

#[test]
fn claude_and_codex_have_a_status_command_and_gemini_only_screen_words() {
    let claude = registry().for_program("claude").sign_in();
    let status = claude.status.expect("claude status");
    assert_eq!(status.arguments, ["auth", "status", "--text"]);
    assert_eq!(status.not_signed_in_words, ["not logged in"]);
    assert_eq!(claude.cli, "claude");

    let codex = registry().for_program("/usr/bin/codex").sign_in();
    assert_eq!(
        codex.status.expect("codex status").arguments,
        ["login", "status"]
    );
    assert_eq!(
        codex.screen_words,
        ["sign in with chatgpt", "provide your own api key"]
    );

    let gemini = registry().for_program("gemini").sign_in();
    assert_eq!(gemini.status, None);
    assert!(
        gemini
            .screen_words
            .contains(&"how would you like to authenticate")
    );

    let agy = registry().for_program("/usr/local/bin/agy").sign_in();
    assert_eq!(agy.cli, "agy");
    assert_eq!(agy.status, None);
    assert_eq!(
        agy.screen_words,
        ["you are currently not signed in", "select login method"]
    );

    for program in ["opencode", "bash"] {
        assert_eq!(
            registry().for_program(program).sign_in(),
            agent_application::common::models::SignIn::default()
        );
    }
}

#[test]
fn every_word_is_lower_case_so_a_case_free_match_finds_it() {
    for program in ["agy", "claude", "codex", "gemini"] {
        let sign_in = registry().for_program(program).sign_in();
        let status_words = sign_in
            .status
            .map_or(&[][..], |status| status.not_signed_in_words);
        for word in sign_in.screen_words.iter().chain(status_words) {
            assert_eq!(*word, word.to_lowercase(), "{program}: {word}");
        }
    }
}

/// The plan of a task run: no startup prompt, which the submit types, and
/// the session name (0052 D7).
fn task_run_command(program: &str, session_name: &str) -> SessionCommand {
    let plan = SessionPlan {
        fixed_arguments: &[],
        flags: &[],
        startup_prompt: None,
        proposed_cli_session_id: "id-3",
        session_name: Some(session_name),
        briefing_arguments: &[],
    };
    registry().for_program(program).new_session(&plan)
}

#[test]
fn a_task_run_of_claude_passes_each_name_as_one_argument_and_types_nothing() {
    for name in [
        "web fix login T-1",
        "web a/b \"quoted\" 'single' T-2",
        "web --resume other T-3",
        "web ; rm -rf ~ $(touch x) T-4",
        "-x --resume other T-5",
    ] {
        let command = task_run_command("claude", name);

        assert_eq!(
            command.arguments,
            ["--session-id", "id-3", "--name", name],
            "{name}"
        );
        assert_eq!(command.typed_input, None);
    }
}

#[test]
fn a_task_run_of_a_cli_without_a_name_option_has_its_new_session_line_and_types_nothing() {
    for (program, expected) in [
        ("agy", vec![]),
        ("codex", vec![]),
        ("gemini", vec!["--session-id", "id-3"]),
        ("some-tool", vec![]),
    ] {
        let command = task_run_command(program, "web fix login T-1");

        assert_eq!(command.arguments, expected, "{program}");
        assert_eq!(command.typed_input, None, "{program}");
    }
    let opencode = task_run_command("opencode", "web fix login T-1");
    assert_eq!(opencode.arguments.len(), 3, "{:?}", opencode.arguments);
    assert_eq!(opencode.arguments[0], "--session");
    assert!(opencode.arguments[1].starts_with("ses_"));
    assert_eq!(opencode.typed_input, None);
}

#[test]
fn each_adapter_says_how_its_cli_shows_the_session_name() {
    let naming = |program: &str| registry().for_program(program).session_naming();

    assert_eq!(
        naming("claude"),
        SessionNaming::StartOption { max_chars: 200 }
    );
    assert_eq!(naming("opencode"), SessionNaming::ServerTitle);
    for program in ["agy", "codex", "gemini", "some-tool"] {
        assert_eq!(naming(program), SessionNaming::OfficeOnly, "{program}");
    }
}

fn is_the_pi_adapter(program: &str) -> bool {
    registry().for_program(program).minimum_version() == Some(CliVersion::new(1, 6, 1))
}

#[test]
fn only_the_program_pi_gets_the_pi_adapter_whatever_its_folder_extension_or_case() {
    for program in ["pi", "PI.cmd", "/usr/bin/pi", "pi.exe", "/usr/bin/PI"] {
        assert!(is_the_pi_adapter(program), "{program}");
    }
    for program in ["pip", "pi-agent", "npx", "python", "api"] {
        assert!(!is_the_pi_adapter(program), "{program}");
        assert!(
            registry().for_program(program).minimum_version().is_none(),
            "{program}"
        );
    }
}

#[test]
fn the_pi_adapter_asks_for_the_version_check_the_status_channel_and_the_presence_check() {
    let pi = registry().for_program("pi");

    assert!(pi.supports_continue());
    assert!(pi.reports_program_status());
    assert!(pi.checks_presence_before_continue());
    assert_eq!(pi.status_hook_style(), StatusHookStyle::None);
    assert_eq!(
        pi.session_naming(),
        SessionNaming::StartOptionChecked { max_chars: 100 }
    );
}

#[test]
fn the_other_adapters_ask_for_none_of_the_new_checks() {
    for program in ["claude", "codex", "gemini", "opencode", "some-tool"] {
        let adapter = registry().for_program(program);

        assert!(adapter.minimum_version().is_none(), "{program}");
        assert!(!adapter.reports_program_status(), "{program}");
        assert!(!adapter.checks_presence_before_continue(), "{program}");
    }
}

#[test]
fn only_claude_and_codex_take_status_hooks() {
    let styles = [
        ("claude", StatusHookStyle::SettingsFile),
        ("codex", StatusHookStyle::RunOptions),
        ("gemini", StatusHookStyle::None),
        ("opencode", StatusHookStyle::None),
        ("agy", StatusHookStyle::None),
        ("pi", StatusHookStyle::None),
        ("my-script", StatusHookStyle::None),
    ];
    for (program, style) in styles {
        assert_eq!(
            registry().for_program(program).status_hook_style(),
            style,
            "{program}"
        );
    }
}

/// `opencode` has no such option; its model goes into the environment of the
/// run (`opencode_model.rs`).
#[test]
fn a_new_and_a_continued_session_get_the_model_and_the_level_of_the_command() {
    for (program, options) in [
        ("claude", ["--model", "m", "--effort", "high"]),
        ("codex", ["-m", "m", "-c", "model_reasoning_effort=high"]),
        ("agy", ["--model", "m", "--effort", "high"]),
        ("pi", ["--model", "p/m", "--thinking", "high"]),
    ] {
        let fixed_arguments = options.map(str::to_owned);
        let plan = SessionPlan {
            fixed_arguments: &fixed_arguments,
            flags: &[],
            startup_prompt: None,
            proposed_cli_session_id: "id-1",
            session_name: None,
            briefing_arguments: &[],
        };
        let adapter = registry().for_program(program);

        let new = adapter.new_session(&plan).arguments;
        let continued = adapter
            .continue_session(&plan, "cli-9")
            .expect("continues")
            .arguments;

        for arguments in [new, continued] {
            assert!(
                arguments
                    .windows(options.len())
                    .any(|words| words == options),
                "{program}: {arguments:?}"
            );
        }
    }
}
