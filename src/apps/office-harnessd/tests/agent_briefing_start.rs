// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The briefing at a session start (0068 D2, D7), argument ways, through a
//! real server and stand-in CLIs named after each kind: each stand-in writes
//! its argument vector, one NUL after each argument. A known kind gets the
//! briefing as one argument in its own way and the Briefing section says
//! so; `opencode` gets it typed after its start; a script gets no argument and
//! the way `none` (SC-001, first half).

mod support;

use std::path::Path;
use std::time::Duration;

use agent_domain::services::MEMBER_TEXT;
use serde_json::json;
use support::office_client::{Office, wait_for};

/// What each kind that gets the briefing at its start does with it: the way,
/// and the option that comes right before the argument that holds it.
const KINDS: [(&str, &str, &str); 5] = [
    ("claude", "start_instructions", "--append-system-prompt"),
    ("codex", "start_instructions", "-c"),
    ("gemini", "first_prompt", "-i"),
    ("agy", "first_prompt", "-i"),
    ("pi", "start_instructions", "--append-system-prompt"),
];
const SCRIPTS: [&str; 2] = ["build-script", "tool-script"];
const KEEP_ALIVE: &str = "sleep 30";
/// More than two of the pauses that the office waits before it types.
const NOTHING_MORE_WAIT: Duration = Duration::from_secs(3);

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
        let view = client.wait_for_given_briefing(agent_id).await;
        let text = view["text"].as_str().expect("text");
        assert_eq!(view["way"], way, "{name}");
        let default_text = if name == "claude" {
            MEMBER_TEXT.replace("\"$OFFICE_HARNESS_CLI\"", "office-harnessd")
        } else {
            MEMBER_TEXT.to_owned()
        };
        assert!(
            text.starts_with(default_text.trim_end())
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
            assert_eq!(
                arguments.contains(&"--system-prompt-snapshot".to_owned()),
                name == "claude",
                "{name}: {arguments:?}"
            );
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

/// `opencode` can send the prompt of its start to another model than the
/// chosen one, so no start passes the text; it is typed once the program
/// waits for input.
#[tokio::test]
async fn an_opencode_agent_gets_its_briefing_typed_once_after_a_start_and_a_restart() {
    let office = Office::open().await;
    let records = office.records_path().to_path_buf();
    let typed = records.join("typed");
    office.clis.add(
        "opencode",
        &format!(
            "printf '%s\\n' \"$@\" >> {arguments}\necho ready\nstty raw echo\ncat >> {typed}",
            arguments = records.join("arguments").display(),
            typed = typed.display(),
        ),
    );
    let mut client = office.client().await;
    let agent = client
        .create_agent(&office, "Ana", "opencode --model p/m", None)
        .await;
    let typed_text = || std::fs::read_to_string(&typed).unwrap_or_default();
    let submitted = |count: usize| {
        let found = typed_text().matches('\r').count() == count;
        found.then_some(())
    };

    client.start(&agent).await;

    wait_for("the typed briefing", || submitted(1)).await;
    let view = client
        .ask("agent.briefing.get", json!({"agent_id": agent}))
        .await["result"]
        .clone();
    assert_eq!(view["way"], "typed", "{view}");
    let text = view["text"].as_str().expect("text").to_owned();
    assert!(text.contains("You are Ana"), "{text}");
    tokio::time::sleep(NOTHING_MORE_WAIT).await;
    assert_eq!(typed_text().matches("You are Ana").count(), 1);
    assert_eq!(typed_text().matches('\r').count(), 1);

    client.ask("agent.stop", json!({"agent_id": agent})).await;
    client.start(&agent).await;

    wait_for("the briefing of the second session", || submitted(2)).await;
    assert_eq!(typed_text().matches("You are Ana").count(), 2);
    let arguments = std::fs::read_to_string(records.join("arguments")).expect("arguments");
    assert_eq!(arguments.matches("--session").count(), 2, "{arguments}");
    assert!(
        !arguments.contains("--prompt") && !arguments.contains("You are"),
        "{arguments}"
    );
    office.serving.stop().await;
}

/// While the start screen names no model, `opencode` has not read the chosen
/// one, so the office types nothing, however long that takes.
#[tokio::test]
async fn the_briefing_of_an_opencode_agent_waits_until_its_start_screen_names_a_model() {
    let office = Office::open().await;
    let records = office.records_path().to_path_buf();
    let (typed, loaded) = (records.join("typed"), records.join("loaded"));
    office.clis.add(
        "opencode",
        &format!(
            "stty raw echo\nprintf 'Ask anything\\r\\n\\r\\n'\n(until [ -e {loaded} ]; do sleep 0.1; done; printf 'Build · m p\\r\\n\\r\\n') &\ncat >> {typed}",
            loaded = loaded.display(),
            typed = typed.display(),
        ),
    );
    let mut client = office.client().await;
    let agent = client
        .create_agent(&office, "Ana", "opencode --model p/m", None)
        .await;
    let typed_text = || std::fs::read_to_string(&typed).unwrap_or_default();

    client.start(&agent).await;
    client.wait_for_status(&agent, "waiting_for_input").await;
    tokio::time::sleep(NOTHING_MORE_WAIT).await;
    assert_eq!(typed_text(), "");

    std::fs::write(&loaded, "").expect("loaded mark");
    wait_for("the typed briefing", || {
        typed_text().ends_with('\r').then_some(())
    })
    .await;
    assert_eq!(typed_text().matches("You are Ana").count(), 1);
    office.serving.stop().await;
}
