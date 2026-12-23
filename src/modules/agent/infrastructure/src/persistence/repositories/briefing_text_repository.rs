// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_application::common::models::ChangedBriefingTexts;
use kernel::AgentId;
use rusqlite::{Transaction, params};

use crate::persistence::{PersistenceError, SharedConnection};

/// The three stored texts that reach a briefing (0096): the custom CEO guide,
/// the system prompts, and the personas, of archived agents too.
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
