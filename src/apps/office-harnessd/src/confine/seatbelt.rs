// SPDX-License-Identifier: AGPL-3.0-or-later

//! The macOS sandbox profile of a session (0080 D4): everything is allowed
//! except reading or writing the private folder and the instructions files of
//! other sessions, changing `bin/`, `call/`, `hooks/`,
//! and `server.json`, renaming a folder above the private folder, and
//! looking into other processes. It is a pure function of resolved paths,
//! so every system tests it.

use std::fmt::Write;
use std::path::{Path, PathBuf};

use crate::config::INSTRUCTIONS_FOLDER;

/// macOS shows the data volume under this path too: `/Users/a` is also
/// `/System/Volumes/Data/Users/a`.
const DATA_VOLUME: &str = "/System/Volumes/Data";
const PRIVATE_FOLDER: &str = "private";
const READ_ONLY_FOLDERS: [&str; 3] = ["bin", "call", "hooks"];
const SERVER_FILE: &str = "server.json";

/// The profile for a data folder, given as its resolved path. The session
/// reads `instructions_file`, by its name in the folder of these files, and
/// no other of them.
#[must_use]
pub fn profile(data_folder: &Path, instructions_file: Option<&Path>) -> String {
    let private = data_folder.join(PRIVATE_FOLDER);
    let mut text = String::from("(version 1)\n(allow default)\n");
    let _ = writeln!(
        text,
        "(deny file-read* file-write*{})",
        folder_filters(&private)
    );
    let instructions = data_folder.join(INSTRUCTIONS_FOLDER);
    let _ = writeln!(
        text,
        "(deny file-read* file-write*{})",
        folder_filters(&instructions)
    );
    // The last rule that matches a path decides.
    if let Some(name) = instructions_file.and_then(Path::file_name) {
        let _ = writeln!(
            text,
            "(allow file-read*{})",
            file_filters(&instructions.join(name))
        );
    }
    let read_only = READ_ONLY_FOLDERS
        .iter()
        .map(|name| folder_filters(&data_folder.join(name)))
        .collect::<String>();
    let _ = writeln!(
        text,
        "(deny file-write*{read_only}{})",
        file_filters(&data_folder.join(SERVER_FILE))
    );
    let parents = private
        .ancestors()
        .skip(1)
        .map(file_filters)
        .collect::<String>();
    let _ = writeln!(text, "(deny file-write*{parents})");
    text.push_str("(deny mach-priv-task-port)\n");
    text.push_str("(deny process-info* (target others))\n");
    text
}

/// The filters for a folder and everything below it, under each form of its
/// path, in any letter case (the usual macOS volume ignores case).
fn folder_filters(folder: &Path) -> String {
    let mut filters = String::new();
    for form in path_forms(folder) {
        let _ = write!(
            filters,
            " (subpath \"{}\") (regex #\"^(?i){}(/|$)\")",
            quoted(&form),
            regex_escaped(&form)
        );
    }
    filters
}

/// The filters for one path, under each form, in any letter case.
fn file_filters(path: &Path) -> String {
    let mut filters = String::new();
    for form in path_forms(path) {
        let _ = write!(
            filters,
            " (literal \"{}\") (regex #\"^(?i){}$\")",
            quoted(&form),
            regex_escaped(&form)
        );
    }
    filters
}

/// The path, and the same path under the data volume when it is not one
/// already.
fn path_forms(path: &Path) -> Vec<String> {
    let text = path.to_string_lossy().into_owned();
    if text.starts_with(DATA_VOLUME) || !text.starts_with('/') {
        return vec![text];
    }
    let on_data_volume = PathBuf::from(format!("{DATA_VOLUME}{text}"));
    vec![text, on_data_volume.to_string_lossy().into_owned()]
}

/// A path inside the double quotes of the profile language.
fn quoted(path: &str) -> String {
    path.replace('\\', "\\\\").replace('"', "\\\"")
}

/// A path as a regular expression that matches it as written, inside the
/// `#"..."` of the profile language; a quote becomes `\x22`, so it cannot
/// end the expression.
fn regex_escaped(path: &str) -> String {
    const SPECIAL: &str = r".^$*+?()[]{}|\";
    let mut escaped = String::with_capacity(path.len());
    for character in path.chars() {
        if character == '"' {
            escaped.push_str("\\x22");
        } else {
            if SPECIAL.contains(character) {
                escaped.push('\\');
            }
            escaped.push(character);
        }
    }
    escaped
}

// The profile is for macOS paths, which a Windows path does not form.
#[cfg(all(test, unix))]
#[path = "seatbelt.tests.rs"]
mod tests;
