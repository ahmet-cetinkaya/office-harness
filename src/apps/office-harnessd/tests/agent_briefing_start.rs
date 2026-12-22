// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The briefing at a session start (0068 D2, D7), argument ways, through a
//! real server and stand-in CLIs named after each kind: each stand-in writes
//! its argument vector, one NUL after each argument. A known kind gets the
//! briefing as one argument in its own way and the Briefing section says
//! so; a script gets no argument and the way `none` (SC-001, first half).

mod support;

use std::path::Path;

use agent_domain::services::MEMBER_TEXT;
use serde_json::json;
use support::office_client::{Office, wait_for};

/// What each kind does with the briefing: the way, and the option that
/// comes right before the argument that holds it.
const KINDS: [(&str, &str, &str); 5] = [
    ("claude", "start_instructions", "--append-system-prompt"),
    ("codex", "start_instructions", "-c"),
    ("gemini", "first_prompt", "-i"),
    ("opencode", "first_prompt", "--prompt"),
    ("agy", "first_prompt", "-i"),
];
const SCRIPTS: [&str; 2] = ["build-script", "tool-script"];
const KEEP_ALIVE: &str = "sleep 30";

/// The stand-in body: the argument vector goes to `argv-<name>`, whole or
/// not at all, then the process stays alive.
fn argv_body(records: &Path, name: &str) -> String {
    let folder = records.display();
    format!(
        "printf '%s\\0' \"$@\" > {folder}/partial-{name} && mv {folder}/partial-{name} {folder}/argv-{name}\n{KEEP_ALIVE}"
    )
}

/// The arguments the stand-in got, in order.
async fn arguments_of(records: &Path, name: &str) -> Vec<String> {
    let file = records.join(format!("argv-{name}"));
    let bytes = wait_for(&format!("the arguments of {name}"), || {
        std::fs::read(&file).ok()
    })
    .await;
    bytes
        .split(|byte| *byte == 0)
        .filter(|argument| !argument.is_empty())
        .map(|argument| String::from_utf8(argument.to_vec()).expect("text"))
        .collect()
}

#[tokio::test]
async fn each_known_kind_gets_the_briefing_in_its_own_way_and_a_script_gets_none() {
    let office = Office::open().await;
    let mut client = office.client().await;
    let names = KINDS.map(|kind| kind.0).into_iter().chain(SCRIPTS);
    for name in names.clone() {
        office
            .clis
            .add(name, &argv_body(office.records_path(), name));
    }
    let mut agents = Vec::new();
    for name in names {
        let agent_id = client.create_agent(&office, name, name, None).await;
        client.start(&agent_id).await;
        agents.push((name, agent_id));
    }

    for (name, way, option) in KINDS {
        let agent_id = &agents
            .iter()
            .find(|agent| agent.0 == name)
            .expect("agent")
            .1;
        let arguments = arguments_of(office.records_path(), name).await;
        let view = client
            .ask("agent.briefing.get", json!({"agent_id": agent_id}))
            .await["result"]
            .clone();
        let text = view["text"].as_str().expect("text");
        assert_eq!(view["state"], "briefed", "{name}: {view}");
        assert_eq!(view["way"], way, "{name}");
        assert!(
            text.starts_with(MEMBER_TEXT.trim_end())
                && text.contains(&format!("\n\nYou are {name},")),
            "{name}: {text}"
        );
        let at = arguments
            .iter()
            .position(|argument| argument == option)
            .unwrap_or_else(|| panic!("{name} got no {option}: {arguments:?}"));
        let given = &arguments[at + 1];
        if name == "codex" {
            assert!(given.starts_with("developer_instructions=\""), "{given}");
            assert!(!given.contains('\n'), "the line breaks are escaped");
        } else {
            assert_eq!(given, text, "{name}: one argument holds the whole text");
        }
        assert_eq!(
            arguments
                .iter()
                .filter(|argument| argument.contains("You are"))
                .count(),
            1,
            "{name}: the briefing is one argument, never split"
        );
    }
    for name in SCRIPTS {
        let agent_id = &agents
            .iter()
            .find(|agent| agent.0 == name)
            .expect("agent")
            .1;
        let arguments = arguments_of(office.records_path(), name).await;
        let view = client
            .ask("agent.briefing.get", json!({"agent_id": agent_id}))
            .await["result"]
            .clone();
        assert!(arguments.is_empty(), "{name}: {arguments:?}");
        assert_eq!(view["state"], "no_briefing", "{name}: {view}");
        assert_eq!(view["way"], "none", "{name}");
        assert_eq!(
            view["reason"],
            "The program is not a CLI that the office knows"
        );
    }
}
