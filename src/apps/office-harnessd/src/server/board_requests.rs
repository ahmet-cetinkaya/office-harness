// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;
use std::sync::Arc;

use board_application::common::interfaces::AttachmentFiles;
use board_domain::AttachmentId;
use board_presentation::{
    AttachmentAddFields, BoardHandlers, Handled, OpenUpload, OpenUploads, REQUEST_PREFIX,
    Requester, UploadsFull, refuse_unknown_fields,
};
use kernel::TextRedactor;
use tokio::task::spawn_blocking;
use wire::{ErrorCode, Request, Response};

use super::event_hub::EventHub;
use super::server_options::{MAX_OPEN_UPLOADS, ServerOptions};
use super::upload_registry::ConnectionUploads;
use crate::bootstrap::{ServerLog, StorageAlerts};
use crate::bridges::{DataFolderGuard, WorkingFolder, open_agent_file};

/// The answer to a board request, and what it did to the board.
pub struct Answered {
    pub response: Response,
    /// True when the request changed the board.
    pub kept: bool,
}

/// What runs after a kept delete, with the title of the card.
pub type AfterDelete = Box<dyn FnOnce(&str) + Send>;

/// The uploads of a requester that has none: an agent may not upload yet, so
/// it can open nothing.
struct NoUploads;

impl OpenUploads for NoUploads {
    fn register(&self, _upload: OpenUpload) -> Result<(), UploadsFull> {
        Err(UploadsFull { max: 0 })
    }

    fn take(&self, _id: AttachmentId) -> Option<OpenUpload> {
        None
    }

    fn put_back(&self, _upload: OpenUpload) {}

    fn forget(&self, _id: AttachmentId) {}
}

/// Runs the user's `board.*` requests. The use cases block, so each call runs
/// on a blocking thread. Each kept change goes to every client as one
/// `board.card_changed` or `board.card_deleted` event, and a disk failure goes
/// to `storage.error`. The connection of a window routes here; the agent
/// connection reaches `handle_reporting` only through the agent board path,
/// which checks the role, the hold, and the limit first.
#[derive(Clone)]
pub struct BoardGateway {
    handlers: Arc<BoardHandlers>,
    files: Arc<dyn AttachmentFiles>,
    /// The data folder, closed to the attachment steps of every agent.
    data_folder: DataFolderGuard,
    events: EventHub,
    alerts: StorageAlerts,
    log: ServerLog,
}

impl BoardGateway {
    #[must_use]
    pub fn new(
        handlers: Arc<BoardHandlers>,
        files: Arc<dyn AttachmentFiles>,
        data_folder: DataFolderGuard,
        events: EventHub,
        alerts: StorageAlerts,
        log: ServerLog,
    ) -> Self {
        Self {
            handlers,
            files,
            data_folder,
            events,
            alerts,
            log,
        }
    }

    /// True for the requests that this gateway answers: the whole of
    /// `board.`.
    #[must_use]
    pub fn accepts(kind: &str) -> bool {
        kind.starts_with(REQUEST_PREFIX)
    }

    /// The uploads of a new connection of a window, which the connection
    /// closes when it ends. Call it inside the runtime.
    #[must_use]
    pub fn open_uploads(&self, options: &ServerOptions) -> ConnectionUploads {
        ConnectionUploads::new(
            Arc::clone(&self.files),
            self.log.clone(),
            MAX_OPEN_UPLOADS,
            options.upload_idle_timeout,
        )
    }

    /// Answers a request of a window, whose open uploads are `uploads`.
    pub async fn handle(&self, request: Request, uploads: &ConnectionUploads) -> Response {
        self.handle_with(request, Requester::Window, None, Arc::new(uploads.clone()))
            .await
            .response
    }

    /// Answers a request for `requester`, who is named by the host from the
    /// connection, never from the request.
    pub async fn handle_as(&self, request: Request, requester: Requester) -> Response {
        self.handle_reporting(request, requester, None)
            .await
            .response
    }

    /// Answers a request like `handle_as` and also says whether it changed the
    /// board, which the agent path needs for its rate slot. `after_delete`
    /// runs on the same blocking thread, right after a kept delete, with the
    /// card's title, so that nothing can separate a delete from its record.
    pub async fn handle_reporting(
        &self,
        request: Request,
        requester: Requester,
        after_delete: Option<AfterDelete>,
    ) -> Answered {
        self.handle_with(request, requester, after_delete, Arc::new(NoUploads))
            .await
    }

    async fn handle_with(
        &self,
        request: Request,
        requester: Requester,
        after_delete: Option<AfterDelete>,
        uploads: Arc<dyn OpenUploads>,
    ) -> Answered {
        let id = request.id;
        self.blocking(id, move |gateway| {
            gateway.run(&request, &requester, after_delete, &*uploads)
        })
        .await
    }

    /// Runs a task on a blocking thread; a task that panics answers
    /// `internal`.
    async fn blocking(
        &self,
        request_id: u32,
        task: impl FnOnce(&Self) -> Answered + Send + 'static,
    ) -> Answered {
        let gateway = self.clone();
        spawn_blocking(move || task(&gateway))
            .await
            .unwrap_or_else(|error| Answered {
                response: Response::failure(
                    request_id,
                    ErrorCode::Internal,
                    format!("the request task failed: {error}"),
                ),
                kept: false,
            })
    }

    /// Keeps the file that an agent names in its working folder as an
    /// attachment (0090/D13). The path is read as sent; only the name that
    /// is taken from its last part goes through `redactor` before it is
    /// kept. A path that is refused answers `refused` and keeps nothing.
    pub async fn add_agent_file(
        &self,
        request: Request,
        requester: Requester,
        working_folder: PathBuf,
        redactor: Arc<dyn TextRedactor>,
    ) -> Answered {
        let id = request.id;
        self.blocking(id, move |gateway| {
            gateway.run_add_file(&request, &requester, &working_folder, &*redactor)
        })
        .await
    }

    /// Copies an attachment into the copy folder of the working folder of an
    /// agent (0090/D13) and answers the path of the copy.
    pub async fn copy_agent_attachment(
        &self,
        request: Request,
        requester: Requester,
        working_folder: PathBuf,
    ) -> Answered {
        let id = request.id;
        self.blocking(id, move |gateway| {
            gateway.run_copy(&request, &requester, working_folder)
        })
        .await
    }

    /// The assignee of the card that holds an attachment, for the access
    /// check of an agent. `None` when the attachment is not there or its card
    /// has no assignee.
    ///
    /// # Errors
    /// The text of a failure to read it.
    pub async fn assignee_of_attachment(
        &self,
        attachment_id: String,
    ) -> Result<Option<String>, String> {
        let handlers = Arc::clone(&self.handlers);
        spawn_blocking(move || handlers.assignee_of_attachment(&attachment_id))
            .await
            .map_err(|error| format!("the request task failed: {error}"))?
    }

    /// The assignee of a card, for the access check of an agent. `None` when
    /// the card is not there or has no assignee.
    ///
    /// # Errors
    /// The text of a failure to read the card.
    pub async fn assignee_of(&self, card_id: String) -> Result<Option<String>, String> {
        let handlers = Arc::clone(&self.handlers);
        spawn_blocking(move || handlers.assignee_of(&card_id))
            .await
            .map_err(|error| format!("the request task failed: {error}"))?
    }

    /// Clears the project and the assignee of every card that names an agent
    /// or a project the office no longer has, and tells every client about
    /// each cleared card. It is idempotent, so the host runs it after every
    /// delete of an agent or a project and once at start.
    pub fn forget_gone_links(&self) {
        let cleared = self.handlers.clear_gone_links();
        if let Some(message) = &cleared.disk_failure {
            self.alerts.report_disk_failure(message);
        }
        if let Some(message) = &cleared.failure {
            self.log.error(&format!(
                "the board could not clear the links to gone agents or projects: {message}"
            ));
        }
        for event in &cleared.events {
            self.events.publish(event);
        }
    }

    fn run(
        &self,
        request: &Request,
        requester: &Requester,
        after_delete: Option<AfterDelete>,
        uploads: &dyn OpenUploads,
    ) -> Answered {
        if let Err(message) = refuse_unknown_fields(request) {
            return not_kept(request, ErrorCode::Invalid, message);
        }
        let handled = self.handlers.handle(request, requester, uploads);
        self.publish(handled, after_delete)
    }

    fn run_add_file(
        &self,
        request: &Request,
        requester: &Requester,
        working_folder: &std::path::Path,
        redactor: &dyn TextRedactor,
    ) -> Answered {
        if let Err(message) = refuse_unknown_fields(request) {
            return not_kept(request, ErrorCode::Invalid, message);
        }
        let fields = match AttachmentAddFields::read(&request.fields) {
            Ok(fields) => fields,
            Err(message) => return not_kept(request, ErrorCode::Invalid, message),
        };
        let clean_name = |name: &str| redactor.redact_text(name);
        match open_agent_file(working_folder, &self.data_folder, &fields.path, &clean_name) {
            Ok(file) => {
                let handled = self.handlers.add_agent_file(request, requester, file);
                self.publish(handled, None)
            }
            Err(reason) => not_kept(request, ErrorCode::Refused, reason),
        }
    }

    fn run_copy(
        &self,
        request: &Request,
        requester: &Requester,
        working_folder: PathBuf,
    ) -> Answered {
        if let Err(message) = refuse_unknown_fields(request) {
            return not_kept(request, ErrorCode::Invalid, message);
        }
        let folder = WorkingFolder::new(working_folder, self.data_folder.clone());
        let handled = self
            .handlers
            .copy_agent_attachment(request, requester, &folder);
        self.publish(handled, None)
    }

    /// Reports what the handlers found: the disk failure, the warnings, and
    /// the events for every client, then the answer.
    fn publish(&self, handled: Handled, after_delete: Option<AfterDelete>) -> Answered {
        if let Some(message) = &handled.disk_failure {
            self.alerts.report_disk_failure(message);
        }
        for warning in &handled.warnings {
            self.log.error(warning);
        }
        for event in &handled.events {
            self.events.publish(event);
        }
        if let (Some(after_delete), Some(title)) = (after_delete, &handled.deleted_title) {
            after_delete(title);
        }
        Answered {
            response: handled.response,
            kept: handled.kept,
        }
    }
}

fn not_kept(request: &Request, code: ErrorCode, message: String) -> Answered {
    Answered {
        response: Response::failure(request.id, code, message),
        kept: false,
    }
}
