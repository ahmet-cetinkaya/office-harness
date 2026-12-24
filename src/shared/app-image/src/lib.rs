// SPDX-License-Identifier: AGPL-3.0-or-later

//! The environment of a program that an `AppImage` starts but does not hold.
//! The start scripts of an `AppImage` point about 20 variables at its own
//! folder, for its own libraries. A browser or a CLI of the person that
//! inherits them loads libraries that do not fit it, and can end at once.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

/// Names the folder of the `AppImage`; its runtime sets it at each start.
pub const FOLDER_VARIABLE: &str = "APPDIR";

/// What the start scripts set without a path into the folder, so only the name
/// tells it. They replace the `GTK_THEME` of the person, which is lost before
/// the first line of the program runs.
const NAMED_VARIABLES: [&str; 5] = [
    "APPIMAGE",
    "ARGV0",
    "OWD",
    "GTK_THEME",
    "PYTHONDONTWRITEBYTECODE",
];
const NAMED_PREFIX: &str = "APPIMAGE_";

const DATA_FOLDERS_VARIABLE: &str = "XDG_DATA_DIRS";
/// The start scripts put this folder between their own folders and those of
/// the person.
const ADDED_DATA_FOLDER: &str = "/usr/share";

/// The `AppImage` that a process runs from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppImage {
    /// The folder as the runtime named it and, when it lies behind a symlink,
    /// the real one: the start scripts write some values with each of them.
    folders: Vec<PathBuf>,
}

impl AppImage {
    /// The `AppImage` of this process, if it runs from one.
    #[must_use]
    pub fn of_this_process() -> Option<Self> {
        Self::named_by(std::env::var_os(FOLDER_VARIABLE))
    }

    /// The `AppImage` of a process that has this value of `FOLDER_VARIABLE`.
    /// Only Linux runs one: elsewhere the variable is the person's own.
    #[must_use]
    pub fn named_by(folder: Option<impl Into<PathBuf>>) -> Option<Self> {
        folder
            .filter(|_| cfg!(target_os = "linux"))
            .and_then(Self::at)
    }

    /// The `AppImage` in this folder. An empty or relative path and the root
    /// folder name none.
    #[must_use]
    pub fn at(folder: impl Into<PathBuf>) -> Option<Self> {
        let folder = folder.into();
        if !folder.has_root() || folder.parent().is_none() {
            return None;
        }
        let real = folder.canonicalize().ok().filter(|real| *real != folder);
        Some(Self {
            folders: std::iter::once(folder).chain(real).collect(),
        })
    }

    /// The part of a variable that is not from the `AppImage`: the same value
    /// when it holds no path into the folder, a shorter list when some of its
    /// paths do, and `None` when nothing is left.
    #[must_use]
    pub fn outside_value(&self, name: &OsStr, value: &OsStr) -> Option<OsString> {
        if is_named_variable(name) {
            return None;
        }
        let paths: Vec<PathBuf> = std::env::split_paths(value).collect();
        let Some(last_own) = paths.iter().rposition(|path| self.holds(path)) else {
            return Some(value.to_owned());
        };
        let added = (name == DATA_FOLDERS_VARIABLE).then_some(last_own + 1);
        let outside = paths.iter().enumerate().filter(|(index, path)| {
            let is_added = added == Some(*index) && path.as_path() == Path::new(ADDED_DATA_FOLDER);
            !self.holds(path) && !is_added && !path.as_os_str().is_empty()
        });
        std::env::join_paths(outside.map(|(_, path)| path))
            .ok()
            .filter(|value| !value.is_empty())
    }

    /// What must change in `environment` for a program outside the
    /// `AppImage`: the new value of a variable, or `None` to remove it.
    #[must_use]
    pub fn changes_for_outside(
        &self,
        environment: impl IntoIterator<Item = (OsString, OsString)>,
    ) -> Vec<(OsString, Option<OsString>)> {
        environment
            .into_iter()
            .filter_map(|(name, value)| {
                let outside = self.outside_value(&name, &value);
                (outside.as_ref() != Some(&value)).then_some((name, outside))
            })
            .collect()
    }

    fn holds(&self, path: &Path) -> bool {
        self.folders.iter().any(|folder| path.starts_with(folder))
    }
}

fn is_named_variable(name: &OsStr) -> bool {
    name.to_str()
        .is_some_and(|name| NAMED_VARIABLES.contains(&name) || name.starts_with(NAMED_PREFIX))
}

#[cfg(test)]
#[path = "lib.tests.rs"]
mod tests;
