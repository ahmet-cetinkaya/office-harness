// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

/// Longer than the wait for an open pipe, short enough to end by itself.
const HELPER_SECONDS: u32 = 3;

fn models_printed_by(script: &str) -> Result<Vec<ListedModel>, ModelListFailure> {
    let environment = Environment::from([("PATH".to_owned(), "/usr/bin:/bin".to_owned())]);
    run_model_list_command(&ListCommand {
        listed: ModelListProgram::Opencode,
        program: Path::new("/bin/sh"),
        arguments: &["-c".to_owned(), script.to_owned()],
        folder: Path::new("/"),
        environment: &environment,
        time_limit: Duration::from_secs(10),
    })
}

#[test]
fn a_pipe_that_a_process_outside_the_group_holds_open_is_not_an_empty_list() {
    let script = format!("setsid sleep {HELPER_SECONDS} & sleep 0.2; echo p/m");

    assert_eq!(
        models_printed_by(&script),
        Err(ModelListFailure::Unreadable)
    );
    assert_eq!(
        models_printed_by("echo p/m").map(|models| models.len()),
        Ok(1)
    );
}
