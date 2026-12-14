// SPDX-License-Identifier: AGPL-3.0-or-later

//! Link rules: the name that a `not_carried` link keeps is stored (a schedule
//! maker) and shown (the import result), so it follows the agent name rule.

use agent_domain::value_objects::DisplayName;
use backup_domain::{Link, Maker, OfficeDocument, Refusal, Target};

use super::names::record_of;
use super::projects::name_reason;

/// # Errors
/// The `Refusal` of the first `not_carried` name that the office would refuse
/// as an agent name.
pub fn check(document: &OfficeDocument) -> Result<(), Refusal> {
    for (index, agent) in document.agents.iter().enumerate() {
        check_link("agents", index, "parent", &agent.parent)?;
    }
    for (index, schedule) in document.schedules.iter().enumerate() {
        let target = match &schedule.target {
            Target::Agent(link) => link,
            Target::NewTemp(temp) => &temp.parent,
        };
        check_link("schedules", index, "target", target)?;
        if let Maker::Agent(maker) = &schedule.maker {
            check_link("schedules", index, "maker", maker)?;
        }
    }
    for (index, card) in document.cards.iter().enumerate() {
        check_link("cards", index, "assignee", &card.assignee)?;
    }
    for (index, session) in document.task_sessions.iter().enumerate() {
        check_link("task_sessions", index, "agent", &session.agent)?;
    }
    Ok(())
}

fn check_link(section: &str, index: usize, field: &str, link: &Link) -> Result<(), Refusal> {
    let Link::NotCarried(name) = link else {
        return Ok(());
    };
    DisplayName::parse("agent name", name)
        .map(|_| ())
        .map_err(|error| Refusal::new(record_of(section, index), field, name_reason(&error)))
}
