// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn words(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| (*text).to_owned()).collect()
}

fn refusal(fixed: &[&str], flags: &[&str]) -> Option<String> {
    CodexAdapter::new(AttributionTiming::default())
        .status_options_refusal(&words(fixed), &words(flags))
}

#[test]
fn codex_takes_the_status_hooks_as_run_options() {
    let adapter = CodexAdapter::new(AttributionTiming::default());

    assert_eq!(adapter.status_hook_style(), StatusHookStyle::RunOptions);
}

#[test]
fn every_way_to_set_a_hook_option_is_refused_in_both_forms() {
    let own_hook_commands: [&[&str]; 12] = [
        &["-c", "hooks.Stop=[]"],
        &["--config=hooks={}"],
        &["--config", "hooks={}"],
        &["-chooks.x=1"],
        &["-c=hooks.x=1"],
        &["-c", "features.hooks=false"],
        &["-c", "features={hooks=true}"],
        &["--enable", "hooks"],
        &["--enable=hooks"],
        &["--disable", "hooks"],
        &["--disable=hooks"],
        &["--dangerously-bypass-hook-trust"],
    ];
    for command in own_hook_commands {
        assert_eq!(
            refusal(command, &[]),
            Some(OWN_HOOK_OPTIONS_REASON.to_owned()),
            "fixed {command:?}"
        );
        assert_eq!(
            refusal(&[], command),
            Some(OWN_HOOK_OPTIONS_REASON.to_owned()),
            "flags {command:?}"
        );
    }
}

#[test]
fn a_hook_option_after_a_subcommand_or_a_prompt_is_still_refused() {
    assert_eq!(
        refusal(&["resume", "id-1", "-c", "hooks.x=1"], &[]),
        Some(OWN_HOOK_OPTIONS_REASON.to_owned())
    );
    assert_eq!(
        refusal(&["fix the bug", "--enable", "hooks"], &[]),
        Some(OWN_HOOK_OPTIONS_REASON.to_owned())
    );
}

#[test]
fn the_value_of_the_cloud_environment_option_is_no_subcommand() {
    assert_eq!(refusal(&["--env", "exec"], &[]), None);
    assert_eq!(refusal(&["--env=exec", "fix the bug"], &[]), None);
}

#[test]
fn a_mode_without_the_interactive_screen_is_refused() {
    for subcommand in NON_INTERACTIVE_SUBCOMMANDS {
        assert_eq!(
            refusal(&[subcommand], &[]),
            Some(NO_INTERACTIVE_SCREEN_REASON.to_owned()),
            "{subcommand}"
        );
        assert_eq!(
            refusal(&["-m", "o3", subcommand], &[]),
            Some(NO_INTERACTIVE_SCREEN_REASON.to_owned())
        );
    }
    for command in [
        &["--remote", "ws://host"][..],
        &["--remote=ws://host"],
        &["--remote-auth-token-env", "TOKEN"],
        &["--remote-auth-token-env=TOKEN"],
        &["--cloud"],
        &["--env", "exec", "--cloud"],
    ] {
        assert_eq!(
            refusal(command, &[]),
            Some(NO_INTERACTIVE_SCREEN_REASON.to_owned()),
            "{command:?}"
        );
    }
}

#[test]
fn the_interactive_forms_and_prompts_give_no_refusal() {
    let accepted: [(&[&str], &[&str]); 9] = [
        (&[], &[]),
        (&["resume", "id-1"], &[]),
        (&["fork", "id-1"], &[]),
        (&["fix the bug"], &[]),
        (&["-m", "o3", "exec-like-prompt"], &[]),
        (&["-c", "model=\"o3\""], &[]),
        (&["-i", "a.png", "b.png", "exec"], &[]),
        (&["-c", "notify=[\"hooks\"]"], &[]),
        (
            &["--model", "o3"],
            &["--add-dir", "../other", "--sandbox=read-only"],
        ),
    ];
    for (fixed, flags) in accepted {
        assert_eq!(refusal(fixed, flags), None, "{fixed:?} {flags:?}");
    }
}

#[test]
fn a_subcommand_word_that_is_an_option_value_or_a_later_word_is_no_subcommand() {
    assert_eq!(refusal(&["--profile", "exec"], &[]), None);
    assert_eq!(refusal(&["-pexec"], &[]), None);
    assert_eq!(refusal(&["fix the bug", "exec"], &[]), None);
    assert_eq!(refusal(&["resume", "exec"], &[]), None);
}

#[test]
fn a_double_dash_is_refused() {
    assert_eq!(refusal(&["--"], &[]), Some(DOUBLE_DASH_REASON.to_owned()));
    assert_eq!(
        refusal(&["resume"], &["--", "prompt"]),
        Some(DOUBLE_DASH_REASON.to_owned())
    );
}
