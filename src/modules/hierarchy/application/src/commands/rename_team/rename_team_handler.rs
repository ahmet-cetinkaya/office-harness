// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use hierarchy_domain::entities::TeamId;
use hierarchy_domain::value_objects::TeamName;
use hierarchy_domain::{HierarchyError, Team};
use kernel::NameRule;
use thiserror::Error;

use crate::common::errors::HierarchyApplicationError;
use crate::common::interfaces::{HierarchyStore, TeamNameStore};

/// What `team.rename` carries. `expected_name` is the name the window
/// showed when the field opened (0040 D2).
#[derive(Debug, Clone)]
pub struct RenameTeamRequest {
    pub team_id: TeamId,
    pub name: String,
    pub expected_name: String,
}

/// Why a team rename changed nothing.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum TeamRenameRefusal {
    /// The new name breaks the name rule (0040 D3).
    #[error("{message}")]
    Name { rule: NameRule, message: String },
    /// The name changed after the window showed it.
    #[error("the team is now named {current}")]
    Stale { current: String },
    #[error(transparent)]
    Other(#[from] HierarchyApplicationError),
}

/// Renames a team (`team.rename`, 0040 FR-005).
pub struct RenameTeamHandler {
    store: Arc<dyn HierarchyStore>,
    names: Arc<dyn TeamNameStore>,
}

impl RenameTeamHandler {
    #[must_use]
    pub fn new(store: Arc<dyn HierarchyStore>, names: Arc<dyn TeamNameStore>) -> Self {
        Self { store, names }
    }

    /// # Errors
    /// `Name` for an empty, long, or taken name; `Stale` when the stored
    /// name is not `expected_name`; `Other` for a gone team or a storage
    /// failure.
    pub fn handle(&self, request: &RenameTeamRequest) -> Result<Team, TeamRenameRefusal> {
        // The exclusion covers the taken check and the write, so two
        // renames cannot both take one name.
        let tree = self.store.tree_exclusion();
        let team = self
            .store
            .snapshot()?
            .teams
            .into_iter()
            .find(|team| team.id() == request.team_id)
            .ok_or_else(|| {
                HierarchyApplicationError::NotFound("the team does not exist".to_owned())
            })?;
        if team.name().display() != request.expected_name {
            return Err(TeamRenameRefusal::Stale {
                current: team.name().display().to_owned(),
            });
        }
        let name = TeamName::parse(&request.name).map_err(name_refusal)?;
        let is_own_name = name.key() == team.name().key();
        if !is_own_name && self.store.team_name_taken(name.key())? {
            return Err(TeamRenameRefusal::Name {
                rule: NameRule::Taken,
                message: format!("a team named {} already exists", name.display()),
            });
        }
        self.names.rename_team_held(&tree, team.id(), &name)?;
        Ok(Team::stored(
            team.id(),
            name,
            team.project_id(),
            team.lead_agent_id(),
            team.created_at(),
        ))
    }
}

fn name_refusal(error: HierarchyError) -> TeamRenameRefusal {
    let rule = match &error {
        HierarchyError::Empty { .. } => NameRule::Empty,
        HierarchyError::TooLong { .. } => NameRule::TooLong,
        _ => return TeamRenameRefusal::Other(error.into()),
    };
    TeamRenameRefusal::Name {
        rule,
        message: error.to_string(),
    }
}

#[cfg(test)]
#[path = "rename_team_handler.tests.rs"]
mod tests;
