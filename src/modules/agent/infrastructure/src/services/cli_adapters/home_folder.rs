// SPDX-License-Identifier: AGPL-3.0-or-later

//! The home folder of the person as the CLIs find it. On Windows none of them
//! reads `HOME`, which a Unix shell can set there: `claude`, `gemini`, and `pi`
//! ask node (`os.homedir`), `agy` asks Go (`os.UserHomeDir`), and `codex` asks
//! Windows for the profile folder, which `USERPROFILE` names.

use std::path::PathBuf;

/// The later name counts only while the earlier one is not set.
const HOME_VARIABLES: [&str; 2] = if cfg!(windows) {
    ["USERPROFILE", "HOME"]
} else {
    ["HOME", "USERPROFILE"]
};

pub(super) fn home_folder(environment: &[(String, String)]) -> Option<PathBuf> {
    HOME_VARIABLES
        .iter()
        .find_map(|name| variable(environment, name))
}

/// The folder that a variable names; an empty variable counts as not set.
pub(super) fn variable(environment: &[(String, String)], name: &str) -> Option<PathBuf> {
    environment
        .iter()
        .find(|(key, value)| key == name && !value.is_empty())
        .map(|(_, value)| PathBuf::from(value))
}

#[cfg(test)]
#[path = "home_folder.tests.rs"]
mod tests;
