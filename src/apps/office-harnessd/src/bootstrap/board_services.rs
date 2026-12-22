// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use board_application::common::interfaces::{AttachmentFiles, BoardStore, OfficeDirectory};
use board_application::services::{
    AddComment, BeginUpload, BoardLock, ClearGoneLinks, CreateCard, DeleteAttachment, DeleteCard,
    DeleteComment, EditComment, FinishUpload, GetCard, ListBoard, MoveCard, ReadAttachment,
    RecordAttachmentCopy, UpdateCard, WriteUploadPart,
};
use board_infrastructure::attachments::AttachmentFolder;
use board_infrastructure::persistence::BoardRepository;
use board_presentation::{BoardHandlers, BoardUseCases};
use rusqlite::Connection;

use super::{ServerLog, StartupError};

/// The board module's handlers over the office database.
pub struct BoardServices {
    pub handlers: Arc<BoardHandlers>,
    /// The attachment files, for the upload registry of a connection.
    pub files: Arc<dyn AttachmentFiles>,
}

/// Builds the board services over the one database connection. Every use case
/// that changes the board shares one lock, so the changes run one at a time in
/// the order they arrive. The directory tells the board which agents and
/// projects the office has. The attachment files live in the owner-only
/// folder, which the start makes and sweeps of every file that has no row: a
/// part file of an upload that the last run did not finish, or a file that a
/// card delete could not remove.
///
/// # Errors
/// The folder cannot be made owner-only.
pub fn build_board_services(
    connection: Arc<Mutex<Connection>>,
    directory: Arc<dyn OfficeDirectory>,
    attachments_folder: PathBuf,
    log: &ServerLog,
) -> Result<BoardServices, StartupError> {
    let store: Arc<dyn BoardStore> = Arc::new(BoardRepository::new(connection));
    let files: Arc<dyn AttachmentFiles> = Arc::new(AttachmentFolder::open(attachments_folder)?);
    sweep_orphan_files(&*store, &*files, log);
    let lock = BoardLock::default();
    Ok(BoardServices {
        handlers: Arc::new(BoardHandlers::new(BoardUseCases {
            list: ListBoard::new(Arc::clone(&store)),
            get: GetCard::new(Arc::clone(&store)),
            create: CreateCard::new(Arc::clone(&store), Arc::clone(&directory), lock.clone()),
            update: UpdateCard::new(Arc::clone(&store), Arc::clone(&directory), lock.clone()),
            move_card: MoveCard::new(Arc::clone(&store), lock.clone()),
            delete: DeleteCard::new(Arc::clone(&store), Arc::clone(&files), lock.clone()),
            add_comment: AddComment::new(Arc::clone(&store), Arc::clone(&directory), lock.clone()),
            edit_comment: EditComment::new(
                Arc::clone(&store),
                Arc::clone(&directory),
                lock.clone(),
            ),
            delete_comment: DeleteComment::new(Arc::clone(&store), lock.clone()),
            read_attachment: ReadAttachment::new(Arc::clone(&store), Arc::clone(&files)),
            begin_upload: BeginUpload::new(Arc::clone(&store), Arc::clone(&files), lock.clone()),
            write_upload_part: WriteUploadPart::new(Arc::clone(&files), lock.clone()),
            finish_upload: FinishUpload::new(Arc::clone(&store), Arc::clone(&files), lock.clone()),
            delete_attachment: DeleteAttachment::new(
                Arc::clone(&store),
                Arc::clone(&files),
                lock.clone(),
            ),
            record_copy: RecordAttachmentCopy::new(Arc::clone(&store), lock.clone()),
            files: Arc::clone(&files),
            clear: ClearGoneLinks::new(store, directory, lock),
        })),
        files,
    })
}

/// A sweep that fails leaves bytes that no row names; nothing reads them, so
/// the start goes on and the failure is logged.
fn sweep_orphan_files(store: &dyn BoardStore, files: &dyn AttachmentFiles, log: &ServerLog) {
    let swept = store.attachment_ids().and_then(|kept| files.sweep(&kept));
    match swept {
        Ok(0) => {}
        Ok(removed) => log.info(&format!(
            "attachment files without a row removed: {removed}"
        )),
        Err(error) => log.error(&format!("the attachment files were not swept: {error}")),
    }
}
