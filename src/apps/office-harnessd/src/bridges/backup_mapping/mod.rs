// SPDX-License-Identifier: AGPL-3.0-or-later

//! Maps the rows that each module's backup store reads and writes to the
//! records of the export file, and back. The stores never name a
//! `backup-domain` type (boundary rule 3), so the host owns this mapping.

pub mod agents;
pub mod cards;
pub mod hierarchy;
pub mod memory;
pub mod schedules;
pub mod templates;

use std::collections::HashMap;

use backup_domain::Link;
use kernel::AgentId;

/// Export side: the file ref of every stored row that the file carries, and
/// the shown name of every agent that it does not carry (a temp), so a link
/// to it becomes `not_carried` with that name.
#[derive(Debug, Default)]
pub struct ExportRefs {
    pub projects: HashMap<String, String>,
    pub agents: HashMap<String, String>,
    pub teams: HashMap<String, String>,
    pub not_carried_agent_names: HashMap<String, String>,
}

/// The name a link shows when the office no longer holds what it named and
/// the row keeps no name of its own.
pub const DELETED_AGENT_NAME: &str = "a deleted agent";
pub const DELETED_TEAM_NAME: &str = "a deleted team";

impl ExportRefs {
    /// The link to an agent: a ref when the file carries it, `not_carried`
    /// with its shown name when it is a temp, and otherwise `not_carried`
    /// with the name the row kept (`kept_name`) or the deleted-agent text.
    #[must_use]
    pub fn agent_link(&self, agent_id: Option<&str>, kept_name: Option<&str>) -> Link {
        let Some(agent_id) = agent_id else {
            return Link::None;
        };
        if let Some(reference) = self.agents.get(agent_id) {
            return Link::Ref(reference.clone());
        }
        let shown_name = self
            .not_carried_agent_names
            .get(agent_id)
            .map(String::as_str)
            .or(kept_name.filter(|name| !name.trim().is_empty()))
            .unwrap_or(DELETED_AGENT_NAME);
        Link::NotCarried(shown_name.to_owned())
    }
}

/// Import side: the new id of every ref of the file. Built once before the
/// first write, so every store gets rows that already carry their new ids.
#[derive(Debug, Default)]
pub struct ImportIds {
    pub projects: HashMap<String, String>,
    pub agents: HashMap<String, String>,
    pub teams: HashMap<String, String>,
}

impl ImportIds {
    /// The stored agent id for a link. A `not_carried` link gets a fresh id
    /// that matches no row, because the column needs an id (plan D8).
    #[must_use]
    pub fn agent_id_for(&self, link: &Link) -> Option<String> {
        match link {
            Link::None => None,
            Link::Ref(reference) => self.agents.get(reference).cloned(),
            Link::NotCarried(_) => Some(AgentId::generate().to_string()),
        }
    }
}

#[cfg(test)]
#[path = "mod.tests.rs"]
mod tests;
