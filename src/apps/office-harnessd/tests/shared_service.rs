// SPDX-License-Identifier: AGPL-3.0-or-later

//! The request of the Office token card finds a shared `opencode` service that
//! runs beside a session (0116). A stand-in program with the command line of
//! the service runs; the real program never does.

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

mod support;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use support::office_client::{Client, Office, wait_for};

const WAITING_CLI: &str = "waiting-cli";

/// A stand-in service that belongs to no process of the test.
struct StandInService {
    pid: String,
}

impl StandInService {
    fn start(folder: &Path, value: &str) -> Self {
        let program = folder.join("opencode");
        fs::write(&program, "#!/bin/sh\nwhile :; do sleep 0.2; done\n").expect("the program");
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("its mode");
        let started = Command::new("sh")
            .args(["-c", r#""$0" serve --service >/dev/null 2>&1 & echo $!"#])
            .arg(&program)
            .env("STAND_IN_VALUE", value)
            .stdin(Stdio::null())
            .output()
            .expect("the shell runs");
        let pid = String::from_utf8(started.stdout).expect("a process id");
        Self {
            pid: pid.trim().to_owned(),
        }
    }
}

impl Drop for StandInService {
    fn drop(&mut self) {
        let _ = Command::new("kill").arg(&self.pid).status();
    }
}

async fn shared_service(client: &mut Client) -> Value {
    let answer = client.ask("office.shared_service", json!({})).await;
    assert_eq!(answer["ok"], true, "{answer}");
    answer["result"].clone()
}

fn files_with(text: &str, folder: &Path) -> Vec<String> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder).expect("the folder").flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(files_with(text, &path));
        } else if fs::read(&path).is_ok_and(|bytes| {
            bytes
                .windows(text.len())
                .any(|window| window == text.as_bytes())
        }) {
            found.push(path.display().to_string());
        }
    }
    found
}

#[tokio::test]
async fn a_shared_service_shows_only_while_a_session_runs_and_keeps_nothing_of_it() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let folder = tempfile::tempdir().expect("a folder");
    // Made here: the data folder links the program of this test, which would
    // hold the text of a constant.
    let value = format!("value-of-the-service-{}", std::process::id());
    let _service = StandInService::start(folder.path(), &value);
    assert_eq!(shared_service(&mut client).await, json!({ "runs": false }));

    office
        .clis
        .add(WAITING_CLI, "echo up\nwhile :; do sleep 0.2; done");
    let agent = client.create_agent(&office, "Ana", WAITING_CLI, None).await;
    client.start(&agent).await;
    let confinement = &office.serving.office.services.confinement;
    wait_for("the session", || {
        (!confinement.running().is_empty()).then_some(())
    })
    .await;

    assert_eq!(shared_service(&mut client).await, json!({ "runs": true }));
    let hooks_folder = office.serving.office.config.hooks_folder_path();
    let data_folder = hooks_folder.parent().expect("the data folder");
    assert_eq!(files_with(&value, data_folder), Vec::<String>::new());
    office.serving.stop().await;
}
