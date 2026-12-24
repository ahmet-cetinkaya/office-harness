// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the office tells a session about a briefing that it may already hold
//! (0106/FR-001): only the parts that changed, when the office knows them and
//! saying only them is shorter.

use super::fit::{Briefing, BriefingPart, PartName};

const CHANGE_LEAD: &str = "The office changed what you were told";
const REPLACES_PARTS: &str = "What follows replaces what you were told before about these.";
/// Stands before a whole briefing for a session that may hold another one.
/// ASCII, so its length in bytes is its length in characters.
pub(super) const REPLACING_LEAD: &str =
    "The office changed what you were told. What follows replaces all that you were told before.\n";
const REMOVED_PART: &str = "none any more.";

/// What a session holds of what the office told the agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Holding<'a> {
    /// A new session.
    Nothing,
    /// The session got this briefing.
    Given {
        text: &'a str,
        parts: &'a [BriefingPart],
    },
    /// The session may hold a briefing that the office does not know.
    Other,
}

/// The text for one session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Telling {
    /// The whole briefing, with the sentence that it replaces what was said
    /// before when the session may hold something.
    Whole(String),
    /// Only what changed.
    Note(String),
    /// The session already holds it.
    Nothing,
}

#[must_use]
pub fn telling(current: &Briefing, holding: Holding<'_>) -> Telling {
    match holding {
        Holding::Nothing => Telling::Whole(current.text.clone()),
        Holding::Other => replacing_whole(current),
        Holding::Given { text, .. } if text == current.text => Telling::Nothing,
        Holding::Given { parts, .. } => change_note(current, parts)
            .filter(|note| note.chars().count() < current.text.chars().count())
            .map_or_else(|| replacing_whole(current), Telling::Note),
    }
}

fn replacing_whole(current: &Briefing) -> Telling {
    Telling::Whole(format!("{REPLACING_LEAD}{}", current.text))
}

/// `None` when the office does not know the given parts, or when no part
/// differs although the text does.
fn change_note(current: &Briefing, given: &[BriefingPart]) -> Option<String> {
    if given.is_empty() {
        return None;
    }
    let changed: Vec<&BriefingPart> = current
        .parts
        .iter()
        .filter(|part| !given.contains(part))
        .collect();
    let removed: Vec<PartName> = given
        .iter()
        .map(|part| part.name)
        .filter(|name| current.parts.iter().all(|part| part.name != *name))
        .collect();
    if changed.is_empty() && removed.is_empty() {
        return None;
    }
    let names: Vec<&str> = changed
        .iter()
        .map(|part| part.name)
        .chain(removed.iter().copied())
        .map(PartName::label)
        .collect();
    let lead = format!("{CHANGE_LEAD} ({}). {REPLACES_PARTS}", names.join(", "));
    let lines: Vec<String> = std::iter::once(lead)
        .chain(changed.iter().map(|part| part.text.clone()))
        .chain(
            removed
                .iter()
                .map(|name| format!("{}: {REMOVED_PART}", name.label())),
        )
        .collect();
    Some(lines.join("\n"))
}

#[cfg(test)]
#[path = "note.tests.rs"]
mod tests;
