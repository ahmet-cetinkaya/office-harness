// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use super::*;

#[tokio::test]
async fn a_grant_or_an_additions_change_of_the_person_waits_for_the_definition_turn() {
    for kind in DEFINITION_TURN_REQUESTS {
        let turn = Arc::new(tokio::sync::Mutex::new(()));
        let held = turn.lock().await;

        let waiting =
            tokio::time::timeout(Duration::from_millis(50), definition_turn_of(&turn, kind)).await;
        assert!(waiting.is_err(), "{kind} did not wait for the turn");

        drop(held);
        assert!(definition_turn_of(&turn, kind).await.is_some());
    }
}

#[tokio::test]
async fn any_other_request_of_the_person_takes_no_turn() {
    let turn = Arc::new(tokio::sync::Mutex::new(()));
    let _held = turn.lock().await;

    assert!(definition_turn_of(&turn, "secret.revoke").await.is_none());
    assert!(definition_turn_of(&turn, "agent.update").await.is_none());
}

#[tokio::test]
async fn the_definition_turn_is_free_once_the_answer_is_ready_to_send() {
    let turn = Arc::new(tokio::sync::Mutex::new(()));

    let answer = answer_in_definition_turn(&turn, "secret.grant", async {
        assert!(
            turn.try_lock().is_err(),
            "the turn was not held while the request ran"
        );
        "answer".to_owned()
    })
    .await;

    assert_eq!(answer, "answer");
    assert!(
        turn.try_lock().is_ok(),
        "the turn is still held after the answer"
    );
}
