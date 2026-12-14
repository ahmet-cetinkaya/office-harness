// SPDX-License-Identifier: AGPL-3.0-or-later

//! The office's own rules that an import file is checked against: what the
//! office already holds, the rules of every record, and the current settings.

use std::fmt::Display;
use std::sync::{Arc, Mutex, PoisonError};

use agent_infrastructure::persistence::backup_store as agent_store;
use backup_application::{BackupError, OfficeRules};
use backup_domain::{OfficeDocument, Refusal, Settings};
use board_infrastructure::persistence::backup_store as board_store;
use hierarchy_infrastructure::persistence::backup_store as hierarchy_store;
use rusqlite::Connection;
use schedule_infrastructure::persistence::backup_store as schedule_store;
use template_infrastructure::persistence::backup_store as template_store;

use super::backup_mapping::agents::export_settings;
use super::backup_rules::check::check_document;

/// The order in which the refusal names the kinds that exist.
const KIND_ORDER: [&str; 7] = [
    "agents",
    "projects",
    "teams",
    "templates",
    "schedules",
    "cards",
    "tasks",
];

pub(super) fn storage_error(error: impl Display) -> BackupError {
    BackupError::Storage(error.to_string())
}

/// The kinds of record that the office holds, asked of every store that owns
/// carried data. Secrets, settings, holds, and the action record do not count
/// (FR-005). The same call runs again inside the import transaction.
pub(super) fn present_kinds(connection: &Connection) -> Result<Vec<&'static str>, BackupError> {
    let mut kinds = agent_store::kinds_present(connection).map_err(storage_error)?;
    kinds.extend(hierarchy_store::kinds_present(connection).map_err(storage_error)?);
    kinds.extend(template_store::kinds_present(connection).map_err(storage_error)?);
    kinds.extend(schedule_store::kinds_present(connection).map_err(storage_error)?);
    kinds.extend(board_store::kinds_present(connection).map_err(storage_error)?);
    kinds.sort_by_key(|kind| KIND_ORDER.iter().position(|ordered| ordered == kind));
    Ok(kinds)
}

pub struct OfficeRulesBridge {
    connection: Arc<Mutex<Connection>>,
}

impl OfficeRulesBridge {
    #[must_use]
    pub fn new(connection: Arc<Mutex<Connection>>) -> Self {
        Self { connection }
    }
}

impl OfficeRules for OfficeRulesBridge {
    fn kinds_present(&self) -> Result<Vec<&'static str>, BackupError> {
        let connection = self
            .connection
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        present_kinds(&connection)
    }

    fn check(&self, document: &OfficeDocument, now_ms: i64) -> Result<(), Refusal> {
        check_document(document, now_ms)
    }

    fn current_settings(&self) -> Result<Settings, BackupError> {
        let rows = {
            let connection = self
                .connection
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            agent_store::read(&connection).map_err(storage_error)?
        };
        export_settings(&rows).map_err(storage_error)
    }
}

#[cfg(test)]
#[path = "office_backup_rules_bridge.tests.rs"]
mod tests;
