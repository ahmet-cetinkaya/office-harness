// SPDX-License-Identifier: AGPL-3.0-or-later

//! The wait of the test client: a start can be over before a test looks.

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

mod support;

use std::time::Duration;

use support::office_client::Office;

#[tokio::test]
async fn a_wait_for_working_sees_a_start_that_already_went_quiet() {
    let office = Office::open().await;
    office.clis.add("quiet-cli", "echo ready\nsleep 30");
    let mut client = office.client().await;
    let agent = client.create_agent(&office, "Ana", "quiet-cli", None).await;
    client.start(&agent).await;
    // As on a slow machine: the test looks only after the quiet period.
    while client.status_of(&agent).await != "waiting_for_input" {
        tokio::time::sleep(Duration::from_millis(25)).await;
    }

    client.wait_for_status(&agent, "working").await;
}

#[tokio::test]
async fn a_wait_for_working_sees_a_start_that_another_client_sent() {
    let office = Office::open().await;
    office.clis.add("quiet-cli", "echo ready\nsleep 30");
    let mut starter = office.client().await;
    let mut client = office.client().await;
    let agent = starter
        .create_agent(&office, "Ana", "quiet-cli", None)
        .await;
    starter.start(&agent).await;
    while starter.status_of(&agent).await != "waiting_for_input" {
        tokio::time::sleep(Duration::from_millis(25)).await;
    }

    client.wait_for_status(&agent, "working").await;
}
