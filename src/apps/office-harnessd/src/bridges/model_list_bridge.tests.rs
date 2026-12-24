// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn prepared(program: &str, environment: &[(&str, &str)]) -> PreparedProgram {
    PreparedProgram {
        program: program.into(),
        environment: environment
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect(),
        warning: None,
    }
}

#[test]
fn a_program_runs_with_its_fixed_list_arguments() {
    for (listed, arguments) in [
        (ModelListProgram::Codex, vec!["debug", "models"]),
        (ModelListProgram::Antigravity, vec!["models"]),
        (ModelListProgram::Opencode, vec!["models", "--standalone"]),
        (ModelListProgram::Pi, vec!["--list-models"]),
    ] {
        let (program, passed) = command_line(listed, &prepared("/tools/cli", &[]));

        assert_eq!(program, "/tools/cli");
        assert_eq!(passed, arguments);
    }
}

#[test]
fn the_variables_of_the_office_stay_out_and_an_own_color_choice_stays() {
    let environment = environment_of(prepared(
        "/tools/cli",
        &[
            ("OFFICE_HARNESS_CLI", "/office"),
            ("NO_COLOR", "mine"),
            ("PATH", "/tools"),
        ],
    ));

    assert!(!environment.contains_key("OFFICE_HARNESS_CLI"));
    assert_eq!(environment["NO_COLOR"], "mine");
    assert_eq!(environment["PATH"], "/tools");
    assert_eq!(environment["NoDefaultCurrentDirectoryInExePath"], "1");
}

/// The npm shim of a program runs its script with `node.exe`, not through
/// `cmd.exe`, which would look for programs in the current folder.
#[cfg(windows)]
#[test]
fn an_npm_shim_runs_its_target_directly() {
    let folder = tempfile::TempDir::new().expect("folder");
    let script = folder.path().join("node_modules").join("cli.js");
    std::fs::create_dir_all(script.parent().expect("parent")).expect("folder");
    std::fs::write(&script, "").expect("script");
    std::fs::write(folder.path().join("node.exe"), "").expect("node");
    let shim = folder.path().join("codex.cmd");
    std::fs::write(
        &shim,
        "@ECHO off\r\nSETLOCAL\r\n\"%~dp0\\node.exe\"  \"%~dp0\\node_modules\\cli.js\" %*\r\n",
    )
    .expect("shim");

    let (program, arguments) = command_line(
        ModelListProgram::Codex,
        &prepared(&shim.to_string_lossy(), &[]),
    );

    assert!(program.ends_with("node.exe"), "{program}");
    assert!(arguments[0].ends_with("cli.js"), "{arguments:?}");
    assert_eq!(arguments[1..], ["debug", "models"]);
}
