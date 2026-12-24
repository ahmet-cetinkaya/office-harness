// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{AgentId, TextRedactor, visible_lines, visible_text};

use crate::enums::AgentStatus;
use crate::value_objects::AgentLanguage;

use super::fit::{Briefing, BriefingParts, MembersPart, RequestPart, fit};

/// The most direct members that a briefing names (0068/FR-001).
pub const MAX_LISTED_MEMBERS: usize = 20;

const NO_TEAM: &str = "no team";
const NO_MEMBERS: &str = "You have no members and cannot send directives.";
const CANNOT_DIRECT: &str = "You cannot send directives.";
const MESSAGING_RULE: &str = "Use only the office channel to reach other agents of this office. Do not use the CLI's own messaging between sessions.";

/// What a briefing says an agent is. `NoRole` is an agent with no role of
/// the tree; `Temp` is a temp, whatever its tree role.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BriefingRole {
    Ceo,
    TeamLead,
    Member,
    Temp,
    NoRole,
}

impl BriefingRole {
    /// The name of the role in the answer of "who am I" (0068 D11).
    pub(super) fn wire_name(self) -> &'static str {
        match self {
            Self::Ceo => "ceo",
            Self::TeamLead => "lead",
            Self::Member => "member",
            Self::Temp => "temp",
            Self::NoRole => "none",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Ceo => "CEO",
            Self::TeamLead => "team lead",
            Self::Member => "member",
            Self::Temp => "temp",
            Self::NoRole => "no role",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BriefingLead {
    Person,
    Agent {
        id: AgentId,
        name: String,
        role: BriefingRole,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BriefingMember {
    pub id: AgentId,
    pub name: String,
    pub role: BriefingRole,
    pub status: AgentStatus,
}

/// The names of the environment variables that the call helper reads. Names
/// only: the briefing has no way to carry a value of the office.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelperVariables {
    pub cli: String,
    pub agent_token: String,
    pub server_file: String,
}

/// The system prompt of an agent as the briefing reads it (0079 D4): the
/// custom text that the person gave it in Expert mode, and the default text
/// of its role. Both come in as plain data, so the builder, the answer of
/// "who am I", the section view, and the handlers read the one `in_use`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SystemPromptFacts {
    pub default_text: Option<String>,
    pub custom_text: Option<String>,
}

impl SystemPromptFacts {
    /// The custom text when there is one, else the default text of the role.
    #[must_use]
    pub fn in_use(&self) -> Option<&str> {
        self.custom_text.as_deref().or(self.default_text.as_deref())
    }
}

/// Everything that a briefing says, as plain data. It has no field for a
/// call credential, a hook secret, or the value of an environment variable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BriefingFacts {
    pub name: String,
    pub role: BriefingRole,
    pub team: Option<String>,
    pub project: String,
    pub system_prompt: SystemPromptFacts,
    pub persona: Option<String>,
    pub lead: BriefingLead,
    /// The direct members that are not archived, in tree order.
    pub members: Vec<BriefingMember>,
    pub may_direct: bool,
    pub helper: HelperVariables,
    /// The language to use with the person (0099); `None` adds no line.
    pub language: Option<AgentLanguage>,
}

/// The briefing of 0068/FR-001 as 0079 orders it: the system prompt, the
/// office facts, the persona. It is cut to the limit by FR-009. Each stored
/// secret value is replaced first, then every text is shown in visible form,
/// so the length check counts what the agent gets.
#[must_use]
pub fn build_briefing(facts: &BriefingFacts, redactor: &dyn TextRedactor) -> Briefing {
    let shown = |text: &str| visible_text(&redactor.redact_text(text));
    let parts = BriefingParts {
        system_prompt: facts
            .system_prompt
            .in_use()
            // The line break that ends a text file would add a blank line.
            .map(|text| text.trim_end_matches('\n'))
            .and_then(|text| shown_lines(text, redactor)),
        identity: identity_line(facts, &shown),
        persona: facts
            .persona
            .as_deref()
            .and_then(|text| shown_lines(text, redactor)),
        lead: lead_line(&facts.lead, &shown),
        members: members_part(facts, &shown),
        rules: rule_lines(facts),
        requests: request_parts(&facts.helper.cli),
    };
    fit(&parts)
}

fn identity_line(facts: &BriefingFacts, shown: &dyn Fn(&str) -> String) -> String {
    let team = facts
        .team
        .as_deref()
        .map_or_else(|| NO_TEAM.to_owned(), shown);
    format!(
        "You are {}, {} in this office. Team: {team}. Project: {}.",
        shown(&facts.name),
        facts.role.label(),
        shown(&facts.project),
    )
}

/// A persona or a system prompt with its line feeds kept and every other
/// control character shown; `None` for a text that is blank.
pub(super) fn shown_lines(text: &str, redactor: &dyn TextRedactor) -> Option<String> {
    let redacted = redactor.redact_text(text);
    if redacted.trim().is_empty() {
        return None;
    }
    Some(visible_lines(&redacted))
}

fn lead_line(lead: &BriefingLead, shown: &dyn Fn(&str) -> String) -> String {
    match lead {
        BriefingLead::Person => {
            "Your lead is the person. Your reports go to the person.".to_owned()
        }
        BriefingLead::Agent { name, role, .. } => format!(
            "Your lead is {} ({}). Your reports go to it.",
            shown(name),
            role.label()
        ),
    }
}

fn members_part(facts: &BriefingFacts, shown: &dyn Fn(&str) -> String) -> MembersPart {
    if facts.members.is_empty() {
        return MembersPart {
            heading: NO_MEMBERS.to_owned(),
            names: Vec::new(),
            unlisted: 0,
            closing: String::new(),
        };
    }
    let names = facts
        .members
        .iter()
        .take(MAX_LISTED_MEMBERS)
        .map(|member| {
            format!(
                "{} ({}, id {})",
                shown(&member.name),
                member.role.label(),
                member.id
            )
        })
        .collect();
    MembersPart {
        heading: format!("Your direct members ({}):", facts.members.len()),
        names,
        unlisted: facts.members.len().saturating_sub(MAX_LISTED_MEMBERS),
        closing: if facts.may_direct {
            String::new()
        } else {
            CANNOT_DIRECT.to_owned()
        },
    }
}

fn rule_lines(facts: &BriefingFacts) -> Vec<String> {
    let helper = &facts.helper;
    let mut lines = vec![
        MESSAGING_RULE.to_owned(),
        format!(
            "Office channel: run \"${}\" agent-call <request> [<json fields>]. It reads {} and {}.",
            helper.cli, helper.agent_token, helper.server_file
        ),
    ];
    lines.extend(facts.language.map(language_line));
    lines
}

fn language_line(language: AgentLanguage) -> String {
    format!(
        "Language: talk to the person in {}: in your replies here, and in your questions and reports for the person. If the person asks for another language, use that one. For code, commit messages, and documents, follow the rules of the project.",
        language.english_name()
    )
}

fn request_parts(cli_variable: &str) -> Vec<RequestPart> {
    let call = |request: &str, fields: Option<&str>| match fields {
        Some(fields) => format!("Example: \"${cli_variable}\" agent-call {request} '{fields}'"),
        None => format!("Example: \"${cli_variable}\" agent-call {request}"),
    };
    vec![
        RequestPart {
            line: "- agent.whoami: who you are and who you can reach.".to_owned(),
            example: call("agent.whoami", None),
        },
        RequestPart {
            line: "- agent.subtree: the state of your subtree.".to_owned(),
            example: call("agent.subtree", None),
        },
        RequestPart {
            line: "- directive.send: a directive to a descendant.".to_owned(),
            example: call(
                "directive.send",
                Some(r#"{"target_agent_id":"<id>","text":"<text>"}"#),
            ),
        },
        RequestPart {
            line:
                "- report.send: a report to your lead, or to the person with \"for_person\":true. A report to the person may add \"document\" (a .md or .html file, at most 1 MiB) and up to 4 \"choices\" of 80 characters each."
                    .to_owned(),
            example: call("report.send", Some(r#"{"kind":"done","text":"<text>"}"#)),
        },
    ]
}

#[cfg(test)]
#[path = "text.tests.rs"]
mod tests;
