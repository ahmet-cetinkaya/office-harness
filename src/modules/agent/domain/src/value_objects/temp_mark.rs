// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{Actor, AgentId, ScheduleId};

use super::Objective;

const USER: &str = "user";
const OFFICE: &str = "office";
const SCHEDULE_PREFIX: &str = "schedule:";

/// What makes an agent a temp: the objective it was made for and who made it
/// (0020 D1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TempMark {
    pub objective: Objective,
    pub creator: Actor,
    /// The schedule's name at the run that made the temp; set only when the
    /// creator is a schedule (0034 D7).
    pub creator_label: Option<String>,
    /// The name of the agent that made that schedule, as it was at the make;
    /// `None` when the person made it (0035).
    pub creator_maker: Option<String>,
}

/// The creator as text: `user`, `office`, `schedule:<id>`, or the agent id.
#[must_use]
pub fn creator_text(creator: Actor) -> String {
    match creator {
        Actor::User => USER.to_owned(),
        Actor::Office => OFFICE.to_owned(),
        Actor::Agent(agent_id) => agent_id.to_string(),
        Actor::Schedule(schedule_id) => format!("{SCHEDULE_PREFIX}{schedule_id}"),
    }
}

/// The creator from its text; `None` for text that is none of those.
#[must_use]
pub fn parse_creator(text: &str) -> Option<Actor> {
    match text {
        USER => Some(Actor::User),
        OFFICE => Some(Actor::Office),
        other => match other.strip_prefix(SCHEDULE_PREFIX) {
            Some(id) => id.parse::<ScheduleId>().ok().map(Actor::Schedule),
            None => AgentId::from_uuid_text(other).map(Actor::Agent),
        },
    }
}

#[cfg(test)]
#[path = "temp_mark.tests.rs"]
mod tests;
