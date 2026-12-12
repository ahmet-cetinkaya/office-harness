// SPDX-License-Identifier: AGPL-3.0-or-later

/// A project that cannot be deleted because agents or teams still use it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectInUse {
    pub project: String,
    pub agents: Vec<String>,
    pub teams: Vec<String>,
}

impl std::fmt::Display for ProjectInUse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let users: Vec<String> = [("agents", &self.agents), ("teams", &self.teams)]
            .into_iter()
            .filter(|(_, names)| !names.is_empty())
            .map(|(kind, names)| format!("the {kind} {}", names.join(", ")))
            .collect();
        write!(
            f,
            "project {} is still used by {}",
            self.project,
            users.join(" and ")
        )
    }
}

impl std::error::Error for ProjectInUse {}
