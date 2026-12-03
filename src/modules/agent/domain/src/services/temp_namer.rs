// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashSet;

use crate::errors::AgentError;
use crate::value_objects::DisplayName;

/// The longest agent name (the rule of `DisplayName`).
const NAME_MAX_CHARACTERS: usize = 64;

/// The name of a scheduled temp: the schedule's name, cut where needed, a
/// space, and the lowest whole number from 1 that no existing agent name uses
/// (0034 FR-002). Names are compared without regard to case, as the unique
/// index does. A number a temp returned by ending is free again.
///
/// # Errors
/// `Empty` when `base` is blank.
pub fn temp_name<'a>(
    base: &str,
    existing_names: impl IntoIterator<Item = &'a str>,
) -> Result<DisplayName, AgentError> {
    let taken: HashSet<String> = existing_names.into_iter().map(str::to_lowercase).collect();
    let base = base.trim();
    if base.is_empty() {
        return Err(AgentError::Empty {
            field: "agent name",
        });
    }
    let mut number = 1;
    loop {
        let candidate = numbered(base, number);
        if !taken.contains(&candidate.to_lowercase()) {
            return DisplayName::parse("agent name", &candidate);
        }
        number += 1;
    }
}

/// `base`, cut so the whole name fits, a space, and `number`.
fn numbered(base: &str, number: u32) -> String {
    let suffix = format!(" {number}");
    let room = NAME_MAX_CHARACTERS.saturating_sub(suffix.chars().count());
    let cut: String = base.chars().take(room).collect();
    format!("{}{suffix}", cut.trim_end())
}

#[cfg(test)]
#[path = "temp_namer.tests.rs"]
mod tests;
