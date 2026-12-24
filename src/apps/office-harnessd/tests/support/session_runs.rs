// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the fake CLIs that keep sessions recorded for each of their starts.

use std::fs;
use std::path::{Path, PathBuf};

pub const SETTINGS_OPTION: &str = "--settings";
const HOOK_PATH_PREFIX: &str = "/v1/hook/";

/// What one fake CLI start recorded.
#[derive(Debug)]
pub struct Run {
    pub arguments: Vec<String>,
    /// Every byte the start's terminal received; none until it was ready.
    pub typed: Option<String>,
    /// The states of the turn reports the start printed, one a line, each
    /// written just before its report (`PiScript::reporting_every_turn`).
    pub reported: Option<String>,
    /// The session id the start stored, once its first input was submitted.
    pub cli_session_id: Option<String>,
    /// The call credential the start got in its environment.
    pub credential: Option<String>,
    /// The status hook secret the start got in its environment.
    pub hook_secret: Option<String>,
    /// Every variable the start got, as `(name, value)`.
    pub environment: Vec<(String, String)>,
}

impl Run {
    pub fn typed(&self) -> &str {
        self.typed.as_deref().unwrap_or_default()
    }

    pub fn reported(&self) -> &str {
        self.reported.as_deref().unwrap_or_default()
    }

    pub fn has_arguments(&self, sequence: &[String]) -> bool {
        self.arguments
            .windows(sequence.len())
            .any(|window| window == sequence)
    }

    /// The session that the office's settings file of this start names in
    /// its hook URL: the run id, which the hook reports must carry.
    pub fn hook_session(&self) -> Option<String> {
        let file = fs::read_to_string(self.argument_after(SETTINGS_OPTION)?).ok()?;
        let (_, after_prefix) = file.split_once(HOOK_PATH_PREFIX)?;
        let (session, _) = after_prefix.split_once('"')?;
        Some(session.to_owned())
    }

    /// The value of the variable the start got.
    pub fn variable(&self, name: &str) -> Option<&str> {
        self.environment
            .iter()
            .find(|(candidate, _)| candidate == name)
            .map(|(_, value)| value.as_str())
    }

    pub fn argument_after(&self, option: &str) -> Option<&str> {
        let at = self
            .arguments
            .iter()
            .position(|argument| argument == option)?;
        self.arguments.get(at + 1).map(String::as_str)
    }
}

/// The arguments files of the starts so far, oldest first.
fn argument_files(records: &Path) -> Vec<PathBuf> {
    let mut starts: Vec<_> = fs::read_dir(records)
        .expect("records folder")
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("args-"))
        .map(|entry| {
            let modified = entry.metadata().and_then(|meta| meta.modified());
            (modified.expect("mtime"), entry.path())
        })
        .collect();
    starts.sort();
    starts.into_iter().map(|(_, path)| path).collect()
}

/// The arguments of the start `index`, one line each and with the briefing,
/// which [`runs_of`] leaves out.
pub fn whole_arguments(records: &Path, index: usize) -> Option<Vec<String>> {
    let text = fs::read_to_string(argument_files(records).get(index)?).expect("arguments");
    Some(text.lines().map(str::to_owned).collect())
}

/// The starts so far, oldest first. The arguments file comes last in a
/// record, so a listed start has them whole.
pub fn runs_of(records: &Path) -> Vec<Run> {
    argument_files(records)
        .into_iter()
        .map(|path| {
            let sibling = |kind: &str| {
                let name = path.to_string_lossy().replace("args-", &format!("{kind}-"));
                fs::read_to_string(name).ok()
            };
            let mut arguments = fs::read_to_string(&path)
                .expect("arguments")
                .lines()
                .map(str::to_owned)
                .collect();
            super::drop_briefing(&mut arguments);
            Run {
                arguments,
                typed: sibling("typed"),
                reported: sibling("reported"),
                cli_session_id: sibling("id").filter(|id| !id.is_empty()),
                credential: sibling("token").filter(|token| !token.is_empty()),
                hook_secret: sibling("hook-secret").filter(|secret| !secret.is_empty()),
                environment: sibling("env")
                    .unwrap_or_default()
                    .lines()
                    .filter_map(|line| line.split_once('='))
                    .map(|(name, value)| (name.to_owned(), value.to_owned()))
                    .collect(),
            }
        })
        .collect()
}
