// SPDX-License-Identifier: AGPL-3.0-or-later

//! Team rules: the name rule, and the lead of each team. The lead must hold
//! the lead place of exactly this team; the one-lead-per-team rule is the
//! tree check of `tree.rs`.

use backup_domain::{AgentRole, Link, OfficeDocument, Refusal};
use hierarchy_domain::TeamName;

use super::names::{UniqueNames, record_of};

const SECTION: &str = "teams";

/// # Errors
/// The `Refusal` of the first team that the office would refuse.
pub fn check(document: &OfficeDocument) -> Result<(), Refusal> {
    let mut names = UniqueNames::new(SECTION);
    for (index, team) in document.teams.iter().enumerate() {
        let place = record_of(SECTION, index);
        let name = TeamName::parse(&team.name).map_err(|_| {
            Refusal::new(
                &place,
                "name",
                "must have 1 to 64 characters after trimming",
            )
        })?;
        names.add(index, name.key().to_owned())?;
        check_lead(document, index)?;
    }
    Ok(())
}

/// The lead agent of a team holds the lead role and this team. A lead whose
/// parent the file does not carry comes in with no place (FR-007), so the
/// team is then judged by what the file says and not by that missing place.
fn check_lead(document: &OfficeDocument, index: usize) -> Result<(), Refusal> {
    let team = &document.teams[index];
    if team.lead.is_none() {
        return check_no_lead(document, index);
    }
    let Some(lead) = document
        .agents
        .iter()
        .find(|agent| team.lead.as_deref() == Some(agent.reference.as_str()))
    else {
        return Ok(());
    };
    if matches!(lead.parent, Link::NotCarried(_)) {
        return Ok(());
    }
    let leads_this_team =
        lead.role == Some(AgentRole::Lead) && lead.team.as_deref() == Some(&team.reference);
    if leads_this_team {
        return Ok(());
    }
    Err(Refusal::new(
        record_of(SECTION, index),
        "lead",
        "the agent is not the lead of this team",
    ))
}

/// A team without a lead has no agent with the lead role, archived ones
/// included: the office writes the role and the team's lead together.
fn check_no_lead(document: &OfficeDocument, index: usize) -> Result<(), Refusal> {
    let team = &document.teams[index];
    let has_lead_agent = document.agents.iter().any(|agent| {
        agent.role == Some(AgentRole::Lead)
            && agent.team.as_deref() == Some(&team.reference)
            && !matches!(agent.parent, Link::NotCarried(_))
    });
    if has_lead_agent {
        return Err(Refusal::new(
            record_of(SECTION, index),
            "lead",
            "the team has a lead agent but names no lead",
        ));
    }
    Ok(())
}
