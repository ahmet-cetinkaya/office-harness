// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::errors::AgentError;

/// Where an agent stands. A new agent that never ran is `Stopped`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentStatus {
    Starting,
    Working,
    WaitingForInput,
    Exited,
    Failed,
    Stopped,
    Interrupted,
    /// Put to sleep after the idle time (0018): the session is kept, no
    /// CLI runs.
    Asleep,
}

impl AgentStatus {
    pub const ALL: [Self; 8] = [
        Self::Starting,
        Self::Working,
        Self::WaitingForInput,
        Self::Exited,
        Self::Failed,
        Self::Stopped,
        Self::Interrupted,
        Self::Asleep,
    ];

    /// Statuses of an agent that has a live session.
    pub const RUNNING: [Self; 3] = [Self::Starting, Self::Working, Self::WaitingForInput];

    #[must_use]
    pub fn is_running(self) -> bool {
        Self::RUNNING.contains(&self)
    }

    /// Statuses in which the command, the working folder, and the project
    /// cannot change: a start is under way or a session lives, and a sleeping
    /// agent can be woken by a schedule without the person (0037).
    pub const LOCKS_DEFINITION: [Self; 4] = [
        Self::Starting,
        Self::Working,
        Self::WaitingForInput,
        Self::Asleep,
    ];

    #[must_use]
    pub fn locks_definition(self) -> bool {
        Self::LOCKS_DEFINITION.contains(&self)
    }

    /// The stored and wire name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Starting => "starting",
            Self::Working => "working",
            Self::WaitingForInput => "waiting_for_input",
            Self::Exited => "exited",
            Self::Failed => "failed",
            Self::Stopped => "stopped",
            Self::Interrupted => "interrupted",
            Self::Asleep => "asleep",
        }
    }
}

impl fmt::Display for AgentStatus {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for AgentStatus {
    type Err = AgentError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|status| status.as_str() == text)
            .ok_or_else(|| AgentError::UnknownStatus(text.to_owned()))
    }
}

#[cfg(test)]
#[path = "agent_status.tests.rs"]
mod tests;
