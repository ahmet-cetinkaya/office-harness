// SPDX-License-Identifier: AGPL-3.0-or-later

//! The rows that an office backup reads and writes for the saved templates.
//! The store knows nothing of the export file: the host maps these rows to
//! and from its records.

use rusqlite::{Connection, Transaction, params};
use template_application::common::errors::TemplateApplicationError;
use template_domain::{
    AgentBody, TemplateBody, TemplateId, TemplateKind, TemplateName, body_to_json, parse_body,
};

use super::template_repository::{corrupt, storage_failure};

const KIND_TEMPLATES: &str = "templates";
const SELECT_TEMPLATES: &str =
    "SELECT name, kind, body, updated_at FROM template_templates ORDER BY rowid";
const INSERT_TEMPLATE: &str = "INSERT INTO template_templates \
                               (id, name, name_key, kind, body, updated_at) \
                               VALUES (?1, ?2, ?3, ?4, ?5, ?6)";

/// One saved template, with the body as JSON.
#[derive(Debug, Clone, PartialEq)]
pub struct TemplateBackupRow {
    /// The new id on a write; the read leaves it empty because the file keeps
    /// no template id.
    pub id: String,
    pub name: String,
    pub kind: TemplateKind,
    /// Every environment value is `null` on a read, and a write drops any
    /// that is not.
    pub body: serde_json::Value,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct TemplateBackupRows {
    pub templates: Vec<TemplateBackupRow>,
    /// How many stored environment values the read emptied, for the notice
    /// of the export.
    pub environment_values_emptied: u64,
}

/// Reads every template in rowid order, each body with its environment
/// values emptied.
///
/// # Errors
/// A storage failure, or a stored row that the template rules refuse.
pub fn read(connection: &Connection) -> Result<TemplateBackupRows, TemplateApplicationError> {
    let mut statement = connection
        .prepare(SELECT_TEMPLATES)
        .map_err(|error| storage_failure(&error))?;
    let stored = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, i64>(3)?,
            ))
        })
        .map_err(|error| storage_failure(&error))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| storage_failure(&error))?;
    let mut rows = TemplateBackupRows::default();
    for (name, kind_text, body_text, updated_at) in stored {
        let kind = TemplateKind::parse(&kind_text)
            .map_err(|error| corrupt("template kind", &error.to_string()))?;
        let body = parse_stored_body(kind, &body_text)?;
        rows.environment_values_emptied += count_environment_values(&body);
        rows.templates.push(TemplateBackupRow {
            id: String::new(),
            name,
            kind,
            body: body_to_json(&body.without_env_values()),
            updated_at,
        });
    }
    Ok(rows)
}

/// Writes the rows with their new ids, every environment value emptied.
///
/// # Errors
/// A storage failure, or a row that the template rules refuse; the caller's
/// transaction then rolls back.
pub fn write(
    transaction: &Transaction,
    rows: &TemplateBackupRows,
) -> Result<(), TemplateApplicationError> {
    for row in &rows.templates {
        let name = TemplateName::parse(&row.name)?;
        let body = parse_body(row.kind, &row.body)?.without_env_values();
        transaction
            .execute(
                INSERT_TEMPLATE,
                params![
                    row.id,
                    name.as_str(),
                    name.key(),
                    row.kind.as_str(),
                    body_to_json(&body).to_string(),
                    row.updated_at
                ],
            )
            .map_err(|error| storage_failure(&error))?;
    }
    Ok(())
}

/// A fresh template id, so the host needs no id rule of its own.
#[must_use]
pub fn new_template_id() -> String {
    TemplateId::generate().to_string()
}

/// `["templates"]` when the office holds a template, else nothing.
///
/// # Errors
/// A storage failure.
pub fn kinds_present(
    connection: &Connection,
) -> Result<Vec<&'static str>, TemplateApplicationError> {
    let has_template: bool = connection
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM template_templates)",
            [],
            |row| row.get(0),
        )
        .map_err(|error| storage_failure(&error))?;
    Ok(if has_template {
        vec![KIND_TEMPLATES]
    } else {
        Vec::new()
    })
}

fn parse_stored_body(
    kind: TemplateKind,
    body_text: &str,
) -> Result<TemplateBody, TemplateApplicationError> {
    let json = serde_json::from_str(body_text)
        .map_err(|error| corrupt("template body", &error.to_string()))?;
    parse_body(kind, &json).map_err(|error| corrupt("template body", &error.to_string()))
}

fn count_environment_values(body: &TemplateBody) -> u64 {
    match body {
        TemplateBody::Agent(agent) => count_agent_values(agent),
        TemplateBody::Team(team) => {
            count_agent_values(&team.lead)
                + team
                    .members
                    .iter()
                    .map(|member| count_agent_values(&member.entry))
                    .sum::<u64>()
        }
    }
}

fn count_agent_values(agent: &AgentBody) -> u64 {
    agent
        .additions
        .env
        .iter()
        .filter(|variable| variable.value.is_some())
        .count() as u64
}

#[cfg(test)]
#[path = "backup_store.tests.rs"]
mod tests;
