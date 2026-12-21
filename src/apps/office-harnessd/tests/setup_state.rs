// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The record of the first-run setup (0078 T1) through a real client against
//! a real server: it is stored and kept over a restart, it tells every
//! window, and the office backup leaves it out.

mod support;

use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use support::backup_transfer::export_text;
use support::office_client::{Leave, Office};

const KEY: &str = "setup_state";
const IN_PROGRESS: &str = r#"{"state": "in_progress", "step": "ceo", "values": {"command": "claude", "ceoName": "Ada", "folder": "", "startCeo": true, "projectName": "", "projectFolder": "", "teamName": "", "leadName": ""}, "made": {"ceoId": null, "projectId": null, "teamId": null, "leadId": null}}"#;

async fn stored_state(client: &mut support::office_client::Client) -> Value {
    client.ask("settings.get", json!({"key": KEY})).await
}

#[tokio::test]
async fn the_setup_state_reads_back_byte_for_byte_and_survives_a_restart() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let before = stored_state(&mut client).await;
    assert_eq!(before["result"]["value"], "", "{before}");

    client.set_setting(KEY, IN_PROGRESS).await;

    let after = stored_state(&mut client).await;
    assert_eq!(after["result"]["value"], IN_PROGRESS, "{after}");
    drop(client);
    let office =
        Box::pin(office.restart_editing(Leave::Normally, ServerOptions::default(), |_| {})).await;
    let mut client = office.client().await;
    let restarted = stored_state(&mut client).await;
    assert_eq!(restarted["result"]["value"], IN_PROGRESS, "{restarted}");

    office.serving.stop().await;
}

#[tokio::test]
async fn setting_the_setup_state_tells_the_window_that_wrote_it_and_a_refused_text_keeps_the_old_one()
 {
    let office = Office::open().await;
    let mut client = office.client().await;
    let id = client
        .send("settings.set", json!({"key": KEY, "value": IN_PROGRESS}))
        .await;

    let event = client.next_event("setup.changed").await;
    assert_eq!(client.answer_of(id).await["ok"], true);
    assert_eq!(event["state"], "in_progress", "{event}");
    assert_eq!(event["step"], "ceo", "{event}");

    for refused in [r#"{"state": "paused", "step": "ceo"}"#, "not json"] {
        let answer = client
            .ask("settings.set", json!({"key": KEY, "value": refused}))
            .await;
        assert_eq!(answer["ok"], false, "{answer}");
    }
    let kept = stored_state(&mut client).await;
    assert_eq!(kept["result"]["value"], IN_PROGRESS, "{kept}");

    office.serving.stop().await;
}

#[tokio::test]
async fn the_office_backup_holds_no_setup_state() {
    let office = Office::open().await;
    let mut client = office.client().await;
    client.set_setting(KEY, IN_PROGRESS).await;

    let (text, _) = export_text(&mut client).await;

    assert!(!text.contains(KEY), "the export names the setup state");
    assert!(!text.contains("Ada"), "the export holds a typed value");

    office.serving.stop().await;
}
