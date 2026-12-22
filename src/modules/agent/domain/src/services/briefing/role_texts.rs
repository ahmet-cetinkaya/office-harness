// SPDX-License-Identifier: AGPL-3.0-or-later

use super::text::BriefingRole;

/// The default system prompt of a team lead (0079 D10), shipped with the app.
pub const TEAM_LEAD_TEXT: &str = include_str!("texts/team_lead.md");

/// The default system prompt of a member, a temp, and an agent with no role
/// (0079 D10), shipped with the app.
pub const MEMBER_TEXT: &str = include_str!("texts/member.md");

/// The default system prompt of a role (0079 D4): the CEO guide that applies
/// for a CEO, `None` while there is none, the team lead text for a team lead,
/// and the member text for every other role.
#[must_use]
pub fn default_text_of(role: BriefingRole, ceo_guide: Option<&str>) -> Option<&str> {
    match role {
        BriefingRole::Ceo => ceo_guide,
        BriefingRole::TeamLead => Some(TEAM_LEAD_TEXT),
        BriefingRole::Member | BriefingRole::Temp | BriefingRole::NoRole => Some(MEMBER_TEXT),
    }
}

#[cfg(test)]
#[path = "role_texts.tests.rs"]
mod tests;
