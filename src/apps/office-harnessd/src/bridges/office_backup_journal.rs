// SPDX-License-Identifier: AGPL-3.0-or-later

//! The action record of the export and of a refused import (FR-008): one
//! entry each, with the person as the actor and counts or a reason only. The
//! entries of a completed import are written inside its transaction by the
//! backup bridge.

use std::sync::Arc;

use agent_application::common::interfaces::Clock;
use audit_application::commands::record_action::RecordActionHandler;
use audit_domain::{ActionKind, ActionRecord, ActionResult};
use backup_application::{BackupError, BackupRecorder, MemorySummary};
use backup_domain::Counts;
use kernel::Actor;

use super::SystemClock;
use super::office_backup_bridge::{
    OfficeChange, OfficeChangePublisher, REFUSED_RESULT, file_detail, import_record,
};
use super::office_backup_rules_bridge::storage_error;

pub struct OfficeBackupJournal {
    record: RecordActionHandler,
    publisher: Arc<dyn OfficeChangePublisher>,
}

impl OfficeBackupJournal {
    #[must_use]
    pub fn new(record: RecordActionHandler, publisher: Arc<dyn OfficeChangePublisher>) -> Self {
        Self { record, publisher }
    }

    fn append_and_publish(&self, record: &ActionRecord) -> Result<(), BackupError> {
        let entry = self.record.handle(record).map_err(storage_error)?;
        self.publisher.publish(&OfficeChange::ActionRecorded(entry));
        Ok(())
    }
}

impl BackupRecorder for OfficeBackupJournal {
    fn record_export(&self, counts: &Counts, memory: &MemorySummary) -> Result<(), BackupError> {
        self.append_and_publish(&ActionRecord {
            actor: Actor::User,
            target_agent_id: None,
            action: ActionKind::Export,
            result: ActionResult::Ok,
            detail: Some(file_detail(counts, memory)),
            actor_label: None,
            at: Clock::now(&SystemClock),
        })
    }

    fn record_import_refused(&self, reason: &str) -> Result<(), BackupError> {
        self.append_and_publish(&import_record(
            ActionResult::Failed(REFUSED_RESULT.to_owned()),
            reason.to_owned(),
            Clock::now(&SystemClock).as_unix_millis(),
        ))
    }
}
