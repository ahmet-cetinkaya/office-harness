// SPDX-License-Identifier: AGPL-3.0-or-later

//! Template rules: the name, and the body through the same parser and save
//! rules as a template file (0009), then the office additions of every agent
//! entry through the agent module's rules.

use backup_domain::{OfficeDocument, Refusal, Template, TemplateKind};
use template_domain::{
    AgentBody, TemplateBody, TemplateKind as StoredKind, TemplateName, parse_body,
};

use super::agents::check_additions;
use super::names::{UniqueNames, record_of};

const SECTION: &str = "templates";

/// # Errors
/// The `Refusal` of the first template that the office would refuse.
pub fn check(document: &OfficeDocument) -> Result<(), Refusal> {
    let mut names = UniqueNames::new(SECTION);
    for (index, record) in document.templates.iter().enumerate() {
        let place = record_of(SECTION, index);
        let name = TemplateName::parse(&record.name).map_err(|_| {
            Refusal::new(
                &place,
                "name",
                "must have 1 to 100 characters, without control characters",
            )
        })?;
        names.add(index, name.key())?;
        check_body(&place, record)?;
    }
    Ok(())
}

fn check_body(place: &str, record: &Template) -> Result<(), Refusal> {
    let body_refusal = |reason: &str| Refusal::new(place, "body", reason);
    let kind = match record.kind {
        TemplateKind::Agent => StoredKind::Agent,
        TemplateKind::Team => StoredKind::Team,
    };
    let body = parse_body(kind, &record.body)
        .map_err(|_| body_refusal("is not a body of the template format"))?;
    body.validate()
        .map_err(|_| body_refusal("breaks a save rule of templates"))?;
    for entry in agent_entries(&body) {
        let additions = &entry.additions;
        check_additions(
            &additions.flags,
            additions.env.iter().map(|variable| variable.name.as_str()),
            additions.startup_prompt.as_deref(),
        )
        .map_err(|(field, reason)| {
            Refusal::new(place, format!("body.additions.{field}"), reason)
        })?;
    }
    Ok(())
}

fn agent_entries(body: &TemplateBody) -> Vec<&AgentBody> {
    match body {
        TemplateBody::Agent(agent) => vec![agent],
        TemplateBody::Team(team) => std::iter::once(&team.lead)
            .chain(team.members.iter().map(|member| &member.entry))
            .collect(),
    }
}
