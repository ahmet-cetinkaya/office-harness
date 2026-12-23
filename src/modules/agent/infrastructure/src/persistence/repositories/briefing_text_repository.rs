// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_application::common::models::ChangedBriefingTexts;
use kernel::AgentId;
use rusqlite::{Transaction, params};

use crate::persistence::{PersistenceError, SharedConnection};

/// The stored texts that reach an agent (0096): the custom CEO guide, the
/// system prompts, and the personas, of archived agents too, and the names of
/// the sessions, which reach a CLI (0102/FR-008).
pub struct BriefingTextRepository {
    connection: SharedConnection,
}

/// A column of `agent_agents` that holds a briefing text. The names are fixed
/// words, so they are safe in a statement.
#[derive(Clone, Copy)]
enum TextColumn {
    Persona,
    SystemPrompt,
}

impl TextColumn {
    const fn name(self) -> &'static str {
        match self {
            Self::Persona => "persona",
            Self::SystemPrompt => "system_prompt",
        }
    }
}

impl BriefingTextRepository {
    #[must_use]
    pub fn new(connection: SharedConnection) -> Self {
        Self { connection }
    }

    /// Writes `replaced` of each text back where it differs, in one
    /// transaction: every text changes or none does.
    ///
    /// # Errors
    /// A storage failure.
    pub fn replace_all(
        &self,
        replaced: &dyn Fn(&str) -> String,
    ) -> Result<ChangedBriefingTexts, PersistenceError> {
        self.connection.with(|connection| {
            let transaction = connection.transaction()?;
            let changed = ChangedBriefingTexts {
                has_guide: replace_guide(&transaction, replaced)?,
                personas: replace_column(&transaction, TextColumn::Persona, replaced)?,
                system_prompts: replace_column(&transaction, TextColumn::SystemPrompt, replaced)?,
                session_names: replace_session_names(&transaction, replaced)?,
            };
            transaction.commit()?;
            Ok(changed)
        })
    }
}

fn replace_guide(
    transaction: &Transaction<'_>,
    replaced: &dyn Fn(&str) -> String,
) -> Result<bool, PersistenceError> {
    let guides: Vec<(i64, String)> = transaction
        .prepare("SELECT id, text FROM agent_ceo_guide")?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<Result<_, _>>()?;
    let mut has_changed = false;
    for (id, text) in guides {
        let new_text = replaced(&text);
        if new_text != text {
            transaction.execute(
                "UPDATE agent_ceo_guide SET text = ?2 WHERE id = ?1",
                params![id, new_text],
            )?;
            has_changed = true;
        }
    }
    Ok(has_changed)
}

/// A table with session names and the column of its name. The names are fixed
/// words, so they are safe in a statement.
const SESSION_NAME_COLUMNS: [(&str, &str); 2] = [
    ("agent_sessions", "name"),
    ("agent_task_sessions", "session_name"),
];

/// The CLI keeps the name that it has, so a changed name is not in the CLI.
fn replace_session_names(
    transaction: &Transaction<'_>,
    replaced: &dyn Fn(&str) -> String,
) -> Result<Vec<AgentId>, PersistenceError> {
    let mut changed: Vec<AgentId> = Vec::new();
    for (table, column) in SESSION_NAME_COLUMNS {
        let names: Vec<(String, String, String)> = transaction
            .prepare(&format!(
                "SELECT id, agent_id, {column} FROM {table} WHERE {column} IS NOT NULL"
            ))?
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
            .collect::<Result<_, _>>()?;
        for (id, agent_id, name) in names {
            let new_name = replaced(&name);
            if new_name == name {
                continue;
            }
            transaction.execute(
                &format!("UPDATE {table} SET {column} = ?2, name_in_cli = 0 WHERE id = ?1"),
                params![id, new_name],
            )?;
            let agent_id = agent_id.parse()?;
            if !changed.contains(&agent_id) {
                changed.push(agent_id);
            }
        }
    }
    Ok(changed)
}

fn replace_column(
    transaction: &Transaction<'_>,
    column: TextColumn,
    replaced: &dyn Fn(&str) -> String,
) -> Result<Vec<AgentId>, PersistenceError> {
    let column = column.name();
    let texts: Vec<(String, String)> = transaction
        .prepare(&format!(
            "SELECT id, {column} FROM agent_agents WHERE {column} IS NOT NULL"
        ))?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<Result<_, _>>()?;
    let mut changed = Vec::new();
    for (id, text) in texts {
        let new_text = replaced(&text);
        if new_text != text {
            transaction.execute(
                &format!("UPDATE agent_agents SET {column} = ?2 WHERE id = ?1"),
                params![id, new_text],
            )?;
            changed.push(id.parse()?);
        }
    }
    Ok(changed)
}
