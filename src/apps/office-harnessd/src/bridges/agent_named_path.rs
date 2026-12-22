// SPDX-License-Identifier: AGPL-3.0-or-later

//! The check of a path that an agent names, made on its text before anything
//! opens it. On Windows an open of `\\host\share` sends a sign-in proof of
//! the user of the office to that host, and an open of `\\.\pipe\name`
//! reaches another program, so the office must refuse both without an open.

use serde_json::{Map, Value};

/// The request fields that name a folder, at any depth of a request (the
/// lead of a new team is an object of its own).
const FOLDER_FIELDS: [&str; 2] = ["folder", "working_folder"];

/// Whether the office may open `path`. Every path passes on a system other
/// than Windows, where no path form reaches another computer.
#[must_use]
pub fn may_open_agent_path(path: &str) -> bool {
    !cfg!(windows) || is_relative_or_on_a_drive(path)
}

/// Whether every folder that `fields` names is one the office may open.
#[must_use]
pub fn may_open_agent_folders(fields: &Map<String, Value>) -> bool {
    all_folders_pass(fields, may_open_agent_path)
}

fn all_folders_pass(fields: &Map<String, Value>, may_open: fn(&str) -> bool) -> bool {
    fields.iter().all(|(name, value)| match value {
        Value::String(path) if FOLDER_FIELDS.contains(&name.as_str()) => may_open(path),
        Value::Object(inner) => all_folders_pass(inner, may_open),
        _ => true,
    })
}

/// Accepts a relative path and a path from the root of a drive (`C:\` or
/// `C:/`), by the rules of Windows on every system, so the tests run on all.
/// A leading separator starts every network, device, and pipe form (`\\`,
/// `//`, `\\?\`, `\\.\`, `\??\`), so it is refused whole.
fn is_relative_or_on_a_drive(path: &str) -> bool {
    match path.as_bytes() {
        [b'\\' | b'/', ..] => false,
        [drive, b':', rest @ ..] if drive.is_ascii_alphabetic() => {
            matches!(rest, [b'\\' | b'/', ..])
        }
        _ => true,
    }
}

#[cfg(test)]
#[path = "agent_named_path.tests.rs"]
mod tests;
