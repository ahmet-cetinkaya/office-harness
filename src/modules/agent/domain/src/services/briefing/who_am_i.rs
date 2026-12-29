// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{AgentId, TextRedactor, visible_text};
use serde::{Serialize, Serializer};

use super::text::{BriefingFacts, BriefingLead, BriefingRole, BriefingTeam, shown_lines};
use crate::enums::AgentStatus;

/// What the lead of the answer says when the lead is the person.
const PERSON_LEAD: &str = "person";

/// The answer of the request "who am I" (0068/FR-008, D11): the facts of the
/// briefing as data, and the briefing itself. Every text is already
/// redacted and in visible form, because the server redacts requests only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WhoAmI {
    pub agent_id: String,
    pub name: String,
    pub role: &'static str,
    pub team: Option<String>,
    pub project: String,
    pub persona: Option<String>,
    pub lead: WhoAmILead,
    /// Every team below the asker, for a CEO only (0068/FR-008).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub teams: Option<Vec<WhoAmITeam>>,
    pub members: Vec<WhoAmIMember>,
    pub may_direct: bool,
    pub briefing: String,
}

/// The lead of the asker: the word `person`, or the agent as an object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WhoAmILead {
    Person,
    Agent {
        agent_id: String,
        name: String,
        role: &'static str,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WhoAmITeam {
    pub name: String,
    pub project: Option<String>,
    pub lead: Option<WhoAmITeamLead>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WhoAmITeamLead {
    pub agent_id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WhoAmIMember {
    pub agent_id: String,
    pub name: String,
    pub role: &'static str,
    pub status: AgentStatus,
}

#[derive(Serialize)]
struct LeadAgent<'a> {
    agent_id: &'a str,
    name: &'a str,
    role: &'static str,
}

impl Serialize for WhoAmILead {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Person => serializer.serialize_str(PERSON_LEAD),
            Self::Agent {
                agent_id,
                name,
                role,
            } => LeadAgent {
                agent_id,
                name,
                role,
            }
            .serialize(serializer),
        }
    }
}

/// The answer for `agent_id` from its facts and its current `briefing` text.
/// Each secret value is replaced first, then every text is shown in visible
/// form; the persona keeps its line feeds, one line at a time as the
/// briefing does.
#[must_use]
pub fn who_am_i(
    agent_id: AgentId,
    facts: &BriefingFacts,
    briefing: &str,
    redactor: &dyn TextRedactor,
) -> WhoAmI {
    let shown = |text: &str| visible_text(&redactor.redact_text(text));
    WhoAmI {
        agent_id: agent_id.to_string(),
        name: shown(&facts.name),
        role: facts.role.wire_name(),
        team: facts.team.as_deref().map(shown),
        project: shown(&facts.project),
        persona: facts
            .persona
            .as_deref()
            .and_then(|text| shown_lines(text, redactor)),
        lead: match &facts.lead {
            BriefingLead::Person => WhoAmILead::Person,
            BriefingLead::Agent { id, name, role } => WhoAmILead::Agent {
                agent_id: id.to_string(),
                name: shown(name),
                role: role.wire_name(),
            },
        },
        teams: (facts.role == BriefingRole::Ceo).then(|| {
            let teams = facts.teams.iter();
            teams.map(|team| who_am_i_team(team, &shown)).collect()
        }),
        members: facts
            .members
            .iter()
            .map(|member| WhoAmIMember {
                agent_id: member.id.to_string(),
                name: shown(&member.name),
                role: member.role.wire_name(),
                status: member.status,
            })
            .collect(),
        may_direct: facts.may_direct,
        briefing: briefing.to_owned(),
    }
}

fn who_am_i_team(team: &BriefingTeam, shown: &dyn Fn(&str) -> String) -> WhoAmITeam {
    WhoAmITeam {
        name: shown(&team.name),
        project: team.project.as_deref().map(shown),
        lead: team.lead.as_ref().map(|lead| WhoAmITeamLead {
            agent_id: lead.id.to_string(),
            name: shown(&lead.name),
        }),
    }
}

#[cfg(test)]
#[path = "who_am_i.tests.rs"]
mod tests;
