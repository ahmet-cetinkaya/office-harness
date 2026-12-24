// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;
use std::sync::Arc;

use agent_application::common::interfaces::AgentStore;
use notification_application::commands::confirmations::ConfirmationService;
use notification_application::commands::create_notification::CreateNotificationHandler;
use notification_application::commands::documents::KeptDocuments;
use notification_application::commands::needs_you::NeedsYouService;
use notification_application::commands::read_agent_notifications::ReadAgentNotificationsHandler;
use notification_application::commands::read_notification::ReadNotificationHandler;
use notification_application::common::interfaces::{
    ConfirmationStore, NeedsYouStore, NotificationClock, NotificationStore,
};
use notification_application::queries::list_notifications::ListNotificationsHandler;
use notification_infrastructure::documents::DocumentFolder;
use notification_infrastructure::persistence::{
    ConfirmationRepository, NeedsYouRepository, NotificationRepository, SharedHandle,
};
use notification_presentation::{NotificationHandlers, NotificationUseCases};

use super::{ServerLog, StartupError};
use crate::bridges::{AgentNames, SystemClock};

/// The notification module, wired: the store behind the use cases, and the
/// use cases behind the handlers.
pub struct NotificationServices {
    pub handlers: NotificationHandlers,
    /// Creates a row for the bridge, so the bridge holds no handlers.
    pub create: CreateNotificationHandler,
    /// The Needs you queue, for the bridges that feed and clear it.
    pub needs_you: NeedsYouService,
    /// Marks an agent's notifications read for the answers that settle
    /// (0055 D9).
    pub read_agent: ReadAgentNotificationsHandler,
    /// The confirmation items of agents' requests (0074 D7).
    pub confirmations: ConfirmationService,
    /// The kept documents of the items (0107).
    pub documents: KeptDocuments,
}

/// Builds the notification services over the shared connection that the host
/// app opened on the office database. The queue shares that connection and
/// takes agent names from the agent store. The kept documents live in the
/// owner-only folder, which the start makes and clears of every file that no
/// item names.
///
/// # Errors
/// The folder cannot be made owner-only.
pub fn build_notification_services(
    connection: SharedHandle,
    agents: Arc<dyn AgentStore>,
    documents_folder: PathBuf,
    log: &ServerLog,
) -> Result<NotificationServices, StartupError> {
    let items: Arc<dyn NeedsYouStore> = Arc::new(NeedsYouRepository::new(Arc::clone(&connection)));
    let requests: Arc<dyn ConfirmationStore> =
        Arc::new(ConfirmationRepository::new(Arc::clone(&connection)));
    let folder_log = log.clone();
    let folder = DocumentFolder::open(documents_folder, move |path| {
        folder_log.error(&format!("a kept document is no file: {}", path.display()));
    })?;
    let documents = KeptDocuments::new(Arc::new(folder), Arc::clone(&items), Arc::clone(&requests));
    clear_unnamed_documents(&documents, log);
    let needs_you = NeedsYouService::new(items, Arc::new(AgentNames::new(agents)));
    let clock: Arc<dyn NotificationClock> = Arc::new(SystemClock);
    let confirmations = ConfirmationService::new(requests, Arc::clone(&clock));
    let store: Arc<dyn NotificationStore> = Arc::new(NotificationRepository::new(connection));
    let create = CreateNotificationHandler::new(Arc::clone(&store));
    let read_agent = ReadAgentNotificationsHandler::new(Arc::clone(&store), Arc::clone(&clock));
    Ok(NotificationServices {
        handlers: NotificationHandlers::new(NotificationUseCases {
            list: ListNotificationsHandler::new(Arc::clone(&store)),
            read: ReadNotificationHandler::new(Arc::clone(&store), clock),
            read_agent: read_agent.clone(),
        }),
        create,
        needs_you,
        read_agent,
        confirmations,
        documents,
    })
}

/// A clean-up that fails leaves files that no item names; nothing reads them,
/// so the start goes on and the failure is logged.
fn clear_unnamed_documents(documents: &KeptDocuments, log: &ServerLog) {
    match documents.clear_unnamed() {
        Ok(0) => {}
        Ok(removed) => log.info(&format!("documents without an item removed: {removed}")),
        Err(error) => log.error(&format!("the documents were not cleaned up: {error}")),
    }
}
