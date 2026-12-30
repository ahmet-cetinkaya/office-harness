// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the person is told after an import completes (FR-008): the counts,
//! and everything that did not come or came in a different state. It is built
//! from the file's records and the write outcome, and it is serialized to one
//! text that the desktop core reads back whole. Every text of the file goes
//! through `visible_text` (0016/FR-009).

use backup_domain::{
    Agent, Counts, HoldSetter, Link, Maker, OfficeDocument, Schedule, Target, count_nameless,
};
use kernel::visible_text;
use serde::{Deserialize, Serialize};

use crate::error::BackupError;
use crate::ports::WriteOutcome;
use crate::preview::PreviewMemory;

/// The off reason of a schedule whose every link came with the file.
const IMPORTED_REASON: &str = "imported";

const ROLE_ASSIGNEE: &str = "assignee";
const ROLE_AGENT: &str = "agent";
const ROLE_TARGET: &str = "target";
const ROLE_PARENT: &str = "parent";
const ROLE_MAKER: &str = "maker";

/// The card data that the file never holds (0090/D17).
const CARD_DATA_NOT_CARRIED: [&str; 3] = ["comments", "activity", "attachments"];

const LEFT_START_AGENTS: &str =
    "Start the agents you need. Every agent is stopped and starts a new session.";
const LEFT_CREATE_SECRETS: &str =
    "Create the secrets again and grant them to the agents. No secret and no grant came.";
const LEFT_TURN_ON_SWITCHES: &str = "Turn on \"Agents may change the office structure\" and, \
     for a CEO, \"Keep this CEO awake\" if you want them. Both are off after an import.";
const LEFT_SET_WHAT_THE_FILE_LACKS: &str = "Set the personas, changed system prompts, \
     Expert mode, the CEO guide, the agent language, the limits of agents for structure \
     changes and memory writes, and search by meaning again if you changed them. They are not \
     in the file.";
const LEFT_REPLACE_PLACEHOLDERS: &str =
    "Replace each [secret] placeholder in the texts with the name of a secret.";
const LEFT_SET_ENVIRONMENT: &str =
    "Set a value for each environment variable that came without one.";
const LEFT_SWITCH_ON_SCHEDULES: &str =
    "Check each schedule, then switch it on. Every schedule came in off.";
const LEFT_EDIT_SCHEDULES: &str =
    "Edit each schedule that lost its target or parent before you switch it on.";
const LEFT_RELEASE_HOLDS: &str = "Release the holds that you do not want to keep.";
const LEFT_CHECK_LINKS: &str =
    "Check the cards, task sessions, and schedules that came without a link.";
const LEFT_RESTART_FOR_HOLDS: &str =
    "Restart the server: the imported holds could not be loaded and apply from the next start.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportResult {
    pub counts: Counts,
    pub memory: PreviewMemory,
    pub placeholders_nameless: u64,
    pub environment_variables_without_value: Vec<AgentEnvironment>,
    pub schedules_off: Vec<ScheduleOff>,
    pub links_not_carried: LinksNotCarried,
    pub agents_held: Vec<AgentHeld>,
    pub holds_in_force: bool,
    pub secrets_not_carried: bool,
    pub card_data_not_carried: Vec<String>,
    pub left_to_do: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentEnvironment {
    pub agent: String,
    pub names: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduleOff {
    pub name: String,
    pub reason: String,
}

/// One link that the file marks "not carried": the record that lost it, the
/// role of the link, and the name that the office showed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotCarriedLink {
    pub record: String,
    pub role: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinksNotCarried {
    pub cards: Vec<NotCarriedLink>,
    pub task_sessions: Vec<NotCarriedLink>,
    /// One entry for each missing link, so a schedule that lost its target
    /// and its maker has two.
    pub schedules: Vec<NotCarriedLink>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentHeld {
    pub agent: String,
    pub holds: Vec<HeldBy>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeldBy {
    pub set_by: String,
    pub reason: Option<String>,
}

impl ImportResult {
    /// # Errors
    /// `Storage` when the placeholders of the file cannot be counted.
    pub fn of(document: &OfficeDocument, outcome: &WriteOutcome) -> Result<Self, BackupError> {
        let placeholders_nameless = count_nameless(document)? as u64;
        let environment_variables_without_value = environment_without_value(&document.agents);
        let schedules_off = schedules_off(&document.schedules, &outcome.schedule_off_reasons);
        let links_not_carried = links_not_carried(document);
        let agents_held = agents_held(&document.agents);
        let mut result = Self {
            counts: outcome.counts.clone(),
            memory: PreviewMemory {
                pinned_titles: outcome.pinned_titles.clone(),
            },
            placeholders_nameless,
            environment_variables_without_value,
            schedules_off,
            links_not_carried,
            agents_held,
            holds_in_force: outcome.holds_in_force,
            secrets_not_carried: true,
            card_data_not_carried: CARD_DATA_NOT_CARRIED.map(str::to_owned).to_vec(),
            left_to_do: Vec::new(),
        };
        result.left_to_do = result.what_is_left_to_do();
        Ok(result)
    }

    fn what_is_left_to_do(&self) -> Vec<String> {
        let has_schedules_to_edit = self
            .schedules_off
            .iter()
            .any(|schedule| needs_edit(&schedule.reason));
        [
            (self.counts.agents > 0, LEFT_START_AGENTS),
            (true, LEFT_CREATE_SECRETS),
            (true, LEFT_TURN_ON_SWITCHES),
            (true, LEFT_SET_WHAT_THE_FILE_LACKS),
            (self.placeholders_nameless > 0, LEFT_REPLACE_PLACEHOLDERS),
            (
                !self.environment_variables_without_value.is_empty(),
                LEFT_SET_ENVIRONMENT,
            ),
            (self.counts.schedules > 0, LEFT_SWITCH_ON_SCHEDULES),
            (has_schedules_to_edit, LEFT_EDIT_SCHEDULES),
            (!self.agents_held.is_empty(), LEFT_RELEASE_HOLDS),
            (has_any(&self.links_not_carried), LEFT_CHECK_LINKS),
            (!self.holds_in_force, LEFT_RESTART_FOR_HOLDS),
        ]
        .into_iter()
        .filter(|(applies, _)| *applies)
        .map(|(_, text)| text.to_owned())
        .collect()
    }

    /// The whole result as one text.
    ///
    /// # Errors
    /// `Storage` when the result cannot be written as text.
    pub fn to_text(&self) -> Result<String, BackupError> {
        serde_json::to_string(self)
            .map_err(|_| BackupError::Storage("the result could not be written".to_owned()))
    }
}

fn environment_without_value(agents: &[Agent]) -> Vec<AgentEnvironment> {
    agents
        .iter()
        .filter(|agent| !agent.env_names.is_empty())
        .map(|agent| AgentEnvironment {
            agent: visible_text(&agent.name),
            names: agent
                .env_names
                .iter()
                .map(|name| visible_text(name))
                .collect(),
        })
        .collect()
}

fn schedules_off(schedules: &[Schedule], reasons: &[String]) -> Vec<ScheduleOff> {
    schedules
        .iter()
        .zip(reasons)
        .filter(|(_, reason)| reason.as_str() != IMPORTED_REASON)
        .map(|(schedule, reason)| ScheduleOff {
            name: visible_text(&schedule.name),
            reason: reason.clone(),
        })
        .collect()
}

fn links_not_carried(document: &OfficeDocument) -> LinksNotCarried {
    LinksNotCarried {
        cards: document
            .cards
            .iter()
            .filter_map(|card| not_carried(&card.title, ROLE_ASSIGNEE, &card.assignee))
            .collect(),
        task_sessions: document
            .task_sessions
            .iter()
            .filter_map(|session| not_carried(&session.session_name, ROLE_AGENT, &session.agent))
            .collect(),
        schedules: document
            .schedules
            .iter()
            .flat_map(schedule_links_not_carried)
            .collect(),
    }
}

fn schedule_links_not_carried(schedule: &Schedule) -> Vec<NotCarriedLink> {
    let place = match &schedule.target {
        Target::Agent(link) => not_carried(&schedule.name, ROLE_TARGET, link),
        Target::NewTemp(template) => not_carried(&schedule.name, ROLE_PARENT, &template.parent),
    };
    let maker = match &schedule.maker {
        Maker::Agent(link) => not_carried(&schedule.name, ROLE_MAKER, link),
        Maker::Person(_) => None,
    };
    place.into_iter().chain(maker).collect()
}

fn not_carried(record: &str, role: &str, link: &Link) -> Option<NotCarriedLink> {
    let Link::NotCarried(name) = link else {
        return None;
    };
    Some(NotCarriedLink {
        record: visible_text(record),
        role: role.to_owned(),
        name: visible_text(name),
    })
}

fn agents_held(agents: &[Agent]) -> Vec<AgentHeld> {
    agents
        .iter()
        .filter(|agent| !agent.holds.is_empty())
        .map(|agent| AgentHeld {
            agent: visible_text(&agent.name),
            holds: agent
                .holds
                .iter()
                .map(|hold| HeldBy {
                    set_by: match hold.set_by {
                        HoldSetter::Person => "person",
                        HoldSetter::Office => "office",
                    }
                    .to_owned(),
                    reason: hold.reason.as_deref().map(visible_text),
                })
                .collect(),
        })
        .collect()
}

/// A schedule whose target or parent is gone needs an edit before a switch
/// on (0025/FR-010, 0034/FR-006).
fn needs_edit(reason: &str) -> bool {
    matches!(reason, "target_deleted" | "parent_removed")
}

fn has_any(links: &LinksNotCarried) -> bool {
    !(links.cards.is_empty() && links.task_sessions.is_empty() && links.schedules.is_empty())
}

#[cfg(test)]
#[path = "import_result.tests.rs"]
mod tests;
