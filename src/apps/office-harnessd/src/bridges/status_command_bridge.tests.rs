// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn words(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| (*text).to_owned()).collect()
}

#[test]
fn a_batch_script_with_an_unsafe_argument_is_refused() {
    assert!(refuses_unsafe_batch(
        "C:\\tools\\codex.cmd",
        &words(&["features", "list", "-c", "hooks={a=\"b\"}"])
    ));
    assert!(refuses_unsafe_batch("codex.BAT", &words(&["50%"])));
}

#[test]
fn a_batch_script_with_an_unsafe_character_in_its_path_is_refused() {
    assert!(refuses_unsafe_batch(
        "C:\\a&b\\codex.cmd",
        &words(&["--version"])
    ));
}

#[test]
fn a_batch_script_with_safe_arguments_and_any_other_program_run() {
    assert!(!refuses_unsafe_batch("codex.cmd", &words(&["--version"])));
    assert!(!refuses_unsafe_batch(
        "/usr/bin/codex",
        &words(&["-c", "hooks={a=\"b\"}"])
    ));
}
