// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_application::common::models::{BriefingSource, ChangeNote, GivenBriefing};
use agent_domain::services::{BriefingPart, BriefingWay, CutPart, PartName};
use kernel::{AgentId, Timestamp};
use rusqlite::types::Type;
use rusqlite::{OptionalExtension, Row, params};

use crate::persistence::{PersistenceError, SharedConnection};

/// Separates the cut parts in their column; no part word holds it.
const CUT_PART_SEPARATOR: char = ',';

/// The briefing that reached each agent last (0068 D7), one row per agent.
pub struct GivenBriefingRepository {
    connection: SharedConnection,
}

impl GivenBriefingRepository {
    #[must_use]
    pub fn new(connection: SharedConnection) -> Self {
        Self { connection }
    }

    /// # Errors
    /// A storage failure or a stored word that no way, source, or part has.
    pub fn find(&self, agent_id: AgentId) -> Result<Option<GivenBriefing>, PersistenceError> {
        self.connection.with(|connection| {
            Ok(connection
                .query_row(
                    "SELECT text, given_at, way, source, reason, cut_parts, \
                     parts, note_text, noted_at, has_typed_text, compared_text \
                     FROM agent_given_briefings WHERE agent_id = ?1",
                    [agent_id.to_string()],
                    |row| read_row(agent_id, row),
                )
                .optional()?)
        })
    }

    /// Replaces the agent's row.
    ///
    /// # Errors
    /// A storage failure, which includes an agent that does not exist.
    pub fn record(&self, given: &GivenBriefing) -> Result<(), PersistenceError> {
        self.connection.with(|connection| {
            connection.execute(
                "INSERT INTO agent_given_briefings \
                 (agent_id, text, given_at, way, source, reason, cut_parts, parts, \
                 note_text, noted_at, has_typed_text, compared_text) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12) \
                 ON CONFLICT (agent_id) DO UPDATE SET text = ?2, given_at = ?3, way = ?4, \
                 source = ?5, reason = ?6, cut_parts = ?7, parts = ?8, note_text = ?9, \
                 noted_at = ?10, has_typed_text = ?11, compared_text = ?12",
                params![
                    given.agent_id.to_string(),
                    given.text,
                    given.given_at.as_unix_millis(),
                    given.way.as_str(),
                    given.source.as_str(),
                    given.reason,
                    column_of(&given.cut_parts),
                    stored_parts(&given.parts),
                    given.note.as_ref().map(|note| &note.text),
                    given
                        .note
                        .as_ref()
                        .map(|note| note.noted_at.as_unix_millis()),
                    given.has_typed_text,
                    given.compared_text,
                ],
            )?;
            Ok(())
        })
    }
}

fn read_row(agent_id: AgentId, row: &Row<'_>) -> rusqlite::Result<GivenBriefing> {
    let way: String = row.get(2)?;
    let source: String = row.get(3)?;
    let cut_parts: Option<String> = row.get(5)?;
    Ok(GivenBriefing {
        agent_id,
        text: row.get(0)?,
        compared_text: row.get(10)?,
        given_at: Timestamp::from_unix_millis(row.get(1)?),
        way: BriefingWay::parse(&way).ok_or_else(|| invalid_column(2, "briefing way"))?,
        source: BriefingSource::parse(&source)
            .ok_or_else(|| invalid_column(3, "briefing source"))?,
        reason: row.get(4)?,
        cut_parts: parts_of(cut_parts.as_deref().unwrap_or_default())
            .ok_or_else(|| invalid_column(5, "cut part"))?,
        parts: read_parts(row.get(6)?).ok_or_else(|| invalid_column(6, "briefing part"))?,
        note: read_note(row)?,
        has_typed_text: row.get(9)?,
    })
}

fn read_note(row: &Row<'_>) -> rusqlite::Result<Option<ChangeNote>> {
    let text: Option<String> = row.get(7)?;
    let noted_at: Option<i64> = row.get(8)?;
    Ok(text.zip(noted_at).map(|(text, noted_at)| ChangeNote {
        text,
        noted_at: Timestamp::from_unix_millis(noted_at),
    }))
}

/// Each part as its word and its text; NULL when no part is known.
fn stored_parts(parts: &[BriefingPart]) -> Option<String> {
    if parts.is_empty() {
        return None;
    }
    let pairs: Vec<(&str, &str)> = parts
        .iter()
        .map(|part| (part.name.as_str(), part.text.as_str()))
        .collect();
    Some(serde_json::json!(pairs).to_string())
}

fn read_parts(column: Option<String>) -> Option<Vec<BriefingPart>> {
    let Some(column) = column else {
        return Some(Vec::new());
    };
    let pairs: Vec<(String, String)> = serde_json::from_str(&column).ok()?;
    pairs
        .into_iter()
        .map(|(word, text)| PartName::parse(&word).map(|name| BriefingPart { name, text }))
        .collect()
}

/// NULL when nothing was cut.
fn column_of(cut_parts: &[CutPart]) -> Option<String> {
    if cut_parts.is_empty() {
        return None;
    }
    let words: Vec<&str> = cut_parts.iter().map(|part| part.as_str()).collect();
    Some(words.join(&CUT_PART_SEPARATOR.to_string()))
}

fn parts_of(column: &str) -> Option<Vec<CutPart>> {
    column
        .split(CUT_PART_SEPARATOR)
        .filter(|word| !word.is_empty())
        .map(CutPart::parse)
        .collect()
}

fn invalid_column(index: usize, what: &str) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(index, Type::Text, format!("invalid {what}").into())
}

#[cfg(test)]
#[path = "given_briefing_repository.tests.rs"]
mod tests;
