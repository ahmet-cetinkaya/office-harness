// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{MutexGuard, PoisonError};

use kernel::{AgentId, Timestamp};
use notification_application::common::errors::NotificationApplicationError;
use notification_application::common::interfaces::NeedsYouStore;
use notification_domain::{
    AnswerState, AttentionEvent, AttentionKind, ItemAnswer, ItemDocument, ItemReport, NeedsYouItem,
    NotificationId,
};
use rusqlite::{Connection, OptionalExtension, Row, params};

use super::document_columns::{read_document, stored_size};
use super::notification_repository::{SharedHandle, corrupt, storage_failure};

const SELECT_ITEM: &str = "SELECT agent_id, first_event_at, latest_kind, latest_detail, \
                           latest_at, origin, report_kind, report_text, report_at, waits_only, \
                           latest_id, latest_session, report_id, report_session, \
                           answer_entry, answer_state, answer_reason, answer_text, \
                           answer_report_id, answer_quoted_kind, answer_quoted_at, \
                           report_choices, document_id, document_name, document_format, \
                           document_size, document_copied_at, document_fingerprint \
                           FROM notification_needs_you";

struct NeedsYouRow {
    agent_id: String,
    first_event_at: i64,
    latest_kind: String,
    latest_detail: Option<String>,
    latest_at: i64,
    origin: Option<String>,
    report_kind: Option<String>,
    report_text: Option<String>,
    report_at: Option<i64>,
    waits_only: bool,
    latest_id: Option<String>,
    latest_session: Option<String>,
    report_id: Option<String>,
    report_session: Option<String>,
    answer_entry: Option<String>,
    answer_state: String,
    answer_reason: Option<String>,
    answer_text: Option<String>,
    answer_report_id: Option<String>,
    answer_quoted_kind: Option<String>,
    answer_quoted_at: Option<i64>,
    report_choices: Option<String>,
    document: Option<ItemDocument>,
}

impl NeedsYouRow {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            agent_id: row.get(0)?,
            first_event_at: row.get(1)?,
            latest_kind: row.get(2)?,
            latest_detail: row.get(3)?,
            latest_at: row.get(4)?,
            origin: row.get(5)?,
            report_kind: row.get(6)?,
            report_text: row.get(7)?,
            report_at: row.get(8)?,
            waits_only: row.get(9)?,
            latest_id: row.get(10)?,
            latest_session: row.get(11)?,
            report_id: row.get(12)?,
            report_session: row.get(13)?,
            answer_entry: row.get(14)?,
            answer_state: row.get(15)?,
            answer_reason: row.get(16)?,
            answer_text: row.get(17)?,
            answer_report_id: row.get(18)?,
            answer_quoted_kind: row.get(19)?,
            answer_quoted_at: row.get(20)?,
            report_choices: row.get(21)?,
            document: read_document(row, 22)?,
        })
    }

    fn into_item(self) -> Result<NeedsYouItem, NotificationApplicationError> {
        let agent_id = self
            .agent_id
            .parse::<AgentId>()
            .map_err(|error| corrupt("agent id", &error.to_string()))?;
        let kind = self
            .latest_kind
            .parse::<AttentionKind>()
            .map_err(|error| corrupt("attention kind", &error.to_string()))?;
        let origin = self
            .origin
            .map(|text| {
                text.parse::<NotificationId>()
                    .map_err(|error| corrupt("origin notification id", &error.to_string()))
            })
            .transpose()?;
        let latest_id = self
            .latest_id
            .ok_or_else(|| corrupt("latest event id", "the row has none"))?;
        let answer_state = self
            .answer_state
            .parse::<AnswerState>()
            .map_err(|error| corrupt("answer state", &error.to_string()))?;
        // A row holds a report only when all three columns are set; a row
        // written before 0015 has none.
        let report = match (self.report_kind, self.report_text, self.report_at) {
            (Some(kind), Some(text), Some(at)) => Some(ItemReport {
                id: self
                    .report_id
                    .ok_or_else(|| corrupt("report id", "the row has none"))?,
                kind,
                text,
                at: Timestamp::from_unix_millis(at),
                session: self.report_session,
                choices: choices_of(self.report_choices.as_deref())?,
                document: self.document,
            }),
            _ => None,
        };
        let answer = self.answer_entry.map(|entry| ItemAnswer {
            entry,
            state: answer_state,
            reason: self.answer_reason,
            text: self.answer_text,
            report_id: self.answer_report_id,
            quoted_kind: self.answer_quoted_kind,
            quoted_at: self.answer_quoted_at.map(Timestamp::from_unix_millis),
        });
        Ok(NeedsYouItem {
            agent_id,
            first_event_at: Timestamp::from_unix_millis(self.first_event_at),
            latest: AttentionEvent {
                kind,
                detail: self.latest_detail,
                at: Timestamp::from_unix_millis(self.latest_at),
            },
            origin,
            report,
            waits_only: self.waits_only,
            latest_id,
            latest_session: self.latest_session,
            answer,
        })
    }
}

/// The stored form of the choices; no column value for no choice.
fn stored_choices(choices: &[String]) -> Option<String> {
    (!choices.is_empty()).then(|| serde_json::json!(choices).to_string())
}

fn choices_of(stored: Option<&str>) -> Result<Vec<String>, NotificationApplicationError> {
    stored.map_or_else(
        || Ok(Vec::new()),
        |text| {
            serde_json::from_str(text)
                .map_err(|error| corrupt("report choices", &error.to_string()))
        },
    )
}

/// The items in the `notification_needs_you` table.
#[derive(Clone)]
pub struct NeedsYouRepository {
    connection: SharedHandle,
}

impl NeedsYouRepository {
    #[must_use]
    pub fn new(connection: SharedHandle) -> Self {
        Self { connection }
    }

    fn connection(&self) -> MutexGuard<'_, Connection> {
        // A panic in another call leaves SQLite consistent, so a poisoned
        // lock is safe to reuse.
        self.connection
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn delete_where(
        &self,
        column: &'static str,
        value: String,
    ) -> Result<bool, NotificationApplicationError> {
        let deleted = self
            .connection()
            .execute(
                &format!("DELETE FROM notification_needs_you WHERE {column} = ?1"),
                [value],
            )
            .map_err(|error| storage_failure(&error))?;
        Ok(deleted > 0)
    }
}

impl NeedsYouStore for NeedsYouRepository {
    fn find(
        &self,
        agent_id: AgentId,
    ) -> Result<Option<NeedsYouItem>, NotificationApplicationError> {
        let row = self
            .connection()
            .query_row(
                &format!("{SELECT_ITEM} WHERE agent_id = ?1"),
                [agent_id.to_string()],
                NeedsYouRow::read,
            )
            .optional()
            .map_err(|error| storage_failure(&error))?;
        row.map(NeedsYouRow::into_item).transpose()
    }

    fn save(&self, item: &NeedsYouItem) -> Result<(), NotificationApplicationError> {
        let answer = item.answer.as_ref();
        let report = item.report.as_ref();
        let document = report.and_then(|report| report.document.as_ref());
        self.connection()
            .execute(
                "INSERT OR REPLACE INTO notification_needs_you \
                 (agent_id, first_event_at, latest_kind, latest_detail, latest_at, origin, \
                 report_kind, report_text, report_at, waits_only, \
                 latest_id, latest_session, report_id, report_session, \
                 answer_entry, answer_state, answer_reason, answer_text, \
                 answer_report_id, answer_quoted_kind, answer_quoted_at, \
                 report_choices, document_id, document_name, document_format, \
                 document_size, document_copied_at, document_fingerprint) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, \
                 ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, \
                 ?22, ?23, ?24, ?25, ?26, ?27, ?28)",
                params![
                    item.agent_id.to_string(),
                    item.first_event_at.as_unix_millis(),
                    item.latest.kind.as_str(),
                    item.latest.detail,
                    item.latest.at.as_unix_millis(),
                    item.origin.map(|origin| origin.as_uuid_text()),
                    item.report.as_ref().map(|report| report.kind.as_str()),
                    item.report.as_ref().map(|report| report.text.as_str()),
                    item.report
                        .as_ref()
                        .map(|report| report.at.as_unix_millis()),
                    item.waits_only,
                    item.latest_id,
                    item.latest_session,
                    item.report.as_ref().map(|report| report.id.as_str()),
                    item.report
                        .as_ref()
                        .and_then(|report| report.session.as_deref()),
                    answer.map(|answer| answer.entry.as_str()),
                    answer
                        .map_or(AnswerState::Settled, |answer| answer.state)
                        .as_str(),
                    answer.and_then(|answer| answer.reason.as_deref()),
                    answer.and_then(|answer| answer.text.as_deref()),
                    answer.and_then(|answer| answer.report_id.as_deref()),
                    answer.and_then(|answer| answer.quoted_kind.as_deref()),
                    answer
                        .and_then(|answer| answer.quoted_at)
                        .map(Timestamp::as_unix_millis),
                    report.and_then(|report| stored_choices(&report.choices)),
                    document.map(|document| document.id.as_str()),
                    document.map(|document| document.name.as_str()),
                    document.map(|document| document.format.as_str()),
                    document.map(stored_size),
                    document.map(|document| document.copied_at.as_unix_millis()),
                    document.map(|document| document.fingerprint.as_str()),
                ],
            )
            .map_err(|error| storage_failure(&error))?;
        Ok(())
    }

    fn list(&self) -> Result<Vec<NeedsYouItem>, NotificationApplicationError> {
        let connection = self.connection();
        let mut statement = connection
            .prepare(SELECT_ITEM)
            .map_err(|error| storage_failure(&error))?;
        let rows = statement
            .query_map([], NeedsYouRow::read)
            .map_err(|error| storage_failure(&error))?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(|error| storage_failure(&error))?;
        rows.into_iter().map(NeedsYouRow::into_item).collect()
    }

    fn remove(&self, agent_id: AgentId) -> Result<bool, NotificationApplicationError> {
        self.delete_where("agent_id", agent_id.to_string())
    }

    fn remove_by_origin(
        &self,
        notification_id: NotificationId,
    ) -> Result<bool, NotificationApplicationError> {
        self.delete_where("origin", notification_id.as_uuid_text())
    }
}
