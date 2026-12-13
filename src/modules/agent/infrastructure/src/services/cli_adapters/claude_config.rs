// SPDX-License-Identifier: AGPL-3.0-or-later

//! Where the `claude` CLI keeps its files: the configuration folder rule, and
//! the canonical form of that folder that names a plan (0054 D5). Nothing here
//! writes a file.

use std::fs;
use std::path::{Component, Path, PathBuf};

use super::session_presence::variable;

const CLAUDE_CONFIG_VARIABLE: &str = "CLAUDE_CONFIG_DIR";
const CLAUDE_FOLDER: &str = ".claude";
const HOME_VARIABLE: &str = "HOME";
const WINDOWS_HOME_VARIABLE: &str = "USERPROFILE";
const VERBATIM_PREFIX: &str = r"\\?\";
const VERBATIM_UNC_PREFIX: &str = r"\\?\UNC\";
const UNC_PREFIX: &str = r"\\";

/// The configuration folder of `claude` for a launch environment:
/// `CLAUDE_CONFIG_DIR`, else `.claude` in the home folder. On Windows the
/// home folder is `USERPROFILE` first, as the CLI takes it there; elsewhere
/// `HOME` first.
#[must_use]
pub fn claude_config_folder(environment: &[(String, String)]) -> Option<PathBuf> {
    claude_config_folder_for(environment, cfg!(windows))
}

/// As `claude_config_folder`, with a relative result resolved against the
/// session's working folder, where the CLI runs and so reads a relative
/// `CLAUDE_CONFIG_DIR` from.
#[must_use]
pub fn claude_config_folder_in(
    environment: &[(String, String)],
    working_folder: &Path,
) -> Option<PathBuf> {
    claude_config_folder(environment).map(|folder| working_folder.join(folder))
}

fn claude_config_folder_for(environment: &[(String, String)], windows: bool) -> Option<PathBuf> {
    let home_variables = if windows {
        [WINDOWS_HOME_VARIABLE, HOME_VARIABLE]
    } else {
        [HOME_VARIABLE, WINDOWS_HOME_VARIABLE]
    };
    variable(environment, CLAUDE_CONFIG_VARIABLE).or_else(|| {
        home_variables
            .iter()
            .find_map(|name| variable(environment, name))
            .map(|home| home.join(CLAUDE_FOLDER))
    })
}

/// The canonical form of a configuration folder, which is the folder of its
/// plan: one folder reached by two paths is one plan. A folder that does not
/// exist yet is canonicalized through its deepest existing parent with the
/// missing rest appended, so every session has a plan key at its start. On
/// Windows the verbatim prefix is dropped, so the person reads a plain path.
#[must_use]
pub fn plan_key_folder(folder: &Path) -> PathBuf {
    let canonical = canonicalize_through_existing_parent(folder);
    if !cfg!(windows) {
        return canonical;
    }
    canonical.to_str().map_or_else(
        || canonical.clone(),
        |text| PathBuf::from(strip_verbatim_prefix(text)),
    )
}

fn canonicalize_through_existing_parent(folder: &Path) -> PathBuf {
    let absolute = std::path::absolute(folder).unwrap_or_else(|_| folder.to_path_buf());
    let components: Vec<Component<'_>> = absolute.components().collect();
    for existing_length in (1..=components.len()).rev() {
        let existing: PathBuf = components[..existing_length].iter().collect();
        if let Ok(base) = fs::canonicalize(&existing) {
            return append_lexically(base, &components[existing_length..]);
        }
    }
    absolute
}

/// Appends the missing rest to the canonical parent. The rest does not exist,
/// so no link can be in it, and a `..` in it removes the part before it.
fn append_lexically(base: PathBuf, missing: &[Component<'_>]) -> PathBuf {
    missing
        .iter()
        .fold(base, |mut path, component| match component {
            Component::ParentDir => {
                path.pop();
                path
            }
            Component::CurDir => path,
            _ => path.join(component),
        })
}

/// `\\?\C:\x` becomes `C:\x` and `\\?\UNC\server\x` becomes `\\server\x`.
/// Any other text stays as it is.
fn strip_verbatim_prefix(path: &str) -> String {
    if let Some(rest) = path.strip_prefix(VERBATIM_UNC_PREFIX) {
        return format!("{UNC_PREFIX}{rest}");
    }
    match path.strip_prefix(VERBATIM_PREFIX) {
        Some(rest) if has_drive_letter(rest) => rest.to_owned(),
        _ => path.to_owned(),
    }
}

fn has_drive_letter(path: &str) -> bool {
    let mut characters = path.chars();
    characters
        .next()
        .is_some_and(|letter| letter.is_ascii_alphabetic())
        && characters.next() == Some(':')
}

#[cfg(test)]
#[path = "claude_config.tests.rs"]
mod tests;
