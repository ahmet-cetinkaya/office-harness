// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(dead_code, reason = "each test binary uses a part of the helpers")]

pub mod archive_office;
pub mod backup_transfer;
#[cfg(target_os = "linux")]
pub mod confine_gate;
pub mod fake_cli;
pub mod git_repo;
pub mod git_repository;
pub mod guard;
pub mod held_wakes;
pub mod hook_client;
pub mod kept_lab;
pub mod lead;
pub mod office_client;
pub mod running_office;
pub mod scratch_office;
pub mod secret_agents;
pub mod server_process;
pub mod session_runs;
pub mod wire_client;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use agent_domain::entities::Agent;
use agent_domain::value_objects::{AgentCommand, DisplayName, MachineId};
use kernel::{AgentId, Timestamp};
use office_harnessd::config::Config;
use tempfile::TempDir;

pub fn config_in(folder: &TempDir) -> Config {
    Config::at(folder.path().join("office"))
}

/// The arguments of a CLI start without the office settings file that a
/// `claude` session gets (0024): the last `--settings <file>` pair.
pub fn without_hook_settings(arguments: &[String]) -> Vec<String> {
    let mut kept = arguments.to_vec();
    if let Some(at) = kept.iter().rposition(|argument| argument == "--settings") {
        kept.drain(at..(at + 2).min(kept.len()));
    }
    drop_briefing(&mut kept);
    kept
}

/// The option that carries the agent's briefing into a Claude start. The
/// recording stand-in writes one line per argument, so the briefing text
/// shows as several entries; they end at the next option.
const BRIEFING_OPTION: &str = "--append-system-prompt";

/// The config option and key that carry the briefing into a Codex start, as
/// one `-c developer_instructions=...` pair.
const CODEX_CONFIG_OPTION: &str = "-c";
const CODEX_BRIEFING_PREFIX: &str = "developer_instructions=";

/// Removes the briefing option and its text, so that a test of other behavior
/// compares only the rest of the arguments.
pub fn drop_briefing(arguments: &mut Vec<String>) {
    drop_codex_briefing(arguments);
    let Some(start) = arguments
        .iter()
        .position(|argument| argument == BRIEFING_OPTION)
    else {
        return;
    };
    let text_length = arguments[start + 1..]
        .iter()
        .take_while(|argument| !argument.starts_with("--"))
        .count();
    arguments.drain(start..start + 1 + text_length);
}

fn drop_codex_briefing(arguments: &mut Vec<String>) {
    let Some(start) = arguments.windows(2).position(|pair| {
        pair[0] == CODEX_CONFIG_OPTION && pair[1].starts_with(CODEX_BRIEFING_PREFIX)
    }) else {
        return;
    };
    arguments.drain(start..start + 2);
}

pub fn agent_named(machine_id: MachineId, name: &str) -> Agent {
    Agent::new(
        AgentId::generate(),
        DisplayName::parse("name", name).expect("name"),
        AgentCommand::parse("claude").expect("command"),
        Some(std::env::temp_dir()),
        None,
        machine_id,
        Timestamp::from_unix_millis(1_700_000_000_000),
    )
    .expect("agent")
}

/// Every folder and file under `folders`, with the bytes of each file: what a
/// test compares before and after to show that nothing was written.
pub fn entries_under(folders: &[&Path]) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    let mut entries = BTreeMap::new();
    let mut pending: Vec<PathBuf> = folders.iter().map(|folder| folder.to_path_buf()).collect();
    while let Some(folder) = pending.pop() {
        for entry in fs::read_dir(&folder).expect("a readable folder") {
            let path = entry.expect("a folder entry").path();
            if path.is_dir() {
                entries.insert(path.clone(), None);
                pending.push(path);
            } else {
                let contents = fs::read(&path).expect("a readable file");
                entries.insert(path, Some(contents));
            }
        }
    }
    entries
}
