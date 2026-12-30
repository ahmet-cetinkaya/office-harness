// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;

use kernel::Timestamp;

use crate::links::link_key;
use crate::{MemoryId, Scope};

/// Where a link leads (0119/FR-002).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkTarget {
    Entry(MemoryId),
    /// The entry that holds the link.
    Itself,
    Missing,
}

/// A title that an active entry had in a kept earlier version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EarlierTitle {
    pub entry_id: MemoryId,
    pub title: String,
    /// When the next version took another title.
    pub given_up_at: Timestamp,
}

/// Finds the target of a link by its title. It leads into the memory of the
/// entry that holds it and, from a team, into that of its project, so whoever
/// may read the entry may read the target.
#[derive(Debug, Default)]
pub struct LinkTargets {
    titles: HashMap<Scope, Titles>,
    /// The project of each team that has one.
    project_of: HashMap<Scope, Scope>,
}

#[derive(Debug, Default)]
struct Titles {
    now: HashMap<String, MemoryId>,
    earlier: HashMap<String, (Timestamp, MemoryId)>,
}

impl LinkTargets {
    #[must_use]
    pub fn new(project_of: HashMap<Scope, Scope>) -> Self {
        Self {
            titles: HashMap::new(),
            project_of,
        }
    }

    /// Takes in the title that an active entry has now.
    pub fn add_title(&mut self, scope: &Scope, title: &str, entry_id: MemoryId) {
        self.titles_of(scope).now.insert(link_key(title), entry_id);
    }

    /// Takes in a title that an active entry of the scope had. Among several
    /// entries, the one that gave it up last counts.
    pub fn add_earlier_title(&mut self, scope: &Scope, earlier: &EarlierTitle) {
        let holder = (earlier.given_up_at, earlier.entry_id);
        self.titles_of(scope)
            .earlier
            .entry(link_key(&earlier.title))
            .and_modify(|last| *last = holder.max(*last))
            .or_insert(holder);
    }

    /// The target of the link with this key in an entry.
    #[must_use]
    pub fn target(&self, (holder, scope): (MemoryId, &Scope), key: &str) -> LinkTarget {
        match self.entry_titled(scope, key) {
            Some(found) if found == holder => LinkTarget::Itself,
            Some(found) => LinkTarget::Entry(found),
            None => LinkTarget::Missing,
        }
    }

    /// Every title of now comes before every earlier one, because the person
    /// sees only those of now.
    fn entry_titled(&self, scope: &Scope, key: &str) -> Option<MemoryId> {
        let in_reach = || {
            [Some(scope), self.project_of.get(scope)]
                .into_iter()
                .flatten()
                .filter_map(|scope| self.titles.get(scope))
        };
        in_reach()
            .find_map(|titles| titles.now.get(key).copied())
            .or_else(|| {
                in_reach().find_map(|titles| titles.earlier.get(key).map(|(_, holder)| *holder))
            })
    }

    fn titles_of(&mut self, scope: &Scope) -> &mut Titles {
        self.titles.entry(scope.clone()).or_default()
    }
}

#[cfg(test)]
#[path = "link_targets.tests.rs"]
mod tests;
