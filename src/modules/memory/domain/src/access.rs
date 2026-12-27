// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::{Scope, ScopeKind};

/// Where an agent stands when its request arrives (0100 Terms). The host
/// reads it from the tree, never from the request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    /// A CEO reads every project and every team that is not archived.
    Ceo { scopes: Vec<Scope> },
    /// Any other agent: the team that it leads or is in, for a temp that of
    /// the agents above it, and the project of that team, or its own project
    /// without a team.
    Agent {
        team: Option<Scope>,
        project: Option<Scope>,
        is_temp: bool,
    },
}

/// The scope that a request names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScopeChoice {
    /// The team or the project of the caller.
    Own(ScopeKind),
    Named(Scope),
}

/// Why a request has no scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaceFault {
    /// The caller has no team, or no project.
    Lacks(ScopeKind),
    /// Outside the reach, or it does not exist: the caller cannot tell which.
    Unknown,
    /// A CEO names the scope of a write.
    NotNamed,
}

/// What becomes of a write of an agent (0100, table Access).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteWay {
    AtOnce,
    ForThePerson,
}

impl Place {
    /// The scopes that the agent may read.
    #[must_use]
    pub fn reach(&self) -> Vec<Scope> {
        match self {
            Self::Ceo { scopes } => scopes.clone(),
            Self::Agent { team, project, .. } => team.iter().chain(project).cloned().collect(),
        }
    }

    #[must_use]
    pub fn reaches(&self, scope: &Scope) -> bool {
        match self {
            Self::Ceo { scopes } => scopes.contains(scope),
            Self::Agent { team, project, .. } => {
                team.as_ref() == Some(scope) || project.as_ref() == Some(scope)
            }
        }
    }

    /// The scope that `choice` means for this agent.
    ///
    /// # Errors
    /// The agent has no such scope in its reach.
    pub fn scope_of(&self, choice: &ScopeChoice) -> Result<Scope, PlaceFault> {
        match (choice, self) {
            (ScopeChoice::Named(scope), _) if self.reaches(scope) => Ok(scope.clone()),
            (ScopeChoice::Named(_), _) => Err(PlaceFault::Unknown),
            (ScopeChoice::Own(_), Self::Ceo { .. }) => Err(PlaceFault::NotNamed),
            (ScopeChoice::Own(kind), Self::Agent { team, project, .. }) => match kind {
                ScopeKind::Team => team,
                ScopeKind::Project => project,
            }
            .clone()
            .ok_or(PlaceFault::Lacks(*kind)),
        }
    }

    /// The scope of a write that names none: the team, or the project of an
    /// agent without a team.
    ///
    /// # Errors
    /// The agent has neither, or it is a CEO.
    pub fn default_scope(&self) -> Result<Scope, PlaceFault> {
        match self {
            Self::Ceo { .. } => Err(PlaceFault::NotNamed),
            Self::Agent { team, project, .. } => team
                .as_ref()
                .or(project.as_ref())
                .cloned()
                .ok_or(PlaceFault::Lacks(ScopeKind::Project)),
        }
    }

    /// What becomes of a write to `scope`, which is in the reach: only a lead
    /// or a member of a team writes at once, and only for that team.
    #[must_use]
    pub fn write_way(&self, scope: &Scope) -> WriteWay {
        match self {
            Self::Agent {
                team: Some(team),
                is_temp: false,
                ..
            } if team == scope => WriteWay::AtOnce,
            _ => WriteWay::ForThePerson,
        }
    }
}

#[cfg(test)]
#[path = "access.tests.rs"]
mod tests;
