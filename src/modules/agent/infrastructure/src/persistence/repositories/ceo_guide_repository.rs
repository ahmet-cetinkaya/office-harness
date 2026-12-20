// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_application::common::models::StoredCeoGuide;
use kernel::Timestamp;
use rusqlite::{OptionalExtension, params};

use crate::persistence::{PersistenceError, SharedConnection};

/// The one row of the table: the office has one CEO guide (0073 D1).
const GUIDE_ROW_ID: i64 = 1;

/// The CEO guide that the person saved. No row means the default guide.
pub struct CeoGuideRepository {
    connection: SharedConnection,
}

impl CeoGuideRepository {
    #[must_use]
    pub fn new(connection: SharedConnection) -> Self {
        Self { connection }
    }

    /// # Errors
    /// A storage failure, also for a stored version that is not a version
    /// number.
    pub fn find(&self) -> Result<Option<StoredCeoGuide>, PersistenceError> {
        self.connection.with(|connection| {
            Ok(connection
                .query_row(
                    "SELECT text, default_version, saved_at FROM agent_ceo_guide WHERE id = ?1",
                    [GUIDE_ROW_ID],
                    |row| {
                        Ok(StoredCeoGuide {
                            text: row.get(0)?,
                            default_version: row.get(1)?,
                            saved_at: Timestamp::from_unix_millis(row.get(2)?),
                        })
                    },
                )
                .optional()?)
        })
    }

    /// Replaces the saved guide.
    ///
    /// # Errors
    /// A storage failure.
    pub fn save(&self, guide: &StoredCeoGuide) -> Result<(), PersistenceError> {
        self.connection.with(|connection| {
            connection.execute(
                "INSERT INTO agent_ceo_guide (id, text, default_version, saved_at) \
                 VALUES (?1, ?2, ?3, ?4) \
                 ON CONFLICT (id) DO UPDATE SET text = ?2, default_version = ?3, saved_at = ?4",
                params![
                    GUIDE_ROW_ID,
                    guide.text,
                    guide.default_version,
                    guide.saved_at.as_unix_millis(),
                ],
            )?;
            Ok(())
        })
    }

    /// Removes the saved guide, so the default applies again.
    ///
    /// # Errors
    /// A storage failure.
    pub fn delete(&self) -> Result<(), PersistenceError> {
        self.connection.with(|connection| {
            connection.execute("DELETE FROM agent_ceo_guide WHERE id = ?1", [GUIDE_ROW_ID])?;
            Ok(())
        })
    }
}
