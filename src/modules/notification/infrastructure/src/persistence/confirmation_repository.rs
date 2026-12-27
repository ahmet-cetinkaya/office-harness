// SPDX-License-Identifier: AGPL-3.0-or-later

use std::str::FromStr;
use std::sync::{MutexGuard, PoisonError};

use kernel::{AgentId, Timestamp};
use notification_application::common::errors::NotificationApplicationError;
use notification_application::common::interfaces::{ConfirmationStore, StoredOpening};
use notification_domain::{
    ConfirmationAction, ConfirmationItem, ConfirmationState, ConfirmationTargetKind, ItemDocument,
};
use rusqlite::types::Type;
use rusqlite::{Connection, OptionalExtension, Row, Transaction, params};

use super::document_columns::{read_document, stored_size};
use super::notification_repository::{SharedHandle, storage_failure};

const ID_SEPARATOR: &str = ",";

const SELECT_ITEM: &str = "SELECT id, asker_id, asker_name, action, target_kind, target_id, \
                           target_name, expected_agent_ids, expected_temp_ids, expected_team_ids, \
                           expected_team_id, target_fingerprint, secret_name, current_command, \
                           new_command, current_folder, new_folder, raw_new_command, \
                           raw_new_folder, shown_command, shown_folder, command_mark, \
                           folder_mark, mark_detail, state, reason, created_at, decided_at, \
                           document_id, document_name, document_format, document_size, \
                           document_copied_at, document_fingerprint, expected_memory_entries \
                           FROM notification_confirmations";

const OPEN_OF_KEY: &str = "WHERE state = 'open' AND asker_id = ?1 AND action = ?2 \
                           AND target_kind = ?3 AND target_id = ?4 \
                           AND COALESCE(secret_name, '') = COALESCE(?5, '') \
                           AND (action <> 'own_change' \
                                OR (?6 AND raw_new_command IS NOT NULL) \
                                OR (?7 AND raw_new_folder IS NOT NULL))";

const OPEN_OF_TARGET: &str = "WHERE state = 'open' AND target_id = ?1 ORDER BY created_at, id";

const DECIDING_ITEMS: &str = "WHERE state = 'deciding' ORDER BY created_at, id";

const OPEN_OF_AGENT: &str = "WHERE state = 'open' AND (asker_id = ?1 \
                             OR (target_kind = 'agent' AND target_id = ?1)) \
                             ORDER BY created_at, id";

const OPEN_GRANTS_OF_TARGET: &str = "WHERE state = 'open' AND action = 'grant_secret' \
                                     AND target_kind = 'agent' AND target_id = ?1 \
                                     ORDER BY created_at, id";

fn join_ids(ids: &[String]) -> String {
    ids.join(ID_SEPARATOR)
}

fn split_ids(text: &str) -> Vec<String> {
    text.split(ID_SEPARATOR)
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
        .collect()
}

fn parsed<T>(row: &Row<'_>, index: usize) -> rusqlite::Result<T>
where
    T: FromStr,
    T::Err: std::error::Error + Send + Sync + 'static,
{
    let text: String = row.get(index)?;
    text.parse::<T>().map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(index, Type::Text, Box::new(error))
    })
}

fn read_item(row: &Row<'_>) -> rusqlite::Result<ConfirmationItem> {
    let id_list = |index: usize| row.get::<_, String>(index).map(|text| split_ids(&text));
    Ok(ConfirmationItem {
        id: row.get(0)?,
        asker_id: parsed::<AgentId>(row, 1)?,
        asker_name: row.get(2)?,
        action: parsed::<ConfirmationAction>(row, 3)?,
        target_kind: parsed::<ConfirmationTargetKind>(row, 4)?,
        target_id: row.get(5)?,
        target_name: row.get(6)?,
        expected_agent_ids: id_list(7)?,
        expected_temp_ids: id_list(8)?,
        expected_team_ids: id_list(9)?,
        expected_team_id: row.get(10)?,
        expected_memory_entries: row.get(34)?,
        target_fingerprint: row.get(11)?,
        secret_name: row.get(12)?,
        current_command: row.get(13)?,
        new_command: row.get(14)?,
        current_folder: row.get(15)?,
        new_folder: row.get(16)?,
        raw_new_command: row.get(17)?,
        raw_new_folder: row.get(18)?,
        shown_command: row.get(19)?,
        shown_folder: row.get(20)?,
        command_mark: row.get(21)?,
        folder_mark: row.get(22)?,
        mark_detail: row.get(23)?,
        state: parsed::<ConfirmationState>(row, 24)?,
        reason: row.get(25)?,
        created_at: Timestamp::from_unix_millis(row.get(26)?),
        document: read_document(row, 28)?,
        decided_at: row
            .get::<_, Option<i64>>(27)?
            .map(Timestamp::from_unix_millis),
    })
}

fn find_in(connection: &Connection, item_id: &str) -> rusqlite::Result<Option<ConfirmationItem>> {
    connection
        .query_row(
            &format!("{SELECT_ITEM} WHERE id = ?1"),
            [item_id],
            read_item,
        )
        .optional()
}

fn query_items(
    connection: &Connection,
    tail: &str,
    values: impl rusqlite::Params,
) -> rusqlite::Result<Vec<ConfirmationItem>> {
    connection
        .prepare(&format!("{SELECT_ITEM} {tail}"))?
        .query_map(values, read_item)?
        .collect()
}

/// Makes the listed open items stale and returns them as they are now.
fn make_stale(
    transaction: &Transaction<'_>,
    open_items: Vec<ConfirmationItem>,
    reason: &str,
    at: Timestamp,
) -> rusqlite::Result<Vec<ConfirmationItem>> {
    let mut statement = transaction.prepare(
        "UPDATE notification_confirmations \
         SET state = 'stale', reason = ?2, decided_at = ?3 \
         WHERE id = ?1 AND state IN ('open', 'deciding')",
    )?;
    open_items
        .into_iter()
        .map(|mut item| {
            statement.execute(params![item.id, reason, at.as_unix_millis()])?;
            item.state = ConfirmationState::Stale;
            item.reason = Some(reason.to_owned());
            item.decided_at = Some(at);
            Ok(item)
        })
        .collect()
}

fn count_open_of(transaction: &Transaction<'_>, asker_id: AgentId) -> rusqlite::Result<i64> {
    transaction.query_row(
        "SELECT COUNT(*) FROM notification_confirmations WHERE state = 'open' AND asker_id = ?1",
        [asker_id.to_string()],
        |row| row.get(0),
    )
}

fn insert(transaction: &Transaction<'_>, item: &ConfirmationItem) -> rusqlite::Result<()> {
    let document = item.document.as_ref();
    transaction.execute(
        "INSERT INTO notification_confirmations \
         (id, asker_id, asker_name, action, target_kind, target_id, target_name, \
         expected_agent_ids, expected_temp_ids, expected_team_ids, expected_team_id, \
         target_fingerprint, secret_name, current_command, new_command, current_folder, \
         new_folder, raw_new_command, raw_new_folder, shown_command, shown_folder, \
         command_mark, folder_mark, mark_detail, state, reason, created_at, decided_at, \
         document_id, document_name, document_format, document_size, document_copied_at, \
         document_fingerprint, expected_memory_entries) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, \
         ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28, ?29, ?30, ?31, ?32, ?33, ?34, ?35)",
        params![
            item.id,
            item.asker_id.to_string(),
            item.asker_name,
            item.action.as_str(),
            item.target_kind.as_str(),
            item.target_id,
            item.target_name,
            join_ids(&item.expected_agent_ids),
            join_ids(&item.expected_temp_ids),
            join_ids(&item.expected_team_ids),
            item.expected_team_id,
            item.target_fingerprint,
            item.secret_name,
            item.current_command,
            item.new_command,
            item.current_folder,
            item.new_folder,
            item.raw_new_command,
            item.raw_new_folder,
            item.shown_command,
            item.shown_folder,
            item.command_mark,
            item.folder_mark,
            item.mark_detail,
            item.state.as_str(),
            item.reason,
            item.created_at.as_unix_millis(),
            item.decided_at.map(Timestamp::as_unix_millis),
            document.map(|document| document.id.as_str()),
            document.map(|document| document.name.as_str()),
            document.map(|document| document.format.as_str()),
            document.map(stored_size),
            document.map(|document| document.copied_at.as_unix_millis()),
            document.map(|document| document.fingerprint.as_str()),
            item.expected_memory_entries,
        ],
    )?;
    Ok(())
}

/// The items in the `notification_confirmations` table.
#[derive(Clone)]
pub struct ConfirmationRepository {
    connection: SharedHandle,
}

impl ConfirmationRepository {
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

    fn stale_open_where(
        &self,
        tail: &str,
        values: impl rusqlite::Params,
        reason: &str,
        at: Timestamp,
    ) -> rusqlite::Result<Vec<ConfirmationItem>> {
        let mut connection = self.connection();
        let transaction = connection.transaction()?;
        let open_items = query_items(&transaction, tail, values)?;
        let stale = make_stale(&transaction, open_items, reason, at)?;
        transaction.commit()?;
        Ok(stale)
    }

    fn open_in_transaction(
        &self,
        item: &ConfirmationItem,
        replaced_reason: &str,
        max_open: usize,
    ) -> rusqlite::Result<StoredOpening> {
        let mut connection = self.connection();
        let transaction = connection.transaction()?;
        let same_key = query_items(
            &transaction,
            OPEN_OF_KEY,
            params![
                item.asker_id.to_string(),
                item.action.as_str(),
                item.target_kind.as_str(),
                item.target_id,
                item.secret_name,
                item.raw_new_command.is_some(),
                item.raw_new_folder.is_some(),
            ],
        )?;
        let replaced = make_stale(&transaction, same_key, replaced_reason, item.created_at)?
            .into_iter()
            .next()
            .map(Box::new);
        let cap = i64::try_from(max_open).unwrap_or(i64::MAX);
        if count_open_of(&transaction, item.asker_id)? >= cap {
            // Dropping the transaction undoes the replacement too: a refused
            // request changes nothing.
            return Ok(StoredOpening::CapReached);
        }
        insert(&transaction, item)?;
        transaction.commit()?;
        Ok(StoredOpening::Opened { replaced })
    }
}

impl ConfirmationStore for ConfirmationRepository {
    fn open(
        &self,
        item: &ConfirmationItem,
        replaced_reason: &str,
        max_open: usize,
    ) -> Result<StoredOpening, NotificationApplicationError> {
        self.open_in_transaction(item, replaced_reason, max_open)
            .map_err(|error| storage_failure(&error))
    }

    fn claim(
        &self,
        item_id: &str,
    ) -> Result<Option<ConfirmationItem>, NotificationApplicationError> {
        let connection = self.connection();
        let claimed = connection
            .execute(
                "UPDATE notification_confirmations SET state = 'deciding' \
                 WHERE id = ?1 AND state = 'open'",
                [item_id],
            )
            .map_err(|error| storage_failure(&error))?;
        if claimed == 0 {
            return Ok(None);
        }
        find_in(&connection, item_id).map_err(|error| storage_failure(&error))
    }

    fn finish(
        &self,
        item_id: &str,
        state: ConfirmationState,
        reason: Option<&str>,
        at: Timestamp,
    ) -> Result<bool, NotificationApplicationError> {
        let finished = self
            .connection()
            .execute(
                "UPDATE notification_confirmations SET state = ?2, reason = ?3, decided_at = ?4 \
                 WHERE id = ?1 AND state = 'deciding'",
                params![item_id, state.as_str(), reason, at.as_unix_millis()],
            )
            .map_err(|error| storage_failure(&error))?;
        Ok(finished > 0)
    }

    fn decline(
        &self,
        item_id: &str,
        at: Timestamp,
    ) -> Result<Option<ConfirmationItem>, NotificationApplicationError> {
        let connection = self.connection();
        let declined = connection
            .execute(
                "UPDATE notification_confirmations SET state = 'declined', decided_at = ?2 \
                 WHERE id = ?1 AND state = 'open'",
                params![item_id, at.as_unix_millis()],
            )
            .map_err(|error| storage_failure(&error))?;
        if declined == 0 {
            return Ok(None);
        }
        find_in(&connection, item_id).map_err(|error| storage_failure(&error))
    }

    fn make_stale_for(
        &self,
        agent_id: AgentId,
        reason: &str,
        at: Timestamp,
    ) -> Result<Vec<ConfirmationItem>, NotificationApplicationError> {
        self.stale_open_where(OPEN_OF_AGENT, [agent_id.to_string()], reason, at)
            .map_err(|error| storage_failure(&error))
    }

    fn make_stale_of_target(
        &self,
        target_id: &str,
        reason: &str,
        at: Timestamp,
    ) -> Result<Vec<ConfirmationItem>, NotificationApplicationError> {
        self.stale_open_where(OPEN_OF_TARGET, [target_id], reason, at)
            .map_err(|error| storage_failure(&error))
    }

    fn make_deciding_stale(
        &self,
        reason: &str,
        at: Timestamp,
    ) -> Result<Vec<ConfirmationItem>, NotificationApplicationError> {
        self.stale_open_where(DECIDING_ITEMS, [], reason, at)
            .map_err(|error| storage_failure(&error))
    }

    fn make_grant_items_stale(
        &self,
        target_agent_id: AgentId,
        reason: &str,
        at: Timestamp,
    ) -> Result<Vec<ConfirmationItem>, NotificationApplicationError> {
        self.stale_open_where(
            OPEN_GRANTS_OF_TARGET,
            [target_agent_id.to_string()],
            reason,
            at,
        )
        .map_err(|error| storage_failure(&error))
    }

    fn list_open(&self) -> Result<Vec<ConfirmationItem>, NotificationApplicationError> {
        query_items(
            &self.connection(),
            "WHERE state = 'open' ORDER BY created_at, id",
            [],
        )
        .map_err(|error| storage_failure(&error))
    }

    fn list_for_asker(
        &self,
        asker_id: AgentId,
        since: Timestamp,
    ) -> Result<Vec<ConfirmationItem>, NotificationApplicationError> {
        query_items(
            &self.connection(),
            "WHERE asker_id = ?1 AND (state = 'open' OR created_at >= ?2) \
             ORDER BY created_at, id",
            params![asker_id.to_string(), since.as_unix_millis()],
        )
        .map_err(|error| storage_failure(&error))
    }

    fn get(&self, item_id: &str) -> Result<Option<ConfirmationItem>, NotificationApplicationError> {
        find_in(&self.connection(), item_id).map_err(|error| storage_failure(&error))
    }

    fn list_documents(&self) -> Result<Vec<(String, ItemDocument)>, NotificationApplicationError> {
        let items = query_items(&self.connection(), "WHERE document_id IS NOT NULL", [])
            .map_err(|error| storage_failure(&error))?;
        Ok(items
            .into_iter()
            .filter_map(|item| Some((item.id, item.document?)))
            .collect())
    }

    fn set_document(
        &self,
        item_id: &str,
        document: &ItemDocument,
    ) -> Result<(), NotificationApplicationError> {
        self.connection()
            .execute(
                "UPDATE notification_confirmations SET document_id = ?2, document_name = ?3, \
                 document_format = ?4, document_size = ?5, document_copied_at = ?6, \
                 document_fingerprint = ?7 WHERE id = ?1",
                params![
                    item_id,
                    document.id,
                    document.name,
                    document.format.as_str(),
                    stored_size(document),
                    document.copied_at.as_unix_millis(),
                    document.fingerprint,
                ],
            )
            .map_err(|error| storage_failure(&error))?;
        Ok(())
    }

    fn prune(&self, cutoff: Timestamp) -> Result<usize, NotificationApplicationError> {
        self.connection()
            .execute(
                "DELETE FROM notification_confirmations \
                 WHERE state <> 'open' AND decided_at < ?1",
                [cutoff.as_unix_millis()],
            )
            .map_err(|error| storage_failure(&error))
    }
}
