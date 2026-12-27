// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_application::common::briefing_text_gate::BriefingTextGate;
use agent_application::common::interfaces::{AgentStore, Clock};
use agent_infrastructure::persistence::SharedConnection;
use audit_application::commands::record_action::RecordActionHandler;
use backup_application::{
    BackupRecorder, ExportService, ImportService, OfficeRules, OfficeSnapshot, OfficeWriter,
    SlotClock,
};
use backup_infrastructure::SystemClock as SlotSystemClock;
use backup_presentation::{NowMillis, OfficeBackupHandlers};
use hierarchy_application::HoldService;
use template_application::common::interfaces::TemplateStore;

use super::StorageAlerts;
use crate::bridges::{
    OfficeBackupBridge, OfficeBackupJournal, OfficeChangePublisher, OfficeRulesBridge, SystemClock,
};
use crate::server::{EventHub, IdleTimeLink, OfficeEventPublisher};

/// The office backup handlers of the host, and the link that gives the import
/// the idle setting once the idle sleep task exists.
pub struct BackupServices {
    pub handlers: Arc<OfficeBackupHandlers>,
    pub idle_time: IdleTimeLink,
}

/// Builds the export and import services over the one database connection.
/// The bridge reads and writes every store under that connection, and the
/// journal writes the entries of the export and of a refused import.
#[must_use]
pub fn build_backup_services(
    connection: &SharedConnection,
    (holds, texts): (Arc<HoldService>, BriefingTextGate),
    agents: Arc<dyn AgentStore>,
    templates: Arc<dyn TemplateStore>,
    record_action: RecordActionHandler,
    events: &EventHub,
    alerts: &StorageAlerts,
) -> BackupServices {
    let publisher: Arc<dyn OfficeChangePublisher> = Arc::new(OfficeEventPublisher::new(
        events.clone(),
        Arc::clone(&holds),
        agents,
        templates,
        alerts.clone(),
    ));
    let idle_time = IdleTimeLink::default();
    let bridge = Arc::new(OfficeBackupBridge::new(
        connection.handle(),
        holds,
        texts,
        Arc::new(idle_time.clone()),
        Arc::clone(&publisher),
    ));
    let rules: Arc<dyn OfficeRules> = Arc::new(OfficeRulesBridge::new(connection.handle()));
    let journal: Arc<dyn BackupRecorder> =
        Arc::new(OfficeBackupJournal::new(record_action, publisher));
    let clock: Arc<dyn SlotClock> = Arc::new(SlotSystemClock::new());
    let snapshot: Arc<dyn OfficeSnapshot> = Arc::clone(&bridge) as Arc<dyn OfficeSnapshot>;
    let writer: Arc<dyn OfficeWriter> = bridge;
    let now_millis: NowMillis = Arc::new(|| SystemClock.now().as_unix_millis());
    let handlers = OfficeBackupHandlers::new(
        ExportService::new(snapshot, Arc::clone(&journal), Arc::clone(&clock)),
        ImportService::new(rules, writer, Arc::clone(&clock)),
        journal,
        clock,
        now_millis,
    );
    BackupServices {
        handlers: Arc::new(handlers),
        idle_time,
    }
}
