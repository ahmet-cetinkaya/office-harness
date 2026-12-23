// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! What a second window hears of a decision of the person: the list goes out
//! at the claim and again after the action ran, so a window that reads the
//! pending change of the agent on the last list finds it.

mod support;

use std::time::Duration;

use hierarchy_domain::Role;
use serde_json::json;
use support::archive_office::{busy_until, running_placed};
use support::office_client::{Client, Office};
use support::secret_agents::call;

const NEEDS_YOU_CHANGED: &str = "needs_you.changed";
const EVENT_LIMIT: Duration = Duration::from_secs(20);
const NEW_COMMAND: &str = "ceo --fast";

#[tokio::test]
async fn the_list_goes_out_again_after_an_accepted_own_change_was_kept() {
    let office = Office::open().await;
    let mut client = office.client().await;
    // A CEO that keeps working has no waiting item, so every list here comes
    // from its request.
    let (ceo_id, ceo) = running_placed(
        &office,
        &mut client,
        "ceo",
        (Role::Ceo, None),
        &busy_until(office.records_path(), "never"),
    )
    .await;
    client.wait_for_status(&ceo_id, "working").await;
    let mut other_window = office.client().await;
    let request = json!({"agent_id": ceo_id, "command": NEW_COMMAND});
    let opened = call(&ceo, "agent.update", &request).await;
    let item_id = opened["result"]["item_id"].as_str().expect("item id");
    next_list(&mut other_window).await;

    let decided = client
        .ask(
            "needs_you.confirm",
            json!({"item_id": item_id, "accept": true}),
        )
        .await;
    assert_eq!(decided["result"]["state"], "accepted", "{decided}");

    next_list(&mut other_window).await;
    next_list(&mut other_window).await;
    let pending = other_window
        .ask("agent.pending_change", json!({"agent_id": ceo_id}))
        .await;
    assert_eq!(
        pending["result"]["pending_command"], NEW_COMMAND,
        "{pending}"
    );
    office.serving.stop().await;
}

/// Waits for the next Needs you list that the server sends to `window`.
async fn next_list(window: &mut Client) {
    tokio::time::timeout(EVENT_LIMIT, window.next_event(NEEDS_YOU_CHANGED))
        .await
        .expect("the server sends the list");
}
