// SPDX-License-Identifier: AGPL-3.0-or-later

/// What a Windows batch script cannot receive safely, besides the characters
/// that no system takes in a name. A start there refuses them.
const UNSAFE_ON_WINDOWS: [char; 9] = ['%', '!', '&', '|', '<', '>', '^', '(', ')'];

/// Whether `name` can stand in a command as one plain word: the name of a
/// model or a level (0103/FR-004).
#[must_use]
pub fn is_plain_name(name: &str, is_windows: bool) -> bool {
    let is_refused = |character: char| {
        character.is_whitespace()
            || character.is_control()
            || matches!(character, '"' | '\'' | '\\')
            || (is_windows && UNSAFE_ON_WINDOWS.contains(&character))
    };
    !name.is_empty() && !name.starts_with('-') && !name.contains(is_refused)
}

#[cfg(test)]
#[path = "model_names.tests.rs"]
mod tests;
