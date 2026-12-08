// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::AgentId;

/// Who made a schedule: the person, or an agent. The id decides every check
/// of ownership; the name is the one the agent had at the make and is shown
/// as text only. A schedule made before agents could make one has the person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Actor {
    Person,
    Agent { id: AgentId, name: String },
}

/// Who made the last change of a schedule. An agent is kept by its id and the
/// name it had at the change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Changer {
    Person,
    Agent { id: AgentId, name: String },
    Office,
}

impl Actor {
    /// The id of the agent; only an agent has one.
    #[must_use]
    pub const fn agent_id(&self) -> Option<AgentId> {
        match self {
            Self::Agent { id, .. } => Some(*id),
            Self::Person => None,
        }
    }

    /// The name the agent had at the make; only an agent has one.
    #[must_use]
    pub fn agent_name(&self) -> Option<&str> {
        match self {
            Self::Agent { name, .. } => Some(name),
            Self::Person => None,
        }
    }

    /// The changer that this actor is when it makes a change.
    #[must_use]
    pub fn as_changer(&self) -> Changer {
        match self {
            Self::Person => Changer::Person,
            Self::Agent { id, name } => Changer::Agent {
                id: *id,
                name: name.clone(),
            },
        }
    }
}
