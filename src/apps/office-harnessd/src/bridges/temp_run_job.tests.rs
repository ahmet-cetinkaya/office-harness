// SPDX-License-Identifier: AGPL-3.0-or-later

use wire::ErrorCode;

use super::*;

fn success(result: Value) -> Response {
    Response::Success { id: 0, result }
}

#[test]
fn the_answer_of_a_create_gives_the_temps_id_and_name() {
    let id = AgentId::generate();

    let temp = created_temp(&success(json!({"id": id.to_string(), "name": "nightly 2"})));

    assert_eq!(
        temp,
        Ok(LastTemp {
            id,
            name: "nightly 2".to_owned()
        })
    );
}

#[test]
fn a_refused_create_gives_its_own_text_and_an_answer_without_a_temp_is_an_error() {
    let refused = Response::failure(0, ErrorCode::Refused, "the temp cap is 3; end a temp");

    assert_eq!(
        created_temp(&refused),
        Err("the temp cap is 3; end a temp".to_owned())
    );
    assert!(created_temp(&success(json!({"name": "x"}))).is_err());
}

#[test]
fn a_start_that_ended_at_once_names_its_exit_result_and_a_running_start_names_none() {
    let ended = success(json!({"exit_result": "claude is not signed in"}));
    let running = success(json!({"exit_result": null}));
    let refused = Response::failure(0, ErrorCode::Stopping, "the server is stopping");

    assert_eq!(
        failed_start(&ended).as_deref(),
        Some("the CLI did not start: claude is not signed in")
    );
    assert_eq!(failed_start(&running), None);
    assert_eq!(
        failed_start(&refused).as_deref(),
        Some("the server is stopping")
    );
}

fn seen(name: &str) -> (String, String) {
    (name.to_owned(), "running".to_owned())
}

#[test]
fn a_remembered_temp_or_one_found_by_its_creator_skips_the_run() {
    assert_eq!(
        previous_temp_skip(Ok(Some(seen("nightly 1"))), Ok(None)).as_deref(),
        Some("previous temp still exists: nightly 1 (running)")
    );
    assert_eq!(
        previous_temp_skip(Ok(None), Ok(Some(seen("nightly 2")))).as_deref(),
        Some("previous temp still exists: nightly 2 (running)")
    );
}

#[test]
fn no_temp_in_both_reads_lets_the_run_go_on() {
    assert_eq!(previous_temp_skip(Ok(None), Ok(None)), None);
}

#[test]
fn a_read_that_fails_skips_the_run_with_its_reason() {
    let reason = previous_temp_skip(Err("disk gone".to_owned()), Ok(None));
    assert_eq!(
        reason.as_deref(),
        Some("cannot tell whether the previous temp still exists: disk gone")
    );
    let reason = previous_temp_skip(Ok(None), Err("list failed".to_owned()));
    assert_eq!(
        reason.as_deref(),
        Some("cannot tell whether the previous temp still exists: list failed")
    );
}
